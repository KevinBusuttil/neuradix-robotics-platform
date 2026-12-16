# WP-A05: An aggregate budget for a worker's process tree

**Status:** built in milestone step M02.07, in review on branch `claude/modest-clarke-leqhcd`. Not
integrated. The independent Runtime review is pending. Host software only: no board, rig or
deployment supervisor is involved. WP-A05 and ACC-09 stay partial. Proposed owner: Runtime/SDK.
Proposed independent reviewer: Runtime ([M01 decision record, section
7](../product/M01-Decision-Record.md#7-proposed-owners-and-independent-reviews-for-the-a-packages)).
No role holder is confirmed.

**Rule 2.** The Runtime role has no M02 change of its own, so this step alters none of the
reviewer's work.

Plan reference: [WP-A05](../Neuradix_Implementation_Plan_v0.4.md#wp-a05). Review focus named in
the M01 record: supervision stays off the local control path; the process-tree budget and its
unavailable mode; total wait including cleanup. Kept open there: GPU limits, escaped-session
containment, other operating systems, and deployment supervision with B07.

## The gap this step closes

The [per-process limits](WP-A05-Worker-Resource-Limits.md) bound each process's lifetime CPU
(RLIMIT_CPU) and virtual address space (RLIMIT_AS). A descendant inherits them but starts its own
CPU accounting, so a worker that forks N children could use about N times its CPU limit, and
address space is not memory use. Cleanup signalled the worker's process group, which a descendant
leaves with `setsid`. Nothing measured or bounded what a worker and its children used together.

## Design

Each launch of a worker configured with a tree budget gets its own fresh cgroup v2 **leaf** under
a trusted parent directory that the operator delegated to the supervisor's user. The worker and
every descendant are born in the leaf, so the kernel accounts them together whatever their process
group or session. The word "tree" is used because this crate already uses "group" for the process
group.

| Item | Meaning |
|---|---|
| `TreeBudget::new(cpu_seconds)` | Lifetime CPU of the whole tree, 1..=86,400 seconds of CPU time (not elapsed time). Mandatory. Checked by the supervisor. |
| `TreeBudget::with_memory_bytes(bytes)` | Optional kernel memory limit, 16 MiB..=1 TiB, rounded down to whole pages at launch. Needs the memory controller. |
| `WorkerConfig::with_tree_budget(parent, budget)` | Sets the delegated parent (absolute, else `InvalidConfig`) and the budget together. `tree_budget()` and `cgroup_parent()` read them back. |
| `PythonWorker::applied_tree_budget()` | The confirmed, page-rounded budget; `None` is the unavailable mode. |
| `PythonWorker::tree_usage()` | The last sample (`TreeUsage`: CPU time, memory current and peak, leaf-limit OOM events, OOM kills), taken by a supervision call or by cleanup. It is final only when `CleanupReport::tree` is `Removed`; a deferred or supervisor-held leaf may still be running, and if cleanup could not read the leaf the earlier sample remains. No I/O. |
| `CleanupReport::tree` | `TreeCleanup`: the leaf's fate (`Removed`, `Deferred`, `SupervisorInside`, `Lost`, `ReaperUnavailable`), the `cgroup.kill` errno and the final CPU time and memory peak. `None` without a tree budget. |
| `WorkerError::TreeSetup { stage, errno }` | A configured budget the host cannot apply. Stages: `Filesystem`, `Controllers`, `Creation`, `Limits`, `Kill`, `Attachment`, `Verification`. |
| `WorkerError::TreeBudgetExceeded { resource, usage }` | The tree reached its CPU budget or its own memory limit; `WorkerFailure::TreeBudget`. |

**Launch.** Inside `Process::spawn`, after the existing admission slot is taken (so the 32
live-or-deferred slots also bound leaves) and before the child exists:

1. Open the parent with `O_DIRECTORY`; it must be on cgroup v2 (`fstatfs`). Otherwise
   `Filesystem`.
2. With a memory budget, the parent's `cgroup.subtree_control` must list `memory`. Otherwise
   `Controllers`. Controllers are never inferred from files.
3. Create `nrx-<pid>-<start time>-<counter>`. An existing name is never adopted: the next counter is
   tried, at most 16 times, then `Creation` with EEXIST. The new directory's inode is recorded at
   once, and the directory opened next must have it. The leaf is held by that directory descriptor
   with an exclusive `flock` for its whole life and is never re-resolved by path. Its
   `cgroup.type` must be `domain`.
4. Open `cgroup.kill` (Linux 5.14 or later; otherwise `Kill`) and the accounting files.
5. Write and read back `cgroup.max.descendants=0` and, with a memory budget, `memory.max`,
   `memory.swap.max=0` and `memory.oom.group=1`; `memory.events.local` must be readable. Any
   failure is `Limits`. A failure after creation removes the still-empty leaf, but only while its
   name still has the recorded inode; a replacement is left alone.
6. Check the handshake deadline, then spawn the trusted launcher exactly as before. A spawn error
   removes the leaf.

The launcher applies the per-process limits and reports `limits-v1`. The supervisor validates it,
confirms the launcher is still its unreaped child (so its PID cannot have been reused), writes the
PID to the leaf's `cgroup.procs`, and verifies that the leaf's only member is that PID and that
`/proc/<pid>/cgroup` names the leaf (`Attachment`, `Verification`; writing a zombie's PID succeeds
but moves nothing). Only then does it send the start acknowledgement, so Python never runs outside
the leaf and never runs at all if any tree step fails. Everything shares the original handshake
deadline.

**Sampling and enforcement.** On the caller's supervision thread, never on a new thread: every
`check_session` (so `send`, `check_heartbeat`, `poll`, `ensure_alive`, `health` and `is_running`)
reads the leaf, and the receive, write and drain wait loops read it at most every 10 ms, including
during the handshake. A sample reads `cpu.stat` `usage_usec` and, where the leaf has the memory
controller, `memory.current`, `memory.peak` and `memory.events.local`. Decision order: a memory
budget with a leaf-local `oom` event is `TreeBudgetExceeded { Memory }`; otherwise CPU time at or
above the budget is `TreeBudgetExceeded { Cpu }`. When the worker's exit is observed, or its stdout
closes or a write to it breaks first (a group OOM kill closes the pipes a few microseconds before
the exit can be waited for), a fresh sample that shows an exceeded budget replaces `WorkerExited`,
`StdoutClosed` or the I/O error; an OOM kill caused by an ancestor or the host is not attributed
and keeps the original error. A failed read (the leaf was removed or
replaced) retires the session with `Io`. Memory is enforced by the kernel; CPU is enforced by
retiring the session.

**Cleanup.** Within the existing cleanup reserve: the existing process-group SIGKILL; then, unless
the supervisor finds itself inside the leaf, `cgroup.kill` (recursive and PID-free, so it also runs
after ownership of the direct child is lost). The self-check fails safe: if `/proc/self/cgroup`
cannot be read, or has no unified entry, the supervisor counts as inside and no kill is written.
Then cleanup waits until the child is reaped and the leaf reports `populated 0`, takes the final
sample and removes the leaf only if its name still has the leaf's inode. Whatever is unfinished at
the deadline goes to the existing bounded reaper as one entry, child and leaf together; the reaper
repeats the self-check before every kill and releases the admission slot only when both are gone.
Drop never waits beyond the reserve.

### Alternatives considered

- **procfs accounting with a subreaper.** Rejected: a process that exits takes its CPU with it,
  and summing per-process figures double-counts shared memory (here summed VmRSS was five times
  PSS). procfs survives only as the test oracle.
- **`clone3(CLONE_INTO_CGROUP)`.** Would leave no attach window, but needs unsafe code or
  standard-library support; the crate forbids unsafe code.
- **A kernel CPU rate limit (`cpu.max`) or a tasks limit in the leaf.** Out of this increment: a
  rate is not a lifetime budget, and the operator's parent `pids.max` already bounds tasks.

## Unavailable mode

1. **Not configured** (the default). `applied_tree_budget()`, `tree_usage()` and
   `CleanupReport::tree` are `None`. Aggregate CPU and memory are neither measured nor bounded;
   only the per-process limits apply. Launch, heartbeat, timeout, cleanup and restart behaviour
   are unchanged.
2. **Configured, but the host cannot provide it.** Launch is refused with `TreeSetup` and never
   runs without the budget. At `Filesystem`, `Controllers`, `Creation`, `Limits` and `Kill` no
   child is spawned; at `Attachment` and `Verification` the launcher is still waiting, so Python
   never ran. Under `WorkerSupervisor` a refused replacement is charged to the restart budget before
   it is attempted and recorded as `WorkerFailure::Launch`, as for any failed replacement; the
   initial `WorkerSupervisor::start` and a direct `PythonWorker::launch` return the error. Typical hosts: cgroup v1 only (`Filesystem`); hybrid hosts
   give CPU budgets but refuse memory (`Controllers`); kernels before 5.14 (`Kill`); a read-only or
   undelegated parent (`Creation`, EROFS or EACCES); no swap accounting (`Limits`); a threaded
   parent (`Creation`); a supervisor outside the delegated subtree (`Attachment`, EACCES).
3. **Not Linux GNU/musl.** `UnsupportedPlatform` before launch, as before.

## Supported host assumptions

- Linux GNU or musl, kernel 5.14 or later, cgroup v2 mounted (pure, or the unified hierarchy of a
  hybrid host). `memory.peak` needs 5.19 or later and is reported as absent before that.
- A delegated parent directory: the supervisor's user may create directories in it, and the
  supervisor runs inside the same delegated subtree, so that it can write the common ancestor's
  `cgroup.procs` (the kernel's delegation rule). The parent is not threaded.
- For a memory budget: `memory` in the parent's `cgroup.subtree_control`, `memory.swap.max` and
  `memory.events.local`.
- This library is the only reaper of its children (unchanged).

**Recommended operator layout.** Root prepares `<root>/{supervisor,workers}`, enables controllers
top-down, and sets root-owned ceilings on `workers` (`memory.max`, `memory.swap.max`, `pids.max`,
`cgroup.max.descendants`, `cgroup.max.depth`). Root then gives the supervisor's user only the
`workers` directory and the `cgroup.procs` files of the common ancestor and of `supervisor`, and
starts the supervisor in `supervisor`. The CI job `python-tree-budget` builds exactly this layout.
Under systemd, `Delegate=yes` gives the same shape with the unit's `MemoryMax` and `TasksMax` as
ceilings; a worker there can disable controllers below it, which the next sample detects and fails
closed. The systemd layout is an untested assumption; deployment supervision belongs to B07.

**Stale leaves.** If the supervisor itself dies, its trees keep running in their leaves:
`memory.max` and the per-process limits still apply, the CPU budget does not. A live leaf's lock is
held, so an operator can find stale ones with `flock -n <leaf> true`, then write `1` to the leaf's
`cgroup.kill`, wait for `populated 0` in `cgroup.events` and `rmdir` it. No automatic sweep is
provided.

## Measurements

Local values are from this host (Linux 6.18.44, 4 CPUs, HZ=250, no swap, hybrid cgroup v1/v2 with
the memory controller on v1, so CPU only): the 17 delegated scenarios run as `nobody` five times on
the final tree, each run passing all 17. CI values are from the two runs of the `python-tree-budget`
job on `4c4a534` (PR #48, one push run and one pull-request run), each passing all 24 ignored tests
once. Both runners were GitHub-hosted Ubuntu 24.04 with 4 CPUs, HZ=1000, systemd 255 and a pure
cgroup v2 mount with `memory_recursiveprot`. One ran Linux 7.0.0-1018-aws with 3 GiB of zram swap,
the other Linux 7.0.0-1020-azure with a 3 GiB swap file; a memory budget sets the leaf's
`memory.swap.max` to 0 on both. Details are in
[Delivery-Status, M02.07](Delivery-Status.md#m0207--wp-a05--bound-extension-resource-use-as-a-group).

| Quantity | Local (5 runs) | CI (2 runs) | How |
|---|---|---|---|
| Accuracy of `cpu.stat` against each process's own `getrusage` (worker, two children and a setsid double-fork orphan, about 1.23 s in all) | +7.0 to +8.8 ms | +8.4 to +9.1 ms | `descendant_cpu_aggregated`; the excess is fork and exit work the oracle cannot see |
| CPU overshoot of a 1 s budget, 2 burners, during a request | 7.8 to 22.6 ms at detection; 12.5 to 27.5 ms in the final sample after cleanup; returned after 0.50 to 0.51 s | 5.1 to 14.7 ms at detection; 8.4 to 16.6 ms final; returned after 0.49 to 0.50 s | `cpu_budget_enforced_during_request`, under a 10 s timeout, cleanup included |
| During the handshake | 1.7 to 21.7 ms; launch refused after 0.52 to 0.55 s | 17.8 to 21.7 ms; refused after 0.52 to 0.53 s | `cpu_budget_enforced_during_launch` |
| Idle, polled every 50 ms | 6.6 to 26.4 ms | 20.5 to 27.4 ms | `cpu_budget_detected_at_idle_poll` |
| The worker closes stdout the moment its leaf reaches the budget | 0.3 to 6.1 ms; reported as the budget every time | 1.6 to 1.9 ms; reported as the budget | `cpu_budget_attributed_at_closed_stdout` |
| The tree exceeds its budget, then the worker exits with no supervision call in between | 1.23 s measured at the next poll; reported as the budget | 1.23 s; reported as the budget | `cpu_budget_attributed_at_exit` |
| Python start-up charged to the leaf | 18.5 to 21.5 ms | 10.3 to 21.1 ms | last handshake sample |
| Shutdown of a tree with setsid escapees, nested children and a fork churn of up to 200 | 2.6 to 4.3 ms, leaf removed | 3.4 to 3.7 ms, leaf removed | `escaped_and_churning_descendants_killed` |
| Shutdown; drop | 2.6 to 4.0 ms; 1.3 to 2.6 ms | 3.4 to 4.0 ms; 1.2 to 2.3 ms | `shutdown_and_drop_remove_leaf` |
| Total wait, cleanup included, under a 300 ms total with a 100 ms reserve | blocked stdin and hang 201.4 to 202.5 ms; flood and closed stdout 2.4 to 3.0 ms | blocked stdin and hang 201.3 ms; flood and closed stdout 2.2 to 2.3 ms | `bounded_io_failures_under_tree` |
| Local control cadence (5 ms) during attach, enforcement and cleanup | largest gap 5.2 to 6.6 ms; 103 to 105 ticks | largest gap 5.1 to 5.2 ms; 103 ticks | `local_control_continues_under_tree_enforcement` |
| Attach (one cgroup migration) | 7 to 20 ms | not measured | design probe on this host; counted inside the handshake |
| One `cpu.stat` read | 0.4 to 12 µs | not measured | design probe on this host |

Memory needs the memory controller on cgroup v2, so these values come from CI only:

| Quantity | CI (2 runs) | How |
|---|---|---|
| A 64 MiB budget; two children touch 40 MiB each | The kernel's group OOM kill took the whole leaf, the worker and its two children (`oom_kill` read 4), and the supervisor reported the memory budget 24.8 to 41.7 ms after the request. The peak was exactly 64 MiB (67,108,864 bytes), never above; 2 limit events | `memory_budget_exceeded_kills_tree` |
| A 64 MiB limit on the leaf's parent and a 256 MiB budget; two children touch 50 MiB each | Reported as a plain worker exit (`WorkerExited`), not as the budget, after 41.7 ms: the leaf's own limit events 0, `oom_kill` read 4 | `ancestor_memory_limit_not_attributed` |
| A budget of 128 MiB plus 100 bytes; one child touches 32 MiB | Applied as 128 MiB, rounded down to the page. Peak and current 42.0 MiB (44,040,192 bytes, Python included), no limit event; shutdown 3.3 to 3.4 ms, leaf removed | `memory_within_budget_measured` |
| Cleanup of four children holding 256 MiB each (1.02 GiB charged) | 19.1 to 25.2 ms from shutdown to the leaf's removal, within the 100 ms cleanup reserve; removed, not deferred | `large_tree_cleanup_measured` |

## Compatibility

| Change | Who is affected | Migration |
|---|---|---|
| New `WorkerError::TreeSetup` and `WorkerError::TreeBudgetExceeded` | Exhaustive matches on `WorkerError` | Add arms (or a wildcard) |
| New `WorkerFailure::TreeBudget` | Exhaustive matches on `WorkerFailure` | Add an arm |
| New public field `CleanupReport::tree` | Struct literals and patterns without `..` | Add `tree: None` or `..` |
| `WorkerError::Cleanup` also wraps a tree cleanup that was not `Removed` or whose `cgroup.kill` failed | Tree-configured workers only | Match the cause through `Cleanup` as before |
| New types and builders | None | Additive; opt-in |
| Workers without a tree budget | None | Unchanged behaviour |

Inside the workspace only crate-internal code changed. The Python SDK and the launcher protocol are
unchanged.

## Trust assumptions and residuals

- **Not a security sandbox.** A worker runs as the supervisor's user and owns the files of its
  leaf: it can raise `memory.max` or `cgroup.max.descendants`, move its processes out through the
  delegated ancestor, pull another process of that user (the supervisor included) into the leaf,
  and remove and recreate the leaf. Only root-owned ceilings on the parent resist this. Real
  containment (a cgroup namespace with `nsdelegate`, or a separate worker user) stays open with B07.
- **Migration out.** A process that leaves the leaf is neither counted nor killed. Escaped-session
  containment for such processes stays open; `setsid` descendants that stay in the leaf are killed.
- **The CPU budget is checked, not enforced by the kernel.** Overshoot is the tree's CPU rate times
  the gap to the next sample: about 10 ms plus an accounting tick during an operation, the caller's
  poll interval when idle (the heartbeat interval is at most 60 s). Per-process RLIMIT_CPU stays the
  hard per-process bound. Each launch has a fresh budget, so one supervisor can use up to
  (restarts + 1) budgets.
- **Memory accounting** includes page cache, tmpfs and kernel memory; tmpfs files outlive
  `cgroup.kill`. The launcher's activity before attach stays charged to the supervisor's cgroup.
  Only the leaf's own `oom` event is attributed to the budget. The kernel's group OOM kill skips
  tasks with `oom_score_adj` -1000; the supervisor kills them through `cgroup.kill` when it retires
  the session.
- **Cleanup time grows with memory freed** (19 to 25 ms for about 1 GiB on the CI runners); a
  larger tree, or a slower host, can be `Deferred` past the reserve, and its admission slot stays
  held until the leaf is removed.
- **A sub-cgroup made by the worker** (after raising its limit) makes removal busy: the leaf stays
  `Deferred`, holding its slot, until the sub-cgroup is removed. There is no recursive removal.
- **A supervisor pulled into the leaf** is never killed: cleanup reports `SupervisorInside` and the
  reaper finishes once the supervisor has left. The same happens while the supervisor cannot read
  its own cgroup (for example with no free descriptor), until it can again. Automatic recovery is
  not provided. Before verification the self-check is skipped, since no untrusted code has run; a
  same-user worker of another launch could still pull the supervisor into an unverified leaf.
- **Attach cost** is one cgroup migration per launch, inside the handshake deadline; a migration
  briefly takes a global lock that can delay fork and exit elsewhere. The control-continuity test
  records the largest gap.
- **Not covered:** a tasks limit, a CPU rate limit, GPU limits, kernels before 5.14, other
  operating systems, an automatic stale-leaf sweep and deployment supervision (B07).

## Verification

Recorded in [Delivery-Status, M02.07](Delivery-Status.md#m0207--wp-a05--bound-extension-resource-use-as-a-group).
