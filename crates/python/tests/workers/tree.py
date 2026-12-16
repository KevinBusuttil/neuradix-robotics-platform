"""Process-tree fixtures for the WP-A05 tree budget (tests/tree.rs,
tests/tree_memory.rs).

argv: mode, state directory. Python appends a line to <state>/starts when it
starts and the PID of every descendant it creates to <state>/pids. Every
process here self-expires through SIGALRM, so a failed run cannot leave work
behind for long.
"""
import json
import os
import resource
import signal
import subprocess
import sys
import threading
import time

EXPIRY = 8
signal.alarm(EXPIRY)
mode, state = sys.argv[1], sys.argv[2]
with open(os.path.join(state, "starts"), "a") as log:
    log.write("start\n")

# A child that burns CPU (0 = until killed or expired) and prints its own
# CPU time, the independent oracle for cgroup accounting.
BURN = """
import os, resource, signal, sys
signal.alarm(%d)
limit = float(sys.argv[1])
def cpu():
    usage = resource.getrusage(resource.RUSAGE_SELF)
    return usage.ru_utime + usage.ru_stime
while limit == 0 or cpu() < limit:
    pass
print(repr(cpu()), flush=True)
""" % EXPIRY

# A child that touches MiB of anonymous memory, reports, then sleeps.
ALLOC = """
import signal, sys, time
signal.alarm(%d)
size = int(sys.argv[1]) << 20
block = bytearray(size)
for offset in range(0, size, 4096):
    block[offset] = 1
print("allocated", flush=True)
time.sleep(%d)
""" % (EXPIRY, EXPIRY)


def send(value):
    os.write(1, json.dumps(value, separators=(",", ":")).encode() + b"\n")


def record(pid):
    with open(os.path.join(state, "pids"), "a") as log:
        log.write("%d\n" % pid)


def own_cpu():
    usage = resource.getrusage(resource.RUSAGE_SELF)
    return usage.ru_utime + usage.ru_stime


CHILDREN = []


def spawn(code, *args):
    child = subprocess.Popen(
        [sys.executable, "-c", code, *map(str, args)],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
    )
    record(child.pid)
    CHILDREN.append(child)
    return child


def detached(body):
    """setsid double fork: the grandchild leaves this process group and
    session and is reparented. Returns its PID and a pipe it reports on."""
    read, write = os.pipe()
    first = os.fork()
    if first == 0:
        os.close(read)
        os.setsid()
        if os.fork() == 0:
            signal.alarm(EXPIRY)
            null = os.open(os.devnull, os.O_RDWR)
            os.dup2(null, 0)
            os.dup2(null, 1)
            os.write(write, b"%d\n" % os.getpid())
            try:
                body(write)
            finally:
                os._exit(0)
        os._exit(0)
    os.close(write)
    os.waitpid(first, 0)
    source = os.fdopen(read)
    pid = int(source.readline())
    record(pid)
    return pid, source


def burn_here(seconds):
    end = own_cpu() + seconds
    while own_cpu() < end:
        pass


def sleep_forever(_write):
    time.sleep(EXPIRY)


def churn():
    """Fork short-lived children continuously, at most 200 alive."""
    pid = os.fork()
    if pid:
        record(pid)
        return pid
    signal.alarm(EXPIRY)
    live = 0
    while True:
        while live < 200:
            if os.fork() == 0:
                time.sleep(0.01)
                os._exit(0)
            live += 1
        try:
            while os.waitpid(-1, os.WNOHANG)[0]:
                live -= 1
        except ChildProcessError:
            live = 0
        time.sleep(0.001)


def cgroup_root():
    with open("/proc/self/mountinfo") as mounts:
        for line in mounts:
            left, _, right = line.partition(" - ")
            if right.split()[0] == "cgroup2":
                return left.split()[4]
    raise RuntimeError("no cgroup2 mount")


def own_leaf():
    with open("/proc/self/cgroup") as groups:
        for line in groups:
            if line.startswith("0::"):
                return cgroup_root() + line[3:].strip()
    raise RuntimeError("no unified cgroup")


def move(pid, cgroup):
    with open(os.path.join(cgroup, "cgroup.procs"), "w") as procs:
        procs.write(str(pid))


def replace_leaf(leaf):
    go = os.path.join(state, "go")
    while not os.path.exists(go):
        time.sleep(0.001)
    move(os.getpid(), os.path.dirname(leaf))
    os.rmdir(leaf)
    os.mkdir(leaf)
    move(os.getpid(), leaf)
    done = os.path.join(state, "replaced")
    with open(done + ".tmp", "w") as out:
        out.write("%d\n" % os.stat(leaf).st_ino)
    os.rename(done + ".tmp", done)


def handle(op):
    kind = op["op"]
    if kind == "echo":
        return op
    if kind == "exit":
        os._exit(13)
    if kind == "aggregate":
        seconds = op["burn"]
        children = [spawn(BURN, seconds) for _ in range(2)]

        def report(write):
            burn_here(seconds)
            os.write(write, b"%r\n" % own_cpu())

        orphan, source = detached(report)
        burn_here(seconds)
        parts = [float(child.communicate()[0]) for child in children]
        parts.append(float(source.readline()))
        source.close()
        # Last, so the oracle includes this process's own spawning work.
        parts.append(own_cpu())
        return {"self_cpu": sum(parts), "parts": parts, "pids": [c.pid for c in children] + [orphan]}
    if kind == "burn":
        pids = [spawn(BURN, op.get("seconds", 0)).pid for _ in range(op["n"])]
        if op.get("hang"):
            time.sleep(EXPIRY)
        return {"pids": pids}
    if kind == "escape":
        pids = [detached(sleep_forever)[0] for _ in range(2)]
        nested = spawn(
            "import signal, subprocess, sys, time\n"
            "signal.alarm(%d)\n"
            "inner = subprocess.Popen([sys.executable, '-c', 'import signal, time; signal.alarm(%d); time.sleep(%d)'])\n"
            "print(inner.pid, flush=True)\n"
            "time.sleep(%d)\n" % (EXPIRY, EXPIRY, EXPIRY, EXPIRY)
        )
        inner = int(nested.stdout.readline())
        record(inner)
        pids += [nested.pid, inner, churn()]
        return {"pids": pids}
    if kind == "close_at_budget":
        # Burn until the leaf's own CPU reaches the budget, then close stdout
        # at once and stay alive: the supervisor sees EOF from a live worker.
        for _ in range(2):
            spawn(BURN, 0)
        limit = op["budget_s"] * 1000000
        path = os.path.join(own_leaf(), "cpu.stat")
        while True:
            with open(path) as stat:
                usage = dict(line.split() for line in stat)
            if int(usage["usage_usec"]) >= limit:
                break
        os.close(1)
        time.sleep(EXPIRY)
    if kind == "pull_supervisor":
        parent = os.getppid()
        move(parent, own_leaf())
        return {"moved": parent}
    if kind == "replace_leaf":
        # Replace the leaf only once the test says so, after this reply, so
        # no supervisor sample can see the loss before the test's own poll.
        leaf = own_leaf()
        threading.Thread(target=replace_leaf, args=(leaf,), daemon=True).start()
        return {"leaf": leaf}
    if kind == "alloc":
        children = [spawn(ALLOC, op["mib"]) for _ in range(op["n"])]
        if op.get("wait"):
            for child in children:
                if child.stdout.readline().strip() != b"allocated":
                    raise RuntimeError("allocation failed")
        return {"pids": [child.pid for child in children]}
    raise ValueError("unknown op %r" % kind)


if mode == "launch_burn":
    for _ in range(2):
        spawn(BURN, 0)
    time.sleep(EXPIRY)

send({"kind": "ready", "name": "tree", "skipPolicy": "may-skip"})
for raw in sys.stdin.buffer:
    command = json.loads(raw)
    if command["kind"] == "shutdown":
        # Exit at once and leave every descendant behind for cleanup.
        os._exit(0)
    if command["kind"] == "ping":
        send({"kind": "pong", "seq": command["seq"]})
        continue
    payload = command["payload"]
    send({"kind": "response", "seq": command["seq"], "payload": handle(payload)})
    if payload.get("then_exit"):
        # Exit on its own once the children are done, with no request open.
        for child in CHILDREN:
            child.wait()
        os._exit(0)
