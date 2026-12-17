"""Measure MCAP import memory on Linux, excluding independent fixture generation.

usage: memory.py IMPORTER WORKLOADS [--cli NEURADIX]

IMPORTER is the `mcap_import_memory` example, WORKLOADS the directory written
by `generate.py --memory`, and NEURADIX the CLI binary for the UI-query runs.

Budgets are declared here, before measurement. Every run records its workload,
mode, outcome, peak resident memory and budget in MCAP_MEMORY_EVIDENCE.

- An importer success on a representative workload must reproduce the
  independent generator's message count, per-channel counts and message digest
  (expected.json), so no message is lost silently. The three unchanged M02.08
  runs have no digest file and are checked for exit status and peak only. The
  CLI reports counts, not payloads, so a CLI success is checked by its record
  count and per-channel counts.
- A refusal must exit 1 with the named error and print no RESULT line; the
  example's bounded-reject and decoded-reject modes assert the error
  themselves and exit 0.
- An abort or any other signal is always a failure.

The address-space sweep runs the same workloads under RLIMIT_AS at the listed
caps, from the binary's own start-up floor, which is measured first and
recorded (for the CLI, the floor of `record inspect`, the command swept).
Every sampled cap must end in a full, correct success or in an explicit
out-of-memory refusal; an abort at any cap fails. That includes
`late-large-record`, whose largest record comes last, after an archive has
filled memory: the importer admits the growth of the vendor read buffer, and
the vendor's parsed records, before they are allocated. Small allocations
without a fallible path remain (residuals in
WP-A06-MCAP-Exchange-Qualification.md); the in-process budgeted-allocator
tests (`exchange_memory.rs`) carry the per-allocation evidence.

Every check exits non-zero when it fails, also under `python -O`.
"""
import json
import os
import re
from pathlib import Path
import resource
import subprocess
import sys
import tempfile


def require(condition, message):
    """Exit with status 1 unless condition holds; `python -O` cannot remove it."""
    if not condition:
        sys.exit("memory.py: check failed: " + message)


args = sys.argv[1:]
cli = None
if "--cli" in args:
    i = args.index("--cli")
    cli = args[i + 1]
    del args[i:i + 2]
require(len(args) == 2, "usage: memory.py IMPORTER WORKLOADS [--cli NEURADIX]")
binary, directory = args
directory = Path(directory)
require(sys.platform == "linux", "RSS qualification requires Linux; unsupported here")
expected = json.loads((directory / "expected.json").read_text())
# One allocator arena, so an address-space cap measures the program, not the
# number of arenas glibc happens to create.
ENV = dict(os.environ, MALLOC_ARENA_MAX="1")
TIMEOUT = 30


def result_line(stdout):
    lines = [line for line in stdout.splitlines() if line.startswith("RESULT ")]
    return json.loads(lines[0][len("RESULT "):]) if len(lines) == 1 else None, len(lines)


def check_success(label, workload, stdout):
    """The run reproduced every message the generator wrote, in order."""
    result, count = result_line(stdout)
    require(count == 1, f"{label}: expected one RESULT line, found {count}: {stdout!r}")
    want = expected[workload]
    require(result["messages"] == want["messages"],
            f"{label}: {result['messages']} messages, generator wrote {want['messages']}")
    require(result["channels"] == want["channels"],
            f"{label}: per-channel counts {result['channels']}, generator wrote {want['channels']}")
    require(result["digest"] == want["digest"],
            f"{label}: message digest {result['digest']}, generator wrote {want['digest']}")
    return result


def run(argv, limit=None, measure=True):
    """Run argv; return (exit status or -signal, stdout+stderr, peak RSS KiB or None)."""
    def cap():
        resource.setrlimit(resource.RLIMIT_AS, (limit, limit))
    with tempfile.TemporaryDirectory() as scratch:
        rss = Path(scratch) / "rss.txt"
        timed = ["/usr/bin/time", "-f", "%M", "-o", str(rss)] if measure else []
        done = subprocess.run(timed + argv, timeout=TIMEOUT, capture_output=True, text=True,
                              env=ENV, preexec_fn=cap if limit else None)
        peak = None
        if measure:
            # GNU time writes "Command terminated by signal N" before %M on a
            # signal and then exits 128+N; the peak is always the last line.
            lines = rss.read_text().split()
            peak = int(lines[-1])
            code = done.returncode
            if any(line == "signal" for line in lines):
                code = -(code - 128)
        else:
            code = done.returncode
        return code, done.stdout + done.stderr, peak


evidence = []


def cli_records(label, workload, output):
    """A CLI `record inspect` success reports every message the generator wrote.

    The CLI reports counts, not payloads, so there is no digest on this path.
    """
    data = json.loads(output)["data"]
    records = data["records"]
    require(records == expected[workload]["messages"],
            f"{label}: {records} records, generator wrote {expected[workload]['messages']}")
    channels = {str(c["id"]): c["records"] for c in data["channels"] if c["records"]}
    require(channels == expected[workload]["channels"],
            f"{label}: per-channel counts {channels}, generator wrote "
            f"{expected[workload]['channels']}")
    return f"success: {records} records"


def measured(label, argv, workload, budget_mib, refusal=None, cli_run=False):
    """One measured run. refusal is the error text a refusal must contain."""
    code, output, peak = run(argv)
    require(code >= 0, f"{label}: terminated by signal {-code}: {output[-500:]!r}")
    if refusal is None:
        require(code == 0, f"{label}: exit {code}: {output[-500:]!r}")
        if cli_run:
            outcome = cli_records(label, workload, output)
        else:
            result = check_success(label, workload, output)
            outcome = f"success: {result['messages']} messages, digest agrees"
    else:
        reject_mode = argv[1] in ("bounded-reject", "decoded-reject") and not cli_run
        require(code == (0 if reject_mode else 1), f"{label}: exit {code}: {output[-500:]!r}")
        require(refusal in output, f"{label}: refusal lacks {refusal!r}: {output[-500:]!r}")
        require(result_line(output)[1] == 0, f"{label}: a refusal printed a RESULT line")
        outcome = f"refused: {refusal}"
    require(peak <= budget_mib * 1024,
            f"{label}: peak RSS {peak} KiB exceeds the {budget_mib} MiB budget")
    print(f"{label}: {outcome}; peak {peak} KiB, budget {budget_mib} MiB")
    evidence.append({"run": label, "workload": workload, "outcome": outcome,
                     "peak_rss_kib": peak, "budget_mib": budget_mib})
    return peak


# The four M02.08 checks, unchanged: fixed-size messages, no digest file.
legacy = []
for mode, mib, budget in [("stream", 8, 64), ("stream", 128, 64),
                          ("archive", 128, 192), ("bounded-reject", 128, 64)]:
    code, output, peak = run([binary, mode, str(directory / f"{mib}mib.mcap")])
    require(code == 0, f"{mode} {mib} MiB: exit {code}: {output[-500:]!r}")
    require(peak <= budget * 1024,
            f"{mode} {mib} MiB: peak RSS {peak} KiB exceeds the {budget} MiB budget")
    print(output.strip())
    legacy.append({"mode": mode, "payload_mib": mib, "peak_rss_kib": peak, "budget_mib": budget})
require(legacy[1]["peak_rss_kib"] <= legacy[0]["peak_rss_kib"] + 12 * 1024,
        f"streaming peak RSS grew by more than 12 MiB from 8 to 128 MiB: {legacy}")

# Representative workloads: four channels and encodings, raw and LZ4 chunks,
# schemaless and shared-schema channels, separate log and publish times.
w = lambda name: str(directory / f"{name}.mcap")
small = measured("stream rep-lz4-8mib", [binary, "stream", w("rep-lz4-8mib")], "rep-lz4-8mib", 64)
large = measured("stream rep-lz4-128mib", [binary, "stream", w("rep-lz4-128mib")], "rep-lz4-128mib", 64)
measured("stream rep-raw-128mib", [binary, "stream", w("rep-raw-128mib")], "rep-raw-128mib", 64)
measured("stream dense-lz4", [binary, "stream", w("dense-lz4")], "dense-lz4", 64)
measured("stream rep-lz4-incompressible-32mib",
         [binary, "stream", w("rep-lz4-incompressible-32mib")], "rep-lz4-incompressible-32mib", 64)
measured("stream index-at-cap", [binary, "stream", w("index-at-cap")], "index-at-cap", 64)
measured("archive index-at-cap", [binary, "archive", w("index-at-cap")], "index-at-cap", 64)
measured("stream late-large-record", [binary, "stream", w("late-large-record")],
         "late-large-record", 64)
measured("archive late-large-record", [binary, "archive", w("late-large-record")],
         "late-large-record", 64)
measured("archive rep-lz4-128mib", [binary, "archive", w("rep-lz4-128mib")], "rep-lz4-128mib", 192)
require(large <= small + 12 * 1024,
        f"streaming peak RSS grew by more than 12 MiB from 8 to 128 MiB: {small} -> {large} KiB")

# Refusals, each with its own peak.
for mode, workload, budget, refusal in [
    ("decoded-reject", "rep-lz4-128mib", 64, "decoded bytes limit exceeded (8388608)"),
    ("bounded-reject", "rep-lz4-128mib", 64, "retained bytes limit exceeded (8388608)"),
    ("stream", "rep-zstd-128mib", 64, "only uncompressed and LZ4 are enabled"),
    ("stream", "rep-lz4-128mib-corrupt", 64, "chunk CRC mismatch"),
    ("stream", "rep-lz4-128mib-truncated", 64, "ended in the middle of a record"),
    # A declared length over the record cap is refused before it is read.
    ("stream", "rep-lz4-128mib-badlength", 64, 'kind: "record bytes"'),
    ("archive", "rep-lz4-128mib-corrupt", 192, "chunk CRC mismatch"),
]:
    measured(f"{mode} {workload}", [binary, mode, w(workload)], workload, budget, refusal)


def floor_mib(argv, accept):
    """Smallest whole-MiB address-space cap at which argv starts and exits as accepted."""
    for mib in range(4, 65):
        code, _, _ = run(argv, limit=mib << 20, measure=False)
        if accept(code):
            return mib
    sys.exit(f"memory.py: check failed: {argv[0]} did not start under a 64 MiB cap")


# Rust's message for an allocation it could not make, which aborts.
ABORT = re.compile(r"memory allocation of (\d+) bytes failed")


def sweep(label, argv, workload, caps, refusal, start, must_succeed=(), cli_run=False):
    """Every cap from start ends in a correct success or an explicit refusal, never an abort."""
    outcomes = {}
    for mib in caps:
        if mib < start:
            continue
        code, output, _ = run(argv, limit=mib << 20, measure=False)
        aborted = ABORT.search(output)
        require(code >= 0, f"{label} under {mib} MiB: terminated by signal {-code}"
                f"{' (' + aborted.group(0) + ')' if aborted else ''}: {output[-300:]!r}")
        if code == 0:
            if cli_run:
                cli_records(f"{label} under {mib} MiB", workload, output)
            else:
                check_success(f"{label} under {mib} MiB", workload, output)
            outcomes[mib] = "success"
        else:
            require(code == 1 and any(r in output for r in refusal),
                    f"{label} under {mib} MiB: exit {code} without {refusal!r}: {output[-500:]!r}")
            require(result_line(output)[1] == 0, f"{label} under {mib} MiB: refusal printed RESULT")
            outcomes[mib] = "refused"
    for mib in must_succeed:
        require(outcomes.get(mib) == "success", f"{label} under {mib} MiB: {outcomes.get(mib)}")
    print(f"{label}: {outcomes}")
    evidence.append({"run": f"RLIMIT_AS sweep: {label}", "workload": workload,
                     "start_mib": start, "outcomes_by_cap_mib": outcomes})


# The importer's start-up floor: an empty input is a prompt explicit error.
floor = floor_mib([binary, "stream", "/dev/null"], lambda code: code == 1)
print(f"importer start-up floor: {floor} MiB address space; an abort at any cap fails")
evidence.append({"run": "importer start-up floor", "floor_mib": floor})
OOM = ["OutOfMemory"]
low = list(range(floor, floor + 5))
archive_caps = sorted(set(low) | set(range(16, 161, 16)) | {23, 57, 63, 97, 129, 131, 192})
sweep("archive rep-lz4-128mib", [binary, "archive", w("rep-lz4-128mib")], "rep-lz4-128mib",
      archive_caps, OOM, floor, must_succeed=(192,))
sweep("archive rep-raw-128mib", [binary, "archive", w("rep-raw-128mib")], "rep-raw-128mib",
      low + [16, 64, 128], OOM, floor)
for name in ("rep-lz4-128mib", "rep-raw-128mib", "dense-lz4", "index-at-cap",
             "rep-lz4-incompressible-32mib", "late-large-record"):
    sweep(f"stream {name}", [binary, "stream", w(name)], name, low + [12, 16, 24], OOM,
          floor, must_succeed=(16, 24))
sweep("archive index-at-cap", [binary, "archive", w("index-at-cap")], "index-at-cap",
      low + [12, 16, 24], OOM, floor, must_succeed=(16, 24))
# Every cap from 16 to 40 MiB: before the read buffer's growth was admitted,
# the late 1.8 MB chunk aborted at 28 and 29 MiB.
sweep("archive late-large-record", [binary, "archive", w("late-large-record")],
      "late-large-record", low + list(range(16, 41)), OOM, floor, must_succeed=(36, 40))

if cli is not None:
    # UI queries use the CLI defaults (McapImportLimits::default(): 64 MiB
    # retained). Studio, replay and explain accept only the Neuradix profile,
    # so an independent file is refused, after materialization.
    legacy_only = "legacy Recording cannot preserve this archive"
    over = "MCAP import retained bytes limit exceeded (67108864)"
    c = lambda *words: [cli, "-o", "json", *words]
    measured("cli record inspect rep-lz4-8mib", c("record", "inspect", w("rep-lz4-8mib")),
             "rep-lz4-8mib", 64, cli_run=True)
    for words in (["studio", "timeline"], ["replay", "run"]):
        measured(f"cli {' '.join(words)} rep-lz4-8mib", c(*words, w("rep-lz4-8mib")),
                 "rep-lz4-8mib", 64, legacy_only, cli_run=True)
    measured("cli studio series rep-lz4-8mib",
             c("studio", "series", w("rep-lz4-8mib"), "--field", "x", "--channel", "1"),
             "rep-lz4-8mib", 64, legacy_only, cli_run=True)
    for words in (["record", "inspect"], ["studio", "timeline"], ["replay", "run"]):
        measured(f"cli {' '.join(words)} rep-lz4-128mib", c(*words, w("rep-lz4-128mib")),
                 "rep-lz4-128mib", 96, over, cli_run=True)
    measured("cli record inspect rep-zstd-128mib", c("record", "inspect", w("rep-zstd-128mib")),
             "rep-zstd-128mib", 64, "only uncompressed and LZ4 are enabled", cli_run=True)
    # The CLI sweeps start from the floor of the command they run. `record
    # inspect` makes about 130 KiB more allocations than `--version` before it
    # imports, and below its own floor it aborts there, before the importer;
    # from that floor on, an abort fails.
    version_floor = floor_mib([cli, "--version"], lambda code: code == 0)
    cli_floor = floor_mib(c("record", "inspect", "/dev/null"), lambda code: code == 1)
    print(f"CLI start-up floor: {version_floor} MiB (--version), {cli_floor} MiB "
          "(record inspect); an abort at any cap from the latter fails")
    evidence.append({"run": "CLI start-up floor", "floor_mib": version_floor})
    evidence.append({"run": "CLI record inspect floor", "floor_mib": cli_floor})
    CLI_OOM = ["out of memory", over]
    sweep("cli record inspect rep-lz4-8mib", c("record", "inspect", w("rep-lz4-8mib")),
          "rep-lz4-8mib", [cli_floor, cli_floor + 1, 16, 20, 24, 32, 48, 64], CLI_OOM, cli_floor,
          must_succeed=(32, 48, 64), cli_run=True)
    sweep("cli record inspect rep-lz4-128mib", c("record", "inspect", w("rep-lz4-128mib")),
          "rep-lz4-128mib", [cli_floor, 16, 32, 48, 64, 80, 96, 128], CLI_OOM, cli_floor,
          cli_run=True)
    measured("cli record inspect index-at-cap", c("record", "inspect", w("index-at-cap")),
             "index-at-cap", 64, cli_run=True)
    sweep("cli record inspect index-at-cap", c("record", "inspect", w("index-at-cap")),
          "index-at-cap", list(range(cli_floor, cli_floor + 6)) + [20, 24, 32], CLI_OOM,
          cli_floor, must_succeed=(24, 32), cli_run=True)
    measured("cli record inspect late-large-record",
             c("record", "inspect", w("late-large-record")), "late-large-record", 96,
             cli_run=True)
    sweep("cli record inspect late-large-record",
          c("record", "inspect", w("late-large-record")), "late-large-record",
          list(range(cli_floor, cli_floor + 5)) + list(range(24, 57, 2)), CLI_OOM, cli_floor,
          must_succeed=(56,), cli_run=True)

print("MCAP_MEMORY_EVIDENCE=" + json.dumps({"m02_08": legacy, "m02_09": evidence}, sort_keys=True))
