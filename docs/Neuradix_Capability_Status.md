# Neuradix capability and evidence status

**Updated for `main` at `41bc653` (PR #36, 15 December 2026), including the integrated WP-A02.1–A02.5 increments (PRs #26, #27 and #31–#34) and the Gazebo-independent simulation requirement (PR #35), after the WP-A08 host (PR #20) and embedded (PR #22) actuator-permission and A04.4 generation-reservation (PR #24) increments.** The [merged-state inventory](implementation/WP-A01-Merged-State-Inventory.md) maps each active claim to its merge commit, paths, example and test. This register is the current
implementation record. Requirements and future work live in the
[Specification v0.6](Neuradix_Robotics_Platform_Functional_Specification_v0.6.md)
and [Implementation Plan v0.4](Neuradix_Implementation_Plan_v0.4.md).

## Integrated revisions and evidence

| Revision | Observed state |
|---|---|
| [Code baseline on main `d5fbd69`](https://github.com/KevinBusuttil/neuradix-robotics-platform/commit/d5fbd69b7b901ad8899b9c911ad09e265ff76636) | PR #7 integrates all six development increments and the merged PR #6 fixes; 15 library/tool crates and four executable examples, workspace 0.0.1. |
| [Current main `41bc653`](https://github.com/KevinBusuttil/neuradix-robotics-platform/commit/41bc65341db523328b28d0ff41e00d58b2501064) | PR #36 merge, 15 December 2026; members unchanged since `af4e59f`: 17 library/tool crates (`command-core` from PR #9, `gateway` from PR #34), four runnable example packages and one cross-build harness (`examples/embedded-actuator-target`, PR #22), workspace 0.0.1. [Main CI 49534770143](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49534770143) passed all four jobs. |
| [Codec implementation `b05baed`](https://github.com/KevinBusuttil/neuradix-robotics-platform/commit/b05baed366a91098b0bc0f0401c754d6974b6f46) | Canonical, versioned scalar wire identity and Uno ABI checks; later `7fc5225` only records evidence. |
| [Codec CI](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34248323298) | Host formatting, Clippy, 191 workspace tests/doctests and docs passed; the two AVR tests passed in their separate job. |
| [Integration CI](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34250744255) | Host and AVR jobs passed on PR #7's combined code before integration into main. |
| Historical review | Main `e39da5e` and development `c8aa467` remain the pinned pre-fix assessment in [Review and Strategy](Neuradix_Robotics_Platform_Review_and_Strategy_v1.0.md); they are not the current main/development split. |

## WP-A04 integration

[A04.1](implementation/WP-A04.1-Trusted-Evaluation.md) is integrated through
[PR #8](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/8), main
[`b4aae739`](https://github.com/KevinBusuttil/neuradix-robotics-platform/commit/b4aae73979c620e3b7c674af1623a2b014eae612).
Its merge tree matches the reviewed PR head; [merge CI](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34283480925)
passed. A04.1 records 64 focused tests (a workspace subset), 211 workspace
tests/doctests and both AVR checks, formatting, Clippy, docs and independent
no_std checks.

[A04.2](implementation/WP-A04.2-Command-Freshness.md) is integrated through
[PR #9](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/9), main
[`c127c7d`](https://github.com/KevinBusuttil/neuradix-robotics-platform/commit/c127c7d433b8e5a07f7a7df4b5a96cf6e6ed7a03).
Review corrected stale renewal time reviving expiry and non-finite lineage values
being lost in CLI explanations/series. Corrected head `665fd5d` passed
[CI 34288937294](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34288937294):
71 focused tests, 219 workspace tests/doctests, two AVR checks, three examples,
formatting, Clippy, docs and four independent no_std checks. The shared
`command-core` brings the workspace to 16 library/tool crates. Trusted durable
startup, clock relationship and periodic scheduling remain deployment obligations.

[A04.3 evidence and API migration](implementation/WP-A04.3-Slew-Alignment.md)
record shared host/MCU elapsed-time slew, explicit rate units, inward output
rounding and changing-period conformance. Implementation `56e8688` passed
[CI 34290519286](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34290519286):
88 focused and 236 workspace tests/doctests, two separate AVR checks, three
examples, formatting, Clippy, docs and four independent no_std checks.
[PR #10](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/10) merged
as `9dafdb7` after review of unchanged head `a81fab7` and passing
[current-revision CI](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34290766316).
The evidence document
distinguishes corrected CI failures, unavailable hardware and archived link debt.
No physical hardware, durable-storage or board timing/resource validation is
claimed. WP-A04 remains partial, ACC-05 incomplete and Gate A open.

**A04.4 integrated.** [PR #24](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/24) merged as `afe056d30d90254bb741f90b53f3efd42c772564`; [post-merge main CI 36523583284](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36523583284) passed. It adds
`neuradix_command_core::reservation`: a portable, `no_std`, allocation-free generation
allocator over a two-slot store contract (C1–C8), trusted-only provisioning behind a
non-default feature, strict reserved grants on both actuator boundaries and a Linux
host store, with fault-injection, subprocess-exit, allocation and MCU cross-compilation
evidence. A board store, physical power-cut
evidence, an epoch registry and a provisioning tool remain open; no hardware claim.
See [A04.4 evidence](implementation/WP-A04.4-Generation-Reservation.md).

**Live reserved startup integrated (M02.05).** [PR #46](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/46) merged as `da84f660ec8ec51654862e5ff369da207a32d36c`; [post-merge main CI 49768808183](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49768808183) passed. A live
actuator adapter on the host and embedded boundaries refuses an unreserved permission from its
first grant, with no driver call; Simulation and Replay adapters keep unreserved permissions as
the documented offline compatibility path. Software only: no board store, attestation of the live
descriptor or independent Embedded review. See [reserved permissions from the first live grant](implementation/WP-A04-Live-Reserved-Startup.md).

**Graph-bound host binding integrated (M02.06).** [PR #47](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/47) merged as `5d616ce08460564e9aa502fa9a6203f6bca2f98f`; [post-merge main CI 49785917447](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49785917447) passed. A resolved deployment graph lists its declared actuator command edges, and the host crate `neuradix-actuator-binding` binds a reviewed edge to the A04 reserved grant through trusted setup. A changed resolved identity, an undeclared or aliased edge, another driver, device, mode or receiver, and a graph role or a component called Safety confer no access. Software only: the reviewed deployment is not authenticated and its format is not fixed (WP-B02); no scheduler enforcement (WP-B07), embedded binding or board driver qualification (WP-B04/B05); the RFC-0019 amendment is Proposed and the independent Runtime review is pending. See [WP-A08 graph-bound authority](implementation/WP-A08-Graph-Bound-Authority.md).

**Worker tree budget integrated (M02.07).** [PR #48](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/48) merged as `40e1a4f31bc4de2a07e5ef876864d076f1d0f256`; [post-merge main CI 49825152407](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49825152407) passed, including the delegated cgroup v2 job with one evidence line for each of its 24 scenarios. A Linux worker launch configured with `TreeBudget` gets its own cgroup v2 leaf under an operator-delegated parent before Python runs: the supervisor enforces a lifetime CPU budget for the whole process tree on its own calls, the kernel an optional memory limit, and cleanup kills and removes the whole leaf. An unconfigured worker is unchanged. GPU limits, containment of processes that leave the leaf, other operating systems and deployment supervision (WP-B07) remain open; the RFC-0018 amendment is Proposed and the independent Runtime review is pending. See [WP-A05 worker tree budget](implementation/WP-A05-Worker-Tree-Budget.md).

**Bounded native reads integrated (M02.08).** [PR #49](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/49) merged as `a9ee98e0bfcb530f8d4f5e036eadd13f3e1ae57d`; [post-merge main CI 49888961616](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49888961616) passed all six jobs. `record inspect`, `replay run`, `record export`, `explain command`, `studio timeline`, `studio series` and `record migrate` read native input through one bounded reader: a regular file over the 256 MiB byte cap is refused from its size, the byte and 1,048,576-record caps hold while reading, a 16 MiB manifest cap holds before decoding, and native input may come from a pipe. Two lower-only flags apply to native input; MCAP input keeps its import limits. `studio series` still builds its whole report in memory. The RFC-0015 amendment is Proposed and the independent Runtime/test review is pending. See [bounded native reads](implementation/WP-A06-Bounded-Native-Read.md).

**Independent MCAP exchange integrated (M02.09).** [PR #50](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/50) merged as `a252d9bb15d8443e3872bf75d24ea55da9c10bad`; [post-merge main CI 50023736299](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/50023736299) passed all six jobs. Six files from the official Python `mcap` 1.3.1 writer (unchunked; raw and LZ4 chunks, with and without a data CRC and streamed without a summary; refused Zstandard), with five schema languages, eight channels and separate log and publish times, are imported and checked field by field, and exports round-trip through the official Python reader. Truncation, byte flips and removed chunks are detected as far as the CRCs and Statistics a file carries allow. Limits and measured peaks are documented separately for streaming, archive and UI queries, and the importer's copies, lists, decoded chunks and new schemas refuse with `OutOfMemory`. On `main`, under an address-space cap, any import can still abort within about 3 MiB of its start-up floor, and a file whose largest record comes last can abort it well above that floor; the fix is in review in [PR #51](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/51). `studio series` still builds its whole report in memory. The independent Runtime/test review and customer-scale workloads are pending, so WP-A06 and ACC-08 stay partial. See [MCAP exchange qualification](implementation/WP-A06-MCAP-Exchange-Qualification.md).

## WP-A05 integrated I/O, heartbeat and per-process resources

[PR #11](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/11) adds
validated protocol/storage limits, one deadline with cleanup reserve, Linux
nonblocking stdio, process-group cleanup and bounded deferred reaping. Failed
launch attempts consume the restart budget. [Implementation evidence](implementation/WP-A05-Bounded-Worker-IO.md)
records API migration, exact checks, OS scope and remaining acceptance. The PR
merged as `e12420a` after fixing small-limit SDK error reporting in `063d0d77`.
[Current PR CI 34318590924](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34318590924)
passed, including five SDK tests. This establishes integration of that bounded
increment, not full containment. The following counts retain their original revision.
Implementation `08d0f987` passed [PR CI 34293819208](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34293819208)
and its push run: 32 Python-crate tests/doctests, four separate SDK tests,
88 command regressions, 264 workspace tests/doctests, two separate AVR checks,
four examples, four independent no_std checks, formatting, Clippy and docs.
Nested subprocess reports are not double-counted; focused tests overlap workspace.
[PR #12](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/12) adds
[heartbeat health and bounded recovery](implementation/WP-A05-Worker-Heartbeat.md)
and merged as `5cda65a` with unchanged reviewed head `0cd31b7` and passing
[current PR CI 34320795164](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34320795164)
and push CI `34320791968`. Private validated monotonic due/expiry windows, idle probes,
matching replies, latched failure reasons and restart accounting are implemented
on main; final verification is tracked in its evidence document.
Implementation `58e2b224` passed [CI 34320430371](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34320430371)
and its push run: 55 Python-crate tests/doctests, six SDK tests, 88 command
regressions, 287 workspace tests/doctests, two separate AVR checks, four examples,
four independent no_std checks, formatting, Clippy and docs. The PR records
current-revision checks after final documentation/shared-observation changes.
[PR #13](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/13) adds
[Linux per-process CPU-time and address-space limits](implementation/WP-A05-Worker-Resource-Limits.md)
and merged as `741b5bc53ddf293c7d809497018dbc36f8a60b78`.
[Post-merge main CI 34327790906](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34327790906)
passed. This verified status correction does not change A05 implementation.
A required trusted native launcher installs and verifies
private validated limits before Python executes; auditable setup and exit results
preserve existing bounded supervision. Actual Linux enforcement and current
verification are recorded in that evidence document. Implementation `4742a1ce`
passed [PR CI 34324405885](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34324405885)
and push CI `34324402352`: 75 Python-crate tests/doctests (16 resource scenarios),
six SDK tests, 88 command regressions, 307 workspace tests/doctests, two separate
AVR checks, four examples, four independent no_std checks, formatting, Clippy
and docs. Counts exclude repeated subprocess reports. An opt-in Linux
process-tree CPU budget and memory limit are integrated in M02.07 (PR #48, `40e1a4f`); GPU limits,
escaped-session containment, other OS qualification and deployment supervision remain open. Test-only fixes in PR #29 (`4cb20e9`), PR #30 (`e41715c`) and PR #36 (`41bc653`: kill-safe fixture counters) change no worker behaviour. WP-A05/ACC-09 are partial; Gate A stays open.

## WP-A06 import and uncompressed writer integrated

[PR #14](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/14)
merged as `79286d1e16280fc3ecadb7fa94dc3e8f98af9fa3` with successful
[post-merge CI 34334529747](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34334529747).
Bounded maintained import and independent uncompressed/chunked/LZ4 producer
fixtures are integrated; see [import evidence](implementation/WP-A06-Bounded-MCAP-Import.md).

[PR #15](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/15),
merged as `3e47e7f973445d381473b3d35c1c9ee14452187a` with passing
[main CI 34350022456](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34350022456), adds validated uncompressed streaming, direct borrowed
payload writes, bounded definition/finalization state, CRCs and a correctly grouped
Statistics-only summary. Errors latch and only explicit successful finish permits
publication. CLI output uses a provisional File. Independent export decoding and
measured memory are tracked in [writer evidence](implementation/WP-A06-Bounded-MCAP-Writer.md).
Implementation `8674da3` passed [CI 34337776482](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34337776482):
44 recording and 336 workspace tests/doctests, independent export/CRC agreement,
all preserved conformance suites and writer RSS 3,024/3,128 KiB for 8/128 MiB payloads
against 64 MiB ceilings. Final-revision checks are tracked by the PR.
PR #14 review follow-ups bound channel lookup work and reject incomplete statistics;
the maintained parser's existing duplicate-key rejection has regression coverage.
WP-A06/ACC-08 remain partial pending broader interchange/scale
qualification. A04/A05 and Gate A retain their remaining acceptance criteria.
PR #36 (`41bc653`) pins Python 3.13 for the independent MCAP fixture venv in CI,
because the pinned `lz4==4.4.4` cannot be imported on 3.14; recording behaviour is
unchanged.

## WP-A07 single-processor replay integrated

[PR #16](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/16), merged as `88c8eb1015a96d5314b1314b623758c7d43100f1` after current-head review and passing PR CI 34380936422/push CI 34380929961,
adds `neuradix-runtime::replay` with bounded owned cases, immutable configuration/seed,
a separate evaluation schedule and original source timestamps. Each run calls a
selected factory and fresh processor; fixed-size error evidence and capped mismatch
diagnostics report exact per-tick comparisons. No output payload history is retained.
The executable example demonstrates unchanged-program agreement and changed-program
failure. The existing CLI still verifies record integrity. See
[A07 evidence](implementation/WP-A07-Program-Replay-Runner.md).
Pinned implementation CI 34380370682 passed: 346 workspace tests/doctests, 20 runtime tests/doctests, preserved A04/A05/A06 and independent MCAP checks, SDK, no_std and separate AVR conformance. WP-A07/ACC-07 remain partial; arbitrary graphs and closed-loop evidence are deferred.
At PR #16, WP-A01's integrated baseline supplied the prerequisite while its broader
inventory was partial; M02.01 later added the merged-state inventory. A04/A05/A06 and Gate A retain their open criteria.

## WP-A08 resolved identity and delayed feedback

[PR #17](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/17) merged as `11847e60010d67df636be067ece30ba19fff7da8`; [post-merge CI 34390070855](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34390070855) passed. Its bounded configuration, complete scalar schema/layout resolution and immutable identity reports are integrated. See [identity evidence](implementation/WP-A08-Resolved-Deployment-Identity.md).

Integrated PR #18 adds explicit validated evaluation-tick delays, required seed-history obligations, bounded deterministic instantaneous-cycle rejection and v3 identities for delayed graphs. Existing all-instantaneous v2 pins survive. [PR #18](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/18) merged as `b35de66a16df27af4187c0479ed6c8965d3c0239`; [post-merge CI 35144276426](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/35144276426) passed. Implementation PR CI 34403559830 passed: 363 workspace tests/doctests, 39 graph and six CLI graph tests, examples and preserved conformance suites. See [delayed-feedback evidence](implementation/WP-A08-Delayed-Feedback-Validation.md). No graph execution, runtime delay enforcement or actuator authority is supplied. At PR #18, WP-A08 stayed partial for runtime capability/physical driver permission separation; PRs #20 and #22 later added the host and embedded adapters (below). All other package and acceptance gaps remain.

## WP-A08 integrated host actuator permission

[PR #20](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/20) merged as `7b2be979f94c9fdf7c9192c4a85f11cef1993340` on 28 September 2026; [post-merge CI 36361418592](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36361418592) passed. It adds a private validated grant/configuration and an owned scalar driver adapter. Single-use command ports fix mode and trusted runtime evaluation time; requests are evaluated internally, while SafetyDecision remains informational. Missing, revoked and mismatched permissions select local safe output. Driver failures latch and expose bounded first/fallback results. See [host permission evidence](implementation/WP-A08-Actuator-Permission-Binding.md). Implementation PR CI 36351856315 passed: 378 workspace tests/doctests, 10 actuator tests plus five compile-fail API examples, guarded-driver example and all preserved A04/A05/A06/A07, SDK, no_std, MCAP and AVR gates; final-head PR CI 36352078681 and push CI 36352075505 passed. Embedded and physical driver qualification remains pending. No embedded, graph-execution, authentication, Manufacturing adapter or hardware support claim is added.

## WP-A08 integrated embedded actuator permission

[PR #22](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/22) merged as `ecc510e4f2581bd82ee551bf1e3a802c009b00ed` on 28 September 2026; [post-merge main CI 36478100811](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36478100811) passed. It adds `neuradix_embedded_core::actuator`: a `no_std`, allocation-free adapter owning one driver and the unchanged CommandGate. Trusted setup installs holder/capability/endpoint/mode permissions; components receive single-use ports with trusted mode and time. Reports separate gate selection from driver acknowledgement and never claim physical state; driver faults latch with one safe fallback and at most two calls per operation. Evidence (PR CI 36468189893 and push CI 36468133448 on the reviewed head, identical merged tree): 14 instrumented-driver tests, a zero-allocation counter, 10 compile-fail ownership checks, and release cross-compilation for thumbv6m/thumbv7em/riscv32imc with an allocator-symbol scan. No MCU execution, board driver, AVR Rust build or physical safety evidence exists. See [embedded permission evidence](implementation/WP-A08-Embedded-Actuator-Permission.md), which also records remaining A08 and Gate A acceptance.

## WP-A02 compact channels, migration, tooling and reference gateway

Integrated on 29 September 2026, each with passing post-merge main CI: [WP-A02.1](implementation/WP-A02-Compact-Channel-Binding.md) verified channel manifest and no_std envelope binding (PR #26, `d25344c`, [CI 36525272234](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36525272234)) and its digest-verification correction (PR #27, `df37afc`, [CI 36528239753](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36528239753)); [WP-A02.2](implementation/WP-A02-Legacy-Recording-Migration.md) provenance-checked legacy migration (PR #31, `fdefa3d`, [CI 36557513776](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36557513776)); WP-A02.3 bounded `record migrate` (PR #32, `520c8e9`, [CI 36564383664](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36564383664)); WP-A02.4 `channel manifest`, `verify` and `table` (PR #33, `981e750`, [CI 36572617715](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36572617715)); and the [WP-A02.5 reference gateway](implementation/WP-A02-Reference-Gateway.md) (PR #34, `ffa6510`, [CI 36576646285](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36576646285)). The gateway is telemetry only and its example runs a simulated producer in one host process: no board, serial port, link session or peer attestation. [RFC-0024](rfcs/RFC-0024-Target-ABI-Wire-Layout-and-Cross-Device-Conformance.md) is drafted as Proposed (M02.03), with conformance fixtures for a wrong codec, compact-ID collisions, forged digest and table pairs, foreign routes, the authentic legacy recording's payloads and Rust/C++ agreement; it is not adopted. Its adoption through design review, WP-B06 link sessions and manifest exchange remain; WP-A02 and Gate A stay open.

## Capability inventory

| Capability | Integrated scope on main | Remaining work |
|---|---|---|
| Contracts/time/local queues | Scalar schemas, semantic hash, Rust generation, tagged clocks, no_std time and bounded local transport | A02/B01/B03 |
| Embedded codecs | Canonical name-sorted `neuradix.scalar-le.v2`, full wire identity, Rust/C++ generation, required decoder identity, wire manifests and explicit AVR ABI checks | Verified channel manifest and collision-checked compact-channel envelope integrated (WP-A02.1, PR #26); a post-merge P1 correction that verifies each table's digest against its bindings is integrated (PR #27); legacy recording migration fixture, pinned decoder and provenance-checked conversion integrated (WP-A02.2, PR #31); bounded `record migrate` CLI integrated (WP-A02.3, PR #32); channel manifest/verify/board-table CLI integrated (WP-A02.4, PR #33); reference host gateway with verified routing to generated decoders integrated (WP-A02.5, PR #34, `ffa6510`; telemetry only, simulated producer); link sessions and physical vectors: A02/A03/B05/B06 |
| Execution/control | Lifecycle and input-driven lockstep processor; offline graph validation; host scalar actuator-permission adapter (PR #20); embedded no_std owned-driver adapter (PR #22) | Reviewed-deployment format and scheduler enforcement of the graph-bound path (host binding integrated in M02.06), embedded graph binding, board generation store (portable allocator integrated in A04.4; Live enforcement integrated in M02.05), board/physical authority and deployed supervisor: A08/B02/B07 |
| Authority/health | Host scalar gate, lineage and FDIR; embedded gate/watchdog primitives; A04.1 numeric invariants, A04.2 command validity and A04.3 physical-unit slew | Board integration and rig evidence: A04/B03/C05 |
| Python | Bounded Linux I/O, cleanup, admission/reaper, heartbeat/recovery and per-process CPU/AS through PRs #11–#13; opt-in Linux process-tree CPU and memory budget (M02.07, PR #48) | GPU limits, containment of processes that leave the tree's cgroup, OS qualification and deployment remain: A05/B07 |
| Recording/replay | Native recording/digest and integrated bounded MCAP import, qualified against the official Python reader on representative files (M02.09, PR #50); optional channel codec/wire metadata integrated with WP-A02.2 (PR #31); native CLI reads bounded in every command that loads a recording (M02.08, PR #49; `record migrate` since WP-A02.3, PR #32); reusable single-processor re-execution with pinned cases and exact comparisons | A06 writer integrated; A07 single-processor runner integrated; broader interchange/scale and graph/closed-loop replay remain: A06/A07/C06 |
| Simulation | Fixed-step one-dimensional closed-loop AUV depth model and example only | **Pending:** mandatory Gazebo-independent reference simulator at Milestone 5 (C01/C02), Studio integration at Milestone 6 (C03/C04), and measured hardware/replay/HIL qualification at Milestone 7 (C05/C06, ACC-06/07/10). Reference scope and thresholds require decisions; current fixture does not satisfy these gates (PR #35, `af4e59f`; [acceptance contract](implementation/Gazebo-Independent-Simulation-Acceptance.md)). |
| Studio | Headless timeline/scalar inspection library and CLI | Graphical authoring, diagnosis and shared services: C03/C04 |
| Embedded runtime/link | Host-tested no_std core and serial CRC/sequence framing; actual AVR compiler checks for generated scalars; host reference gateway routing framed telemetry through a verified compact-channel mapping to generated decoders (WP-A02.5, integrated in PR #34 as `ffa6510`; telemetry only, simulated producer, no board or link session) | Link sessions, manifest exchange and peer attestation (WP-B06); complete firmware, flash/monitor, physical board execution, timing and stack: B04/B05/B06 |
| Networking/interop | Interfaces and plans | Network/shared-memory and ROS/MAVLink adapters: D03/E02 |
| Enterprise/fleet/AI/XR | Specifications and plans | Workers, fleet, model integration and XR: D01–D04/F01–F08 |

## Evidence vocabulary and limits

**Planned** means described only. **Implemented** means executable source with a
stated scope. **Independently interoperable** requires external fixtures/tools
for the claimed exchange. **Hardware-demonstrated** requires actual named
devices. **Supported** requires a maintained matrix, release gates, owner and
compatibility policy. These are separate evidence dimensions.

The independent C++ producer/reordered Rust consumer test validates the generated
scalar codec. It does not establish ROS or general MCAP interoperability.
AVR GCC 7.3.0 compiled/linked the supported ATmega328P harness and rejected
binary64 with the intended diagnostic. The harness uses 3,100 bytes of flash and
328 bytes of static SRAM; stack and hardware timing remain unmeasured.
See [Gate A implementation evidence](implementation/Gate-A-Embedded-Wire-and-ABI.md).

The workspace's two AVR tests are explicitly ignored by the ordinary test command
and executed in the separate AVR CI job. Host C++ and Python are required: a missing
or failing interpreter or compiler fails the tests that need it, with no local skip
(the last one, in the Python `worker` suite, was removed in M02.02), and CI requires
both before testing. See [Required tools and unavailable checks](implementation/WP-A01-Tool-Prerequisites.md).
No physical board, complete simulator,
hard-real-time profile, fleet scale or enterprise HA claim follows from these tests.

## Findings and closure status

| Finding | Current result | Work package | State |
|---|---|---|---|
| Semantic hash / authored wire order | Canonical v2 layout and separate wire identity implemented; independent reordered-endpoint regression passes | A02 | Generator defect fixed; compact-channel binding integrated in WP-A02.1 (PR #26), with its digest-verification correction integrated (PR #27); legacy recording migration integrated in WP-A02.2 (PR #31); `record migrate` CLI integrated in WP-A02.3 (PR #32); channel-manifest tooling integrated in WP-A02.4 (PR #33); reference gateway integrated in [WP-A02.5](implementation/WP-A02-Reference-Gateway.md) (PR #34, `ffa6510`); RFC-0024 drafted as Proposed (M02.03), not adopted; WP-B06 sessions remain open |
| AVR binary64 projection | Explicit Uno generation rejects binary64; portable header fails the real AVR compiler ABI guard | A03 | Unsafe projection fixed; independent device vectors, harness and `NRXV1` board result format integrated with host runs only ([M02.04](implementation/WP-A03-Device-Conformance-Vectors.md), PR #45, `01ea453`); physical board vectors, stack and timing remain open |
| Host authority/finite values | A04.1 integrated trusted evaluation time, private validated configuration, safe/final outputs; A04.2 integrated bounded command validity; A04.3 integrated physical-unit slew; M02.05 integrated reserved permissions from the first live grant (PR #46, `da84f66`) | A04 | Partial: board generation store (portable allocator and host store integrated in A04.4), board integration, physical safe response and timing/resource evidence remain open |
| Worker bounds | PRs #11/#12 integrate bounded Linux I/O/cleanup and heartbeat/recovery; PR #13 adds per-process CPU/AS limits; M02.07 adds an opt-in process-tree budget (PR #48, `40e1a4f`) | A05 | Partial: GPU limits, containment of processes that leave the tree's cgroup, other OS and deployment work remain |
| MCAP subset | PR #14 integrates bounded maintained import; PR #15 integrates bounded uncompressed output and independent export checks | A06 | Partial: bounded import/writer integrated; broader interchange/scale qualification remains |
| Replay CLI scope | `replay run` verifies the record digest; separate A07 runner invokes one selected Processor with exact comparison | A07 | Runner integrated; graph execution and ACC-07 closed-loop evidence remain open |
| Deployment resolution/feedback | PR #17/#18 integrated identity/delayed topology; PR #20 integrated a host permission adapter; PR #22 integrated the embedded owned-driver adapter; M02.06 integrated the host graph-bound binding (PR #47) | A08 | Partial: reviewed-deployment format and graph-bound embedded binding, board generation store (A04.4 integrated the portable allocator), board/physical driver qualification and runtime graph execution remain open |

WP-A01 has an integrated source baseline, compiler evidence and a CI-checked
[merged-state inventory](implementation/WP-A01-Merged-State-Inventory.md) (M02.01). The optional-tool
audit is recorded in [Required tools and unavailable checks](implementation/WP-A01-Tool-Prerequisites.md)
(M02.02). Its follow-ups are fixed: the inventory self-test in M02.02a, the MCU allocator scan
in M02.02b and the recording-tool checks in M02.02c. The independent Platform-lead review of
M02.01 and M02.02 is pending. RFC-0024 is drafted as Proposed (M02.03) and awaits adoption
through design review. Independent device conformance vectors are integrated (M02.04, PR #45,
`01ea453`); no board has run them. WP-A02 and WP-A03 are partial; their full acceptance criteria are
unchanged. **Gate A remains open.**

## How to update this register

Record the integrated commit, exact scope, toolchain/target, executed tests and
retained evidence. Preserve historical findings with their original revisions,
then record fixes separately. Publish workload limits only after representative
performance and failure experiments; source presence or a passing unit suite
does not establish deployment support.


## Pending Manufacturing integration

Neuradix Manufacturing is a planned platform consumer. The
[integration note](integrations/Neuradix-Manufacturing.md) records task/event requirements,
A08/B07/D03/selected F03 dependencies, conditional E02 and physical M3/M5 qualification.
No manufacturing adapter, runtime task endpoint or supported device profile is implemented on
`main` (the note was added by PR #19, `d4911fa`, 27 September 2026). Offline validation and existing host tests do not establish that support.
