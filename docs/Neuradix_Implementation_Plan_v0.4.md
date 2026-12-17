---
title: "Neuradix Robotics Platform — Detailed Implementation Plan"
author: "Busuttil Technologies Limited"
date: "8 September 2026"
version: "0.4 Draft"
status: "Current planning baseline; implementation status is separate"
supersedes: "Neuradix_Implementation_Plan_v0.3.md"
---

# 1. Purpose and authority

Implement the [Review and Strategy v1.0](Neuradix_Robotics_Platform_Review_and_Strategy_v1.0.md) and [Functional Specification v0.6](Neuradix_Robotics_Platform_Functional_Specification_v0.6.md) as a unified robotics development and operations platform from Arduino to enterprise. AI is optional. This plan supersedes the earlier AUV-first/embedded-later sequence and the earlier AI-workbench estimate.

This is the current planning baseline, with delivery evidence tracked in [Capability Status](Neuradix_Capability_Status.md). [PR #7](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/7) integrated the six development increments and the [PR #6](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/6) codec fixes into main at `d5fbd69b7b901ad8899b9c911ad09e265ff76636`. The [first Gate A increment](implementation/Gate-A-Embedded-Wire-and-ABI.md) has passing host and AVR compiler evidence. Later Gate A increments, through the WP-A02.5 reference gateway (PR #34, `ffa6510`, 29 September 2026), are recorded under each work package below. WP-A01 to WP-A08 all remain partial; Gate A is open. Estimates below retain the original planning basis and must be revised from measured remaining work rather than treating merged increments as completed work packages.

The acceptance horizon is one complete instrumented system spanning an actual Uno, one 32-bit MCU, Edge, integrated simulation/Studio and distributed workers. Broader domain and enterprise packs remain part of the programme through Gate F with their own release evidence.

# 2. Planning defaults and decision ownership

| Decision | Working default | Validation/change point |
|---|---|---|
| Tiny | Arduino Uno R3, generated bounded C++ and Arduino CLI | WP-A03/B05 must prove ABI, build and physical conformance |
| Native MCU | One RP2040 board; static executor first | WP-B04 may substitute a board with recorded rationale and equivalent acceptance coverage |
| Reference system | Instrumented motor/sensor rig or small mobile robot; retain AUV fixture | WP-C05 records actual sensors, safe state, calibration and operating envelope |
| Host | One supported Linux distribution/architecture first | WP-E03 publishes the exact tested host/toolchain matrix |
| Simulation | Gazebo-independent Neuradix simulator for the reference application; reusable physics engines permitted; retain fast AUV fixture | WP-C01/C02 qualify independence, stepping, imports, assets and fidelity; C05/C06 qualify hardware agreement |
| Studio | Local web UI plus shared Rust application/query services | WP-C03 records renderer/desktop decisions after a bounded performance spike |
| Communication | Bounded local channels, serial board gateway, Zenoh network candidate | WP-B06/D03 qualify transport behaviour; shared memory follows a measured need |
| Recording | Maintained MCAP implementation plus Neuradix metadata | WP-A06 validates independent interchange and limits |
| Server execution | Local worker, then two servers; optional Kubernetes adapter | WP-D01/D04 preserve run semantics; F01 qualifies enterprise availability |
| Languages | Rust trusted core, generated C/C++ on constrained targets, isolated host C++/Python extensions | Capability and ABI declarations govern placement |

The platform lead owns architectural integration; each work package has a role owner and an independent reviewer. Role labels do not assume additional employees. Procurement, dedicated staffing and access to physical test equipment are planning inputs, not actions performed by this documentation update.

## Mandatory simulation milestone decision — 6 November 2026

This scope amendment supersedes the headless-Gazebo-first default. Commercialisation milestones 5–7 map to existing Gate C packages; they do not replace Gates A–F or waive their dependencies.

| Commercial milestone | Mandatory outcome | Packages / acceptance |
|---|---|---|
| 5: Native simulation | Execute the selected reference application without Gazebo libraries, processes, services or an installed Gazebo distribution; include physics, required sensors/actuators, world/model loading and automated scenarios | C01/C02; ACC-06 development evidence |
| 6: Integrated Studio | Configure, run/step/reset and inspect that independent simulator through shared Studio/CLI services | C03/C04; ACC-10 |
| 7: Qualified integrated alpha | Demonstrate simulation, program replay and HIL, compare with measured hardware using predefined tolerances, and publish limitations | C05/C06; ACC-06/07/10; Gate C closure |

The platform lead and test/control owner must record the selected reference application, physical rig, operating envelope, sensor/actuator list, required physics, performance budgets, repeat counts and numerical/physical tolerances before C02 implementation and qualification trials. The motor/sensor rig or small mobile robot remains the planning default; an AUV has not been selected by this amendment. If selected, its acceptance scope must explicitly cover required buoyancy, hydrodynamics, thrusters and underwater sensors. Pending decisions block acceptance; they are not permission to omit evidence.

A third-party physics engine is permitted. Optional Gazebo interoperability cannot satisfy these milestones. The existing one-dimensional AUV fixture is retained as a regression and is insufficient by itself. See the [simulation acceptance contract](implementation/Gazebo-Independent-Simulation-Acceptance.md).

The original C01/C02, Gate C and total effort ranges below predate this scope change and are **not validated estimates for the revised scope**. Re-estimate after the bounded backend spike and reference-scope decision; no revised delivery date is implied.

# 3. Gates, dependencies and effort

| Gate | Outcome | Work packages | Effort (engineer-weeks) |
|---|---|---|---|
| A | Trustworthy baseline | WP-A01, WP-A02, WP-A03, WP-A04, WP-A05, WP-A06, WP-A07, WP-A08 | 9–17 |
| B | Cross-target foundation | WP-B01, WP-B02, WP-B03, WP-B04, WP-B05, WP-B06, WP-B07 | 17–31 |
| C | Integrated alpha | WP-C01, WP-C02, WP-C03, WP-C04, WP-C05, WP-C06 | 18–32 |
| D | Distributed alpha | WP-D01, WP-D02, WP-D03, WP-D04 | 11–19 |
| E | Supported first release | WP-E01, WP-E02, WP-E03, WP-E04, WP-E05 | 14–25 |

Engineer-week estimates are original rough planning ranges for remaining implementation, integration, focused tests and package documentation. They assume competent contributors familiar with the code, available reference hardware and substantial reuse of existing foundations. They exclude general support/consulting interruptions, procurement lead time, certification, broad ecosystem parity and Gate F.

The A–E total is **69–124 engineer-weeks**. With two engineers at 70% allocation, effective capacity is 1.4 engineer-weeks per calendar week: approximately **49–89 calendar weeks** before additional procurement or external pilot delays. This is a capacity scenario, not a committed release date. One engineer at the same allocation implies approximately 99–178 weeks. Re-estimate after A and after the first board/simulator spikes; use actual available capacity rather than assuming two full-time resources.

The critical path is A02/A03/A04/A08 → B01/B02/B03 → board/gateway/Edge integration → simulation/Studio/HIL → distributed run evidence → release qualification. Independent packages may overlap only after their interface dependencies are stable. Dependencies below refer to implementation completion needed for acceptance; design/spike work may begin earlier without claiming the dependent package complete.

```mermaid
flowchart TD
  A["A: trusted baseline"] --> B["B: project and actual boards"]
  B --> S["Simulation and HIL"]
  B --> U["Studio and authoring"]
  S --> C["C: integrated alpha"]
  U --> C
  C --> D["D: distributed runs"]
  D --> E["E: supported workflow"]
  E --> F["F: qualified extension packs"]
```

# 4. First 90 days: capacity-limited execution plan

At the two-person/70% scenario, a 12-week planning window provides about 16.8 engineer-weeks. Reserve roughly 12–15 for foundation fixes and early compiler/board integration, with the balance for review and discovered rework. The upper A estimate alone exceeds that capacity; therefore B–C completion is not a 90-day commitment.

| Window | Primary work | Parallel investigation | Review evidence |
|---|---|---|---|
| Weeks 1–2 | A01; reproduce identity, AVR and authority defects; choose integration baseline | Define rig, available boards and package owners | Reproduction fixtures, chosen targets and updated estimates |
| Weeks 3–4 | A02/A03/A04 fixes and target ABI checks | B01 project example; MCAP/worker edge-case fixtures | Reviewed protocol/authority decisions; actual target compilation |
| Weeks 5–6 | A05/A06/A08; A07 runner as capacity permits | Board HAL/static-loop spike; simulator API sketch | Bounded I/O/interchange/identity evidence; first board measurements |
| Weeks 7–8 | Close remaining A work; start B01/B02 | One serial/board session and initial Studio data view | Gate A review; immutable project/identity example |
| Weeks 9–10 | B02/B03 and first B04/B05 integration according to measured progress | Gazebo-independent physics-backend and stepping/import spike and Studio service contract | Placement errors, clock/reboot results and simulator decision record |
| Weeks 11–12 | Integrate the achievable board/control path; repair failures | Draft C01/C03 boundaries and next work orders | Retained physical evidence where executed; revised B–E backlog and capacity forecast |

Each review explicitly marks not-run hardware tests and unfinished work. If A exceeds available capacity, move downstream work rather than weakening the correctness gate or relabelling a prototype as complete.

# 5. Work package execution contract

For each package: open a bounded implementation PR referencing the WP ID, preserve unrelated code, include focused acceptance evidence, update affected RFCs/reference docs and the capability register, and retain artifact/test identities. Gate completion requires applicable cross-package acceptance tests, not only unit tests within the changed crate. Do not scaffold empty future subsystems as evidence of progress.

<a name="wp-a01"></a>

## WP-A01: Baseline and evidence

**Gate:** A · **Owner role:** Platform lead · **Dependencies:** None · **Estimate:** 1–2 engineer-weeks.

**Deliver:** Review the six development commits independently; inventory retained crates, examples and RFCs; select a reviewed integration baseline. Record exact toolchain and CI prerequisites. Keep main/development status separate until code is integrated.

**Acceptance:** A maintainer can map every claimed capability to a commit, example and test result. Python, C++ and board checks explicitly report executed, failed or unavailable; required release checks cannot silently skip.

**Primary risk:** Unreviewed prototype work being described as supported functionality.

**Progress:** Development and codec fixes are integrated through PR #7 (`d5fbd69`); later Gate A increments through PR #34 (`ffa6510`) are recorded under their work packages. The PR #7 baseline and its compiler evidence are recorded in Capability Status. The [merged-state inventory](implementation/WP-A01-Merged-State-Inventory.md) (M02.01) maps each active claim on `main` at `41bc653` to its merge commit, paths, example, cargo test target and evidence class, and CI checks it. Finish the optional-tool audit.

<a name="wp-a02"></a>

## WP-A02: Semantic and wire identities

**Gate:** A · **Owner role:** Contracts/runtime · **Dependencies:** [WP-A01](#wp-a01) · **Estimate:** 1–2 engineer-weeks.

**Deliver:** Define semantic schema identity separately from ordered wire layout, codec and codec version. Canonicalise layout or pin an explicit layout identity. Specify compatibility, compact endpoint-ID resolution and collision handling.

**Acceptance:** Two independently generated endpoints from reordered equal-width fields either decode identically or reject a layout mismatch. Mixed codec versions and ID collisions cannot silently decode data. Preserve a migration fixture for existing recordings.

**Primary risk:** Fixing a hash without versioning existing encoded data.

**Progress:** Canonical v2 scalar layout, full wire identity, manifests and identity-aware decoders are integrated. Reordered independent endpoints and codec mismatch rejection pass. A verified channel manifest and a collision-checked no_std compact-channel envelope are integrated in [WP-A02.1](implementation/WP-A02-Compact-Channel-Binding.md) (PR #26). A post-merge P1 finding showed that a table could pair one manifest's digest with another's bindings. A correction that recomputes and verifies the digest in the board-side `no_std` table (host tests and MCU cross-compilation only; no physical board run), with a generated board table, is integrated (PR #27). A legacy recording migration fixture produced by the historical `c8aa467` code, a pinned legacy decoder and an explicit, provenance-checked conversion to `neuradix.scalar-le.v2` with optional recording wire metadata are integrated in [WP-A02.2](implementation/WP-A02-Legacy-Recording-Migration.md) (PR #31). A bounded, native-to-native `neuradix record migrate` command with safe publication is integrated (WP-A02.3, PR #32). `neuradix channel manifest|verify|table` tooling over explicit binding specifications is integrated (WP-A02.4, PR #33). A reference host gateway that verifies the complete mapping before traffic and routes framed telemetry to generated decoders and typed handlers is integrated in [WP-A02.5](implementation/WP-A02-Reference-Gateway.md) (PR #34, merged as `ffa6510` on 29 September 2026). It is telemetry only, with a simulated producer: no board, no link session and no command path. [RFC-0024](rfcs/RFC-0024-Target-ABI-Wire-Layout-and-Cross-Device-Conformance.md) is drafted as Proposed (M02.03) and is not adopted; link sessions, manifest exchange and board-reported identity remain in WP-B06.

<a name="wp-a03"></a>

## WP-A03: Target-aware numeric projections

**Gate:** A · **Owner role:** Embedded · **Dependencies:** [WP-A01](#wp-a01), [WP-A02](#wp-a02) · **Estimate:** 1–2 engineer-weeks.

**Deliver:** Add target ABI/representation capabilities to C/C++ generation. Check byte width and numeric representation; define supported binary32, integers and bool. Reject unsupported binary64 on standard AVR or introduce an explicit conversion/codec with declared precision.

**Acceptance:** Actual Uno-toolchain builds reject unsupported binary64 safely. Board-generated supported payloads match host golden vectors, including boundaries, non-finite values where allowed and endianness. No eight-byte copy targets a four-byte double.

**Primary risk:** Host compiler conformance hiding AVR memory corruption.

**Progress:** Uno numeric selection and actual AVR compile/link/rejection tests are integrated. Host boundary vectors pass. M02.04 (integrated, PR #45, `01ea453`) adds [hand-written device vectors](implementation/WP-A03-Device-Conformance-Vectors.md), a C++ and Rust harness, the `NRXV1` board result format and a host checker; host runs match, and the AVR and bare-metal builds are compile-only. Physical Uno vectors, stack/timing measurements and the selected native MCU profile remain open.

<a name="wp-a04"></a>

## WP-A04: Trusted command evaluation and finite limits

**Gate:** A · **Owner role:** Safety/runtime · **Dependencies:** [WP-A01](#wp-a01) · **Estimate:** 1–2 engineer-weeks.

**Deliver:** Authorize using trusted evaluation time; validate source age, lease epoch, sequence and deadline separately. Make invariant-bearing configuration private. Reject invalid numeric inputs and bounds; validate safe values and final output. Align host and embedded slew semantics in physical units per time.

**Acceptance:** Expired, stale, duplicate, future-skewed and non-finite commands produce a specified outcome. Tests cover reboot/lease epoch, NaN limits and changing evaluation periods. The chosen rig documents its actual safe response.

**Primary risk:** Confusing sender timestamps or CRC with trusted authority.

**A04.1 integrated:** PR #8 merged as `b4aae739`; trusted runtime evaluation time, private validated numeric configuration, explicit safe-output rejection and final-output checks are implemented. See [A04.1 evidence](implementation/WP-A04.1-Trusted-Evaluation.md).

**A04.2 integrated:** PR #9 merged as `c127c7d` after correcting delayed-renewal and non-finite CLI audit findings. Shared host/no_std validation enforces source age/future skew, deadlines, sequences, generations and accepted-command watchdog expiry, including idle ticks. Trusted startup must durably reserve generations (integrated at software level in A04.4; a board store remains) and establish a supported shared timeline. See [A04.2 evidence](implementation/WP-A04.2-Command-Freshness.md).

**A04.3 integrated:** PR #10 merged as `9dafdb7` after review of unchanged head `a81fab7` and passing current CI. Host and MCU slew share units-per-second semantics from runtime evaluation time, with explicit API migration and actual-gate changing-period conformance. See [A04.3 policy and evidence](implementation/WP-A04.3-Slew-Alignment.md): 88 focused and 236 workspace tests/doctests plus two AVR checks passed. Physical safe response, board integration and timing/resource evidence remain missing. WP-A04 remains **partial**, ACC-05 incomplete and **Gate A open**.

**A04.4 integrated:** [PR #24](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/24) merged as `afe056d30d90254bb741f90b53f3efd42c772564`; [post-merge main CI 36523583284](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36523583284) passed. A portable, `no_std`, allocation-free durable generation reservation interface (`neuradix_command_core::reservation`), strict reserved grants on both actuator boundaries and a Linux host store, with fault-injection evidence. It maps the acceptance "Tests cover reboot/lease epoch" to restart and timer-rollover tests (E11, H10, E22, H13, R6) and ACC-05 "old leases cannot be resurrected" at software level only. See [A04.4 evidence](implementation/WP-A04.4-Generation-Reservation.md). A board store, the rig's physical safe response and timing/resource evidence remain; WP-A04 stays **partial** and **Gate A open**.

**M02.05 (integrated, PR #46, `da84f66`):** a live actuator adapter on the host and embedded boundaries now refuses unreserved permissions from its first grant, with no driver call; Simulation and Replay adapters keep unreserved permissions as the documented offline compatibility path. Before this step a live `new()` adapter accepted an unreserved first grant and drove its driver. See [reserved permissions from the first live grant](implementation/WP-A04-Live-Reserved-Startup.md), including its migration. Software only; WP-A04 stays **partial**.

<a name="wp-a05"></a>

## WP-A05: Bounded extension processes

**Gate:** A · **Owner role:** Runtime/SDK · **Dependencies:** [WP-A01](#wp-a01) · **Estimate:** 1–2 engineer-weeks.

**Deliver:** Bound protocol lines, queues and outstanding requests. Apply one deadline across write, read and cleanup; prevent blocking waits on a live child. Implement heartbeat health, process-tree termination and resource-limit policy with explicit OS support.

**Acceptance:** Workers that never read stdin, flood stdout, close stdout while remaining alive, hang or spawn children cannot indefinitely block the supervisor or grow queues without bound. Recovery obeys the restart budget.

**Primary risk:** Process separation being mistaken for complete resource or security isolation.

**Bounded I/O integrated:** PR #11 merged as `e12420a` after review, correction of the SDK error-envelope defect and passing current PR CI `34318590924`. Validated line/queue limits, one total operation deadline with cleanup reserve, nonblocking Linux stdio, process-group cleanup and bounded deferred reaping are integrated. Failed launches consume the restart budget. The reviewed revision passed 32 Python-crate tests/doctests, five SDK tests, 264 workspace tests/doctests and two separate AVR checks. See [A05 I/O evidence](implementation/WP-A05-Bounded-Worker-IO.md).

**Heartbeat integrated:** PR #12 merged as `5cda65a` with unchanged head `0cd31b7` and passing current PR CI `34320795164`/push CI `34320791968`. Validated monotonic due/expiry windows, idle ping/pong, matching-reply health, latched failures and bounded replacement polling are integrated. Requests/probes share one outstanding sequence; scheduling gaps and unrelated replies cannot refresh health. See [heartbeat policy, migration and verification](implementation/WP-A05-Worker-Heartbeat.md).

Heartbeat implementation `58e2b224` passed 55 Python-crate tests/doctests, six SDK tests, 88 command regressions, 287 workspace tests/doctests and two separate AVR checks, plus formatting, Clippy, examples, independent no_std and docs. Current checks also cover its integrated final revision.

**Per-process resource increment integrated:** [PR #13](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/13) merged as `741b5bc53ddf293c7d809497018dbc36f8a60b78`; [post-merge main CI 34327790906](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34327790906) passed. Private validated CPU-time/virtual-address-space policy and a trusted native Linux launcher install/verify equal soft/hard limits before Python executes. Setup failures, observed exits, inherited bounds and replacement accounting are explicit. See [resource policy, migration and verification](implementation/WP-A05-Worker-Resource-Limits.md). WP-A05/ACC-09 remain **partial**: aggregate process-tree CPU/RSS, GPU limits, escaped-session containment, other OS qualification and deployment supervision remain open. Gate A remains open.

Resource implementation `4742a1ce` passed PR CI `34324405885` and push CI `34324402352`: 75 Python-crate tests/doctests, six SDK tests, 88 command regressions, 307 workspace tests/doctests and two separate AVR checks, plus formatting, Clippy, migrated examples, four independent no_std checks and docs. Host/kernel and compiler checks do not supply physical acceptance evidence.

**M02.07 (integrated, PR #48, `40e1a4f`):** an opt-in [aggregate budget for a worker's process tree](implementation/WP-A05-Worker-Tree-Budget.md). Each launch configured with `TreeBudget` gets its own cgroup v2 leaf under an operator-delegated parent, attached and verified before Python runs. The supervisor checks the tree's lifetime CPU on its own calls, the kernel enforces an optional memory limit, and cleanup kills the whole leaf, including setsid escapees that stay in it. A host that cannot provide the budget refuses the launch, and a refused replacement under the supervisor is charged to the restart budget; an unconfigured worker is unchanged. Memory evidence runs only in CI. WP-A05 and ACC-09 stay **partial**: GPU limits, containment of processes that leave the leaf, other operating systems and deployment supervision with WP-B07 remain open.

<a name="wp-a06"></a>

## WP-A06: MCAP interchange and bounded recording

**Gate:** A · **Owner role:** Data/recording · **Dependencies:** [WP-A01](#wp-a01) · **Estimate:** 2–3 engineer-weeks.

**Deliver:** Adopt a maintained MCAP implementation behind the existing recording interface. Preserve full schemas, encodings, source/log times and Neuradix metadata. Support streaming and independently produced chunked/compressed fixtures; define limits for unsupported encodings.

**Acceptance:** Independent writers and readers agree on messages, payloads, schemas and timestamps. Unsupported data is explicitly rejected or retained opaquely; it is never silently omitted. Peak memory is measured against a declared budget.

**Primary risk:** Valid MCAP containers being advertised as decoded ROS/viewer interoperability.

**Bounded import integrated:** [PR #14](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/14) merged as `79286d1e16280fc3ecadb7fa94dc3e8f98af9fa3`; [post-merge CI 34334529747](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34334529747) passed. Pinned maintained parsing, private validated limits, capped uncompressed/LZ4 import, full opaque semantics, checked legacy conversion and independent producer/memory evidence are integrated. See [import evidence](implementation/WP-A06-Bounded-MCAP-Import.md).

**Bounded uncompressed writer integrated:** [PR #15](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/15) merged as `3e47e7f973445d381473b3d35c1c9ee14452187a` with passing [post-merge CI 34350022456](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34350022456). It replaces whole-recording buffering with synchronous direct output, validated admission/finalization/state budgets, latched failures, checked legacy conversion and provisional CLI files. Full definitions and raw source/log times survive; a Statistics-only summary has consistent offsets and CRCs. Independent Python export verification, timed failure/boundary tests and declared memory workloads are recorded in [writer evidence](implementation/WP-A06-Bounded-MCAP-Writer.md). PR #14 review follow-ups eliminate repeated channel scans and reject incomplete nonzero channel statistics; duplicate-key regressions confirm the pinned parser already rejects them. Implementation `8674da3` passed [CI 34337776482](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34337776482): 44 recording and 336 workspace tests/doctests, independent export/CRC checks, all declared memory budgets, preserved A04/A05/SDK/no_std/AVR checks and docs. Writer RSS was 3,024/3,128 KiB for 8/128 MiB workloads against 64 MiB ceilings. WP-A06/ACC-08 remain **partial** pending broader interchange/scale qualification. At PR #15, WP-A01 supplied the integrated source/compiler prerequisite while its broader evidence inventory was partial (see WP-A01 Progress). Gate A stays open.

**M02.08 (integrated, PR #49, `a9ee98e`):** [bounded native reads](implementation/WP-A06-Bounded-Native-Read.md) in every command that loads a recording. `record inspect`, `replay run`, `record export`, `explain command`, `studio timeline` and `studio series`, like `record migrate`, read native input through `NativeRecording::from_file`: a regular file over the 256 MiB byte cap is refused from its size, the byte and 1,048,576-record caps hold while reading, a new 16 MiB manifest cap holds before decoding, and native input may come from a pipe. Two lower-only flags apply to native input; MCAP input keeps its import limits. Reports over a manifest that repeats a channel take linear work, with unchanged output, and `explain command` refuses an instant its report cannot hold instead of panicking. Measured against a declared budget for success and refusal; `studio series` reports remain large (1.58 GiB at the byte cap). The RFC-0015 amendment is Proposed. WP-A06 and ACC-08 stay **partial**: M02.09 (integrated, PR #50) adds the independent reader; broader interchange and scale qualification and the independent Runtime/test review remain.

**M02.09 (integrated, PR #50, `a252d9b`; late-abort fix in review, PR #51):** [independent MCAP exchange qualification](implementation/WP-A06-MCAP-Exchange-Qualification.md). Six fixtures from the official Python writer (uncompressed records, raw and LZ4 chunks, LZ4 without a data CRC, LZ4 with no summary, and refused Zstandard) carry five schema languages, eight channels, three metadata records and 60 messages with separate log and publish times. Neuradix reads every message these files record or refuses the file; the official reader agrees on a full round trip and on the CLI's `record export` of a natively written file. Truncation, byte flips, removed chunks, malformed lengths, unsupported compression, constrained memory and failed finalisation are tested; whether a changed record or a removed chunk is detected depends on the CRCs and Statistics the file carries. Peak memory is recorded against declared budgets for success and refusal, separately for streaming, archive and UI queries. Message-index arrays are bounded by the record cap instead of the map-entries cap. The importer's copies, lists, decoded chunks and new schemas refuse with `OutOfMemory`. A file whose largest record came last aborted at 39 MiB in the vendor read buffer; in the follow-up (PR #51, in review) the importer grows that buffer itself, and probes before the vendor's parse, the LZ4 decoder and the manifest parse, so the same file is refused below its need and no sampled cap aborts the import. Small allocations without a fallible path remain. Customer scale is not observed and stays pending; WP-A06 and ACC-08 stay partial.

<a name="wp-a07"></a>

## WP-A07: Program replay semantics

**Gate:** A · **Owner role:** Runtime/test · **Dependencies:** [WP-A01](#wp-a01) · **Estimate:** 1–2 engineer-weeks.

**Deliver:** Separate record-integrity verification from program re-execution and closed-loop evaluation. Turn the existing lockstep-test pattern into a reusable runner with pinned component/configuration/clock/random inputs and comparison policies.

**Acceptance:** Changing a controller changes the replayed outputs and comparison result. The runner proves it executes the selected program. Existing CLI digest behaviour stays documented until an explicit CLI migration is approved.

**Primary risk:** A record hash passing while the changed program was never run.

**Single-processor runner integrated:** [PR #16](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/16) merged as `88c8eb1015a96d5314b1314b623758c7d43100f1` after review of unchanged head `410da4c` and passing current PR CI 34380936422/push CI 34380929961. It adds admitted immutable replay cases, a fresh-instance factory, a private evaluation clock, ordered exact per-tick output comparison and bounded reports. Configuration, seed, source data and evaluation schedule remain explicit. Invocation counters and changed-code/configuration regressions distinguish actual execution from a matching recording digest; declared labels and Rust type names are not binary attestation. `replay run` retains its existing integrity-only behavior. See [runner evidence](implementation/WP-A07-Program-Replay-Runner.md). Pinned implementation CI 34380370682 passed: 346 workspace tests/doctests, 20 runtime tests/doctests, preserved A04/A05/A06 and independent MCAP checks, SDK, no_std and separate AVR conformance. WP-A07 remains partial for broader program replay; ACC-07 remains partial while closed-loop criteria lack evidence. Gate A remains open.

<a name="wp-a08"></a>

## WP-A08: Resolved graphs and feedback boundaries

**Gate:** A · **Owner role:** Contracts/runtime · **Dependencies:** [WP-A01](#wp-a01), [WP-A02](#wp-a02) · **Estimate:** 1–2 engineer-weeks.

**Deliver:** Include resolved schema/layout identities and configuration in deployment identity. Define delayed feedback edges and reject instantaneous algebraic loops. Separate declared graph roles from runtime capabilities and physical driver permissions.

**Acceptance:** Changing a resolved schema changes deployment identity. A legal delayed control loop validates; an unqualified instantaneous cycle fails. A component labelled Safety cannot acquire actuator access from its label alone.

**Primary risk:** Declarative adjacency checks being treated as actuator-path enforcement.

**Resolved identity integrated:** [PR #17](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/17) merged as `11847e60010d67df636be067ece30ba19fff7da8`; [post-merge CI 34390070855](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34390070855) passed. Versioned declared/resolved identities, bounded canonical configuration and shared scalar layout resolution form the integrated baseline. See [identity evidence](implementation/WP-A08-Resolved-Deployment-Identity.md).

**Delayed feedback integrated:** [PR #18](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/18) merged as `b35de66a16df27af4187c0479ed6c8965d3c0239`; [post-merge CI 35144276426](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/35144276426) passed. Explicit 1..=1024 evaluation-tick boundaries with required seed history, a 65536-slot aggregate limit and deterministic instantaneous-subgraph DAG validation. Existing v2 identities are preserved; delayed graphs use v3 identities containing delay semantics. See [delayed-feedback evidence](implementation/WP-A08-Delayed-Feedback-Validation.md) for migration and verification. Implementation PR CI 34403559830 passed: 363 workspace tests/doctests, 39 graph plus six CLI graph tests, both graph examples and preserved A04/A05/A06/A07/SDK/no_std/MCAP/AVR checks. This is offline topology validation, not enforced runtime buffering/scheduling. At PR #18, WP-A08 stayed partial for runtime capability/physical driver permission separation and its evidence; PRs #20 and #22 later added the host and embedded adapters (below). A01/A02 integrated baselines supply prerequisites; their broader acceptance remains partial. Gate A remains open.

**Host actuator permission increment integrated:** [PR #20](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/20) merged as `7b2be979f94c9fdf7c9192c4a85f11cef1993340`; [post-merge CI 36361418592](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36361418592) passed. One privately owned driver, explicit trusted lease/endpoint permission, fixed-mode/runtime-time command ports, internal SafetyGate evaluation, immediate safing, revocation and latched driver faults. Graph labels and diagnostic decisions cannot authorize dispatch through this adapter. See [permission evidence](implementation/WP-A08-Actuator-Permission-Binding.md). Implementation PR CI 36351856315 passed 378 workspace tests/doctests, all new adapter/API checks and the preserved conformance suites. Existing integrations must migrate deliberately; embedded/physical driver enforcement and deployed graph execution remain unqualified. WP-A08 remains partial and Gate A open.

**Embedded actuator permission increment integrated:** [PR #22](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/22) merged as `ecc510e4f2581bd82ee551bf1e3a802c009b00ed`; [post-merge main CI 36478100811](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36478100811) passed. It adds the allocation-free `no_std` owned-driver boundary in `neuradix-embedded-core`, reusing command-core validity/slew semantics, with instrumented-driver, allocation, compile-fail and MCU cross-compilation evidence. See [embedded permission evidence](implementation/WP-A08-Embedded-Actuator-Permission.md). Remaining A08 acceptance: graph-to-binding through trusted setup (with B02/B07), a board generation store (durable generation reservation is integrated at software level as A04.4) and board driver qualification (with B04/B05 and A04/ACC-05). WP-A08 remains partial and Gate A open. The increment recommended after PR #22, the shared trusted-startup generation reservation (A04/A08) rather than Gate B or Manufacturing work, merged as A04.4 in PR #24 (`afe056d`, 29 September 2026; see WP-A04); a board generation store remains with B04/B05.

**M02.06 (integrated, PR #47, `5d616ce`):** a [graph-bound binding path](implementation/WP-A08-Graph-Bound-Authority.md) on the host. `GraphReport::actuator_paths()` lists the declared command edges into actuator components of a resolved deployment, as declarations only, and the new `neuradix-actuator-binding` crate binds them to the host adapter through trusted setup: a reviewed deployment pins the resolved identity and approves each edge with its mode, driver endpoint, hardware identity, reservation receiver and limits. A changed identity, an undeclared or aliased edge, another driver, device, mode or receiver, a revoked generation and a label-only claim are refused; the only grant is the A04 reserved permission for the bound binding. Identity preimages and the CLI envelope are unchanged; a component with an empty node name, previously accepted, is now `missing-field`. The reviewed-deployment format stays with WP-B02, scheduler enforcement with WP-B07 and physical confirmation with WP-B04/B05; the embedded adapter is not bound. The independent Runtime review is pending. WP-A08 remains partial and Gate A open.

<a name="wp-b01"></a>

## WP-B01: Shared system model

**Gate:** B · **Owner role:** Architecture/contracts · **Dependencies:** [WP-A02](#wp-a02), [WP-A08](#wp-a08) · **Estimate:** 2–4 engineer-weeks.

**Deliver:** Define versioned project, robot, component, device, target, simulation binding, calibration and deployment models. Link geometry, units and frames to capabilities. Define migration rules and portable versus target-specific properties.

**Acceptance:** One example project represents Uno, native MCU, Edge and virtual bindings without duplicated hand-maintained contract definitions. Unsupported properties survive import or produce explicit errors.

**Primary risk:** Growing the project language before one complete example validates it.

<a name="wp-b02"></a>

## WP-B02: Project compiler and placement

**Gate:** B · **Owner role:** Contracts/tooling · **Dependencies:** [WP-B01](#wp-b01) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** Resolve packages, contracts, wire layouts, targets and assets into an immutable lock manifest. Produce target firmware inputs and host launch plans. Validate language/ABI, bounded buffers, capabilities, bandwidth, trust boundaries and timing assumptions; distinguish measured, analysed and unknown bounds.

**Acceptance:** A second machine resolves the same pinned inputs. Unsupported numeric types, over-budget buffers and unqualified timing paths fail with actionable diagnostics. Moving compatible logic changes placement artifacts without changing interface meaning.

**Primary risk:** Claiming automatic placement or schedulability without workload evidence.

<a name="wp-b03"></a>

## WP-B03: Clock, frame and unit conformance

**Gate:** B · **Owner role:** Time/control · **Dependencies:** [WP-A04](#wp-a04), [WP-B01](#wp-b01) · **Estimate:** 2–4 engineer-weeks.

**Deliver:** Implement required unit/frame checking and transform provenance for the reference system. Map embedded ticks to host time with rollover, reboot epoch and uncertainty. Separate simulation, monotonic and wall clocks; define age conversion rules.

**Acceptance:** Wrong units/frames are rejected or use an explicit versioned transform. Rollover, reboot and clock jumps cannot revive expired commands. Simulation clock pause cannot pause a real hardware safety watchdog.

**Primary risk:** A common timestamp type hiding incompatible clock meaning.

<a name="wp-b04"></a>

## WP-B04: Native MCU board package

**Gate:** B · **Owner role:** Embedded · **Dependencies:** [WP-A03](#wp-a03), [WP-A04](#wp-a04), [WP-B02](#wp-b02), [WP-B03](#wp-b03) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** Use one RP2040 board as the planning default, replaceable by an equivalent selected board through a recorded decision. Implement HAL binding, startup, static executor, bounded ports, watchdog, reset/health reporting and firmware identity. Qualify one executor before additional RTOS adapters.

**Acceptance:** Build, flash and monitor a physical board. Capture memory usage, observed timing and hardware safe-state response under sensor/serial failure and reset. Host and board execute the selected portable logic within declared numeric tolerances.

**Primary risk:** Adding many boards or executors before a board package is demonstrably maintainable.

<a name="wp-b05"></a>

## WP-B05: Actual Arduino Tiny package

**Gate:** B · **Owner role:** Embedded · **Dependencies:** [WP-A03](#wp-a03), [WP-A04](#wp-a04), [WP-B02](#wp-b02), [WP-B03](#wp-b03) · **Estimate:** 2–4 engineer-weeks.

**Deliver:** Create an Uno R3 board manifest, generated C++ static topology and Arduino CLI/toolchain integration. Budget application, drivers, interrupt/stack and communication memory. Include a simple instrumented sensor/actuator example and compact health/identity frames.

**Acceptance:** Flash a physical Uno; exchange independent conformance vectors; enforce communication-loss/lease-expiry response locally. Report flash and RAM, measured timing and reset behaviour. No host-only demonstration satisfies this package.

**Primary risk:** Treating generated headers as proof of usable Arduino firmware.

<a name="wp-b06"></a>

## WP-B06: Serial gateway and device sessions

**Gate:** B · **Owner role:** Embedded/data plane · **Dependencies:** [WP-A02](#wp-a02), [WP-A04](#wp-a04), [WP-B03](#wp-b03) · **Estimate:** 2–4 engineer-weeks.

**Deliver:** Implement bounded serial sessions and routing between Tiny/MCU and Edge. Preserve source identity/time; define sequence, duplicate, reconnect and reboot handling. Resolve compact endpoint IDs through a verified manifest. Authenticate capable network endpoints and declare the physical-link trust boundary.

**Acceptance:** Corrupt, truncated, duplicated and reordered frames are handled explicitly. Reconnection cannot reapply expired commands. Gateway loss invokes the board response; oversized traffic cannot exhaust board/host buffers.

**Primary risk:** Unbounded retries or telemetry traffic interfering with control traffic.

<a name="wp-b07"></a>

## WP-B07: Executable Edge graph and shared services

**Gate:** B · **Owner role:** Runtime · **Dependencies:** [WP-A04](#wp-a04), [WP-A05](#wp-a05), [WP-A08](#wp-a08), [WP-B02](#wp-b02) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** Implement runtime graph instantiation, lifecycle supervision, capability enforcement and structured health. Add the reference control/mission components, cancellation and configuration semantics. Expose application services used by both CLI and Studio; keep fast loops local.

**Acceptance:** A compiled project launches and stops cleanly, applies declared authority and recovers within its restart policy. Killing a non-critical extension or disconnecting the UI does not terminate local control. Control feedback follows the declared schedule.

**Primary risk:** A validator being mistaken for a live deployment supervisor.

<a name="wp-c01"></a>

## WP-C01: Native simulation service boundary

**Gate:** C · **Owner role:** Simulation · **Dependencies:** [WP-B01](#wp-b01), [WP-B03](#wp-b03), [WP-B07](#wp-b07) · **Estimate:** 2–4 engineer-weeks.

**Deliver:** Define versioned world, device-binding, stepping, reset, sensor and scenario interfaces. Separate model/firmware emulation from physical fidelity. Preserve the current AUV fixture as the fast deterministic backend and record backend capabilities.

**Acceptance:** The same component interfaces connect to a virtual device and the physical board binding. Reset, time stepping and run identity behave consistently; unsupported fidelity is visible.

**Primary risk:** Binding the platform project model directly to one simulator backend.

<a name="wp-c02"></a>

## WP-C02: Useful physics and scene integration

**Gate:** C · **Owner role:** Simulation/graphics · **Dependencies:** [WP-C01](#wp-c01) · **Estimate:** 4–7 engineer-weeks.

**Deliver:** Implement the mandatory Milestone 5 Gazebo-independent reference simulator behind the native API, using a qualified physics engine where useful. Pin engine/assets, load the reference world and robot, and import the selected URDF/SDF subset with explicit fidelity diagnostics. Provide the required joints, contacts, actuators and sensors plus CPU headless operation. Gazebo adapters are optional interoperability work and cannot fulfil this deliverable.

**Acceptance:** The reference model runs under the Neuradix project with observable frames, contact/controller state and solver settings. Import omissions are reported. A clean environment without Gazebo builds and runs the supported reference workflow; a pinned offline installation reproduces the scenario within predefined tolerances. Retain dependency and runtime evidence, automated stepping/reset/sensor/actuator/fault tests and model limitations as specified in ACC-06. Milestone 5 remains pending until these pass.

**Primary risk:** A thin launch wrapper being mistaken for an integrated simulation product.

<a name="wp-c03"></a>

## WP-C03: Studio engineering shell and inspection

**Gate:** C · **Owner role:** Studio/tooling · **Dependencies:** [WP-B07](#wp-b07), [WP-A06](#wp-a06) · **Estimate:** 4–7 engineer-weeks.

**Deliver:** Deliver a local web UI backed by shared Rust application/query services. Add project navigation, component graph, signals, clocks/frames, health, command lineage, recording timeline and firmware resource views. Keep large-data processing behind bounded native services initially.

**Acceptance:** An engineer opens live and recorded views with explicit live/sim/replay/stale labels. Queries and UI buffers stay bounded. Closing or overloading the UI leaves robot control unaffected.

**Primary risk:** Requiring a complete WASM/native renderer or XR stack before the core workflow works.

<a name="wp-c04"></a>

## WP-C04: Integrated edit-build-simulate-deploy workflow

**Gate:** C · **Owner role:** Studio/tooling · **Dependencies:** [WP-B02](#wp-b02), [WP-B04](#wp-b04), [WP-B05](#wp-b05), [WP-B06](#wp-b06), [WP-C02](#wp-c02), [WP-C03](#wp-c03) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** For Milestone 6, configure, run/step/reset and inspect the Gazebo-independent simulator through shared Studio/CLI services. Add minimal project, parameter, scene and binding authoring. Invoke the same validation/build/flash/launch services as the CLI. Present a target/deployment change preview and artifact identities. Preserve handwritten code while generating declared outputs.

**Acceptance:** One project is edited, simulated, built and flashed through documented UI/CLI paths. Invalid edits are explained before deployment. The user can identify exactly which configuration and firmware are active.

**Primary risk:** Deferring authoring until after the first integrated release.

<a name="wp-c05"></a>

## WP-C05: Software and hardware-in-the-loop harness

**Gate:** C · **Owner role:** Test/control · **Dependencies:** [WP-B04](#wp-b04), [WP-B05](#wp-b05), [WP-B06](#wp-b06), [WP-C02](#wp-c02) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** Create an instrumented motor/sensor rig or small mobile robot, plus its virtual counterpart. Define calibration, safe states and available current/thermal measurements. Run controlled communication, sensor, process and clock faults; support hardware test fixtures and retained evidence.

**Acceptance:** For Milestone 7, a declared test matrix executes on the Uno and selected MCU with the Gazebo-independent virtual counterpart. Compare measured physical behaviour against simulation using tolerances and repeat counts fixed before trials. Distinguish interface equivalence from physical-model accuracy. Hardware timing and fallback meet the rig-specific criteria selected before the trial. Retain calibration, faults, raw results and model limitations; unavailable hardware leaves qualification open.

**Primary risk:** Claiming current/thermal protection without the sensors and independent hardware needed to verify it.

<a name="wp-c06"></a>

## WP-C06: Incident reproduction and comparison

**Gate:** C · **Owner role:** Data/test · **Dependencies:** [WP-A06](#wp-a06), [WP-A07](#wp-a07), [WP-C03](#wp-c03), [WP-C05](#wp-c05) · **Estimate:** 2–4 engineer-weeks.

**Deliver:** Connect live graph recording to indexed storage and Studio. Bundle a regression case with exact inputs, program/config versions and comparison policy. Add integrity, program replay and closed-loop result views with clear distinctions.

**Acceptance:** A second engineer diagnoses a reference failure, changes the controller and reruns it. Standard MCAP tools decode supported exported messages. A replay is never presented as proof of an unobserved physical outcome.

**Primary risk:** Recording only the data while losing the executable environment.

<a name="wp-d01"></a>

## WP-D01: Local and distributed run workers

**Gate:** D · **Owner role:** Distributed systems · **Dependencies:** [WP-B02](#wp-b02), [WP-C01](#wp-c01), [WP-C06](#wp-c06) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** Define durable run submission, worker capability advertisement, leases, cancellation, heartbeat and idempotent result publication. Implement local mode and a two-server mode for independent scenarios. Label CPU/GPU and simulator-specific requirements.

**Acceptance:** One immutable scenario manifest runs locally and on both workers. Worker loss causes bounded retry or explicit failure; duplicate completion cannot corrupt accepted results. Cancellation and partial artifacts remain auditable.

**Primary risk:** Promising linear acceleration for one tightly coupled simulation world.

<a name="wp-d02"></a>

## WP-D02: Artifact and data catalogue

**Gate:** D · **Owner role:** Data/platform · **Dependencies:** [WP-A06](#wp-a06), [WP-B02](#wp-b02), [WP-D01](#wp-d01) · **Estimate:** 2–4 engineer-weeks.

**Deliver:** Store immutable run/package/model/firmware artifacts with checksums, metadata indexes, retention and bounded upload queues. Provide a filesystem implementation first and a compatible object-store backend for server mode; record ownership and access scope.

**Acceptance:** Artifacts can be verified, located, restored and reproduced after worker loss. Partial uploads cannot become accepted results. Retention does not delete pinned release evidence; storage-full behaviour is explicit.

**Primary risk:** Large data growth or silent evidence loss during retention.

<a name="wp-d03"></a>

## WP-D03: Routed network and data locality

**Gate:** D · **Owner role:** Data plane · **Dependencies:** [WP-B06](#wp-b06), [WP-B07](#wp-b07) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** Qualify Zenoh as the first native network backend; keep adapter types outside the public model. Define discovery scopes, site routing, traffic priorities and backpressure. Add shared-memory transfer for a selected large-payload path after profiling its ownership/lifetime needs.

**Acceptance:** Bulk recording cannot starve the reference command path. Partition/reconnect and overload tests preserve freshness and isolation. Published memory/latency measurements identify hardware, payloads and configurations.

**Primary risk:** Assuming a transport choice automatically supplies ROS compatibility or safety guarantees.

<a name="wp-d04"></a>

## WP-D04: Server operations and site independence

**Gate:** D · **Owner role:** Distributed/security · **Dependencies:** [WP-D01](#wp-d01), [WP-D02](#wp-d02), [WP-D03](#wp-d03) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** Add project/site identities, basic roles, worker quotas, audit, backup/restore and a desired-state service. Test disconnected sites. Keep Kubernetes as an optional deployment adapter, introduced when the worker protocol is stable; single-server operation remains supported.

**Acceptance:** Unauthorized project access is rejected; quotas isolate workloads. Server/UI loss preserves local continuation or safe state. Reconnect reconciles desired state without replaying old commands. A backup restores usable run metadata and artifacts.

**Primary risk:** Advertising enterprise high availability before multi-instance failover has been tested.

<a name="wp-e01"></a>

## WP-E01: Reproducible packages and controlled updates

**Gate:** E · **Owner role:** Release/security · **Dependencies:** [WP-B02](#wp-b02), [WP-B04](#wp-b04), [WP-B05](#wp-b05), [WP-D02](#wp-d02) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** Pin toolchains, dependencies, firmware targets and assets; implement bundle verification, signing metadata and release provenance. Define staged host/firmware updates and rollback/recovery for the selected board packages. Verify on the device where supported and document gateway responsibility otherwise.

**Acceptance:** Wrong-target or untrusted bundles are rejected at the declared boundary. Interrupted updates have a tested recovery path. Offline installs resolve all dependencies; the released package includes its support and license manifest.

**Primary risk:** Implying a Tiny board has secure boot or dual-bank rollback that its hardware does not provide.

<a name="wp-e02"></a>

## WP-E02: Qualified ROS interoperability

**Gate:** E · **Owner role:** Integrations · **Dependencies:** [WP-A06](#wp-a06), [WP-B03](#wp-b03), [WP-B07](#wp-b07), [WP-D03](#wp-d03) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** Implement one ROS client-library bridge with tested topic, service, action/cancellation, QoS and time mappings required by the reference workflow. Select a qualified ROS/Gazebo/driver matrix. Document representational losses and add external fixtures.

**Acceptance:** Independent ROS tools exchange the chosen sensor and command types correctly, including cancellation, clock and mismatch cases. Standard recordings remain readable. Native Neuradix runs without requiring ROS for its core semantics.

**Primary risk:** Treating a Zenoh endpoint or MCAP container as a complete ROS bridge.

<a name="wp-e03"></a>

## WP-E03: Installer, SDK and support surface

**Gate:** E · **Owner role:** Developer experience · **Dependencies:** [WP-C04](#wp-c04), [WP-E01](#wp-e01) · **Estimate:** 3–5 engineer-weeks.

**Deliver:** Package the supported Linux host workflow and host-driven Arduino/MCU builds. Publish SDK examples, component templates, package interfaces, CLI completion/help and a versioned compatibility/deprecation policy. Document tested host operating systems; broader desktop support is separately qualified.

**Acceptance:** A clean supported machine can install offline from a prepared bundle, create the example and complete the workflow using published instructions. Proposed commands cannot appear in current-command help as implemented features.

**Primary risk:** Committing to all operating systems and boards without maintainers or release tests.

<a name="wp-e04"></a>

## WP-E04: Release qualification and performance evidence

**Gate:** E · **Owner role:** Test/release · **Dependencies:** [WP-A04](#wp-a04), [WP-A05](#wp-a05), [WP-C05](#wp-c05), [WP-C06](#wp-c06), [WP-D04](#wp-d04), [WP-E01](#wp-e01), [WP-E02](#wp-e02), [WP-E03](#wp-e03) · **Estimate:** 3–6 engineer-weeks.

**Deliver:** Execute the acceptance catalogue on release candidates; add focused parser fuzzing and sustained overload, disconnect, worker-failure and recovery tests. Publish timing/resource/throughput procedures and results with exact environments. Record open limitations and release-blocking defects.

**Acceptance:** Every applicable release criterion has a retained result and reviewer. Required tool/hardware checks execute. Unknown or failed criteria block the relevant support claim; observed latency is not labelled an analytical worst-case bound.

**Primary risk:** A green generic CI run standing in for hardware and operational evidence.

<a name="wp-e05"></a>

## WP-E05: External engineer adoption and documentation

**Gate:** E · **Owner role:** Product/docs · **Dependencies:** [WP-C04](#wp-c04), [WP-C06](#wp-c06), [WP-D04](#wp-d04), [WP-E03](#wp-e03) · **Estimate:** 2–4 engineer-weeks.

**Deliver:** Recruit embedded/control, robotics integration and test/operations design partners. Publish tutorials, architecture/reference docs, troubleshooting, migration guidance and a versioned capability matrix. Observe real tasks and feed repeated friction into fixes.

**Acceptance:** Independent engineers reproduce a project without undocumented local files, compare diagnosis/setup effort and return for another task. Record outcomes rather than claiming majority adoption. Release docs match the actual artifacts.

**Primary risk:** Documentation demonstrating only an internal canned example.

<a name="wp-f01"></a>

## WP-F01: Enterprise availability and tenant isolation

**Gate:** F · **Owner role:** Distributed/security · **Dependencies:** [WP-D04](#wp-d04), [WP-E04](#wp-e04) · **Estimate:** 4–8 engineer-weeks.

**Deliver:** Implement and qualify redundant control-plane services, tenant isolation, resource quotas, disaster recovery and the optional Kubernetes deployment. Choose explicit recovery-time/recovery-point and workload targets with the pilot operator.

**Acceptance:** Failover, restore, noisy-neighbour and cross-tenant access tests meet the declared targets without disrupting site-local control. Publish the supported cluster topology and workload envelope.

**Primary risk:** Confusing a two-worker alpha with a highly available enterprise product.

<a name="wp-f02"></a>

## WP-F02: Fleet deployment and operations pack

**Gate:** F · **Owner role:** Fleet/operations · **Dependencies:** [WP-D04](#wp-d04), [WP-E01](#wp-e01), [WP-E04](#wp-e04) · **Estimate:** 4–8 engineer-weeks.

**Deliver:** Add inventory, staged rollout cohorts, site-aware desired state, approvals where operationally required, incident views and rollback campaigns. Define command/mission ownership and operator audit across disconnected sites.

**Acceptance:** A multi-site pilot demonstrates staged deployment, partial failure, disconnect/rejoin and recovery. Published fleet limits are based on the tested workload and traffic model.

**Primary risk:** Selecting fleet-size marketing numbers before measuring representative traffic.

<a name="wp-f03"></a>

## WP-F03: Additional board or industrial adapter pack

**Gate:** F · **Owner role:** Embedded/integrations · **Dependencies:** [WP-B04](#wp-b04), [WP-B05](#wp-b05), [WP-B06](#wp-b06), [WP-E03](#wp-e03), [WP-E04](#wp-e04) · **Estimate:** 3–6 engineer-weeks.

**Deliver:** For each selected board family or protocol, implement target/ABI, driver, transport and tooling bindings plus compatibility documentation. Examples include STM32, ESP32, CAN and demanded industrial interfaces. Assign a maintainer and renewal/release test budget.

**Acceptance:** The new pack passes its applicable conformance, timing, failure and update tests. The support matrix names the exact board/compiler/driver versions and unsupported operations.

**Primary risk:** Treating family-level support as proof that every board and peripheral works.

<a name="wp-f04"></a>

## WP-F04: Domain simulation and control pack

**Gate:** F · **Owner role:** Domain/simulation · **Dependencies:** [WP-C02](#wp-c02), [WP-C05](#wp-c05), [WP-E04](#wp-e04) · **Estimate:** 6–12 engineer-weeks.

**Deliver:** For one selected marine, ground or aerial use case, implement dynamics, sensors, control components, calibration and scenario evidence. Reuse the current AUV fixture where appropriate; integrate MAVLink when the selected vehicle needs it.

**Acceptance:** Domain experts review model assumptions; hardware/model comparisons quantify error and valid operating range. The domain pack meets its own release criteria and uses the shared system model.

**Primary risk:** Presenting an approximate model as a validated digital twin outside its operating range.

<a name="wp-f05"></a>

## WP-F05: Optional AI engineering pack

**Gate:** F · **Owner role:** AI/data · **Dependencies:** [WP-C06](#wp-c06), [WP-D01](#wp-d01), [WP-E01](#wp-e01), [WP-E04](#wp-e04) · **Estimate:** 4–8 engineer-weeks.

**Deliver:** Add one selected learning/model adapter, dataset conversion, preprocessing/action metadata, held-out evaluation and shadow execution. Offer Studio assistance through validated project edits. Keep uploads configurable and checkpoint/data terms separate from code licensing.

**Acceptance:** The conventional controller workflow remains usable without AI dependencies. A learned component follows the same time/authority/fallback interfaces and carries reproducible model/data provenance.

**Primary risk:** Provider-specific changes destabilising the core device and control APIs.

<a name="wp-f06"></a>

## WP-F06: Multi-robot and swarm pack

**Gate:** F · **Owner role:** Autonomy/distributed · **Dependencies:** [WP-F02](#wp-f02), [WP-F04](#wp-f04) · **Estimate:** 6–12 engineer-weeks.

**Deliver:** Implement membership epochs, task allocation, shared-state reconciliation and local-priority rules for one reference multi-robot domain. Retain v0.6 domain requirements for later marine/aerial expansions.

**Acceptance:** Partition/rejoin, coordinator loss and vehicle loss preserve defined local behaviour; collision/actuator limits override collective requests. Scale and communication assumptions are published.

**Primary risk:** Treating fleet administration and runtime robot cooperation as the same subsystem.

<a name="wp-f07"></a>

## WP-F07: XR engineering and supervision pack

**Gate:** F · **Owner role:** Studio/XR · **Dependencies:** [WP-C03](#wp-c03), [WP-C04](#wp-c04), [WP-F04](#wp-f04) · **Estimate:** 4–8 engineer-weeks.

**Deliver:** Build one qualified headset integration using shared state classes and semantic intent. Select web or native delivery based on an actual device spike; define comfort, accessibility and fallback criteria before adding a second runtime.

**Acceptance:** Live, estimated, predicted, simulated, stale and replay state remain distinct. Headset loss has no control impact; reviewed intent uses existing authority. Measured frame stability meets the chosen device criteria.

**Primary risk:** Assuming identical capabilities across browser, native and every headset.

<a name="wp-f08"></a>

## WP-F08: Flight and assurance discovery

**Gate:** F · **Owner role:** Assurance/flight · **Dependencies:** [WP-E04](#wp-e04), [WP-F04](#wp-f04) · **Estimate:** 3–6 engineer-weeks.

**Deliver:** Produce a bounded feasibility and evidence plan for one selected payload/flight use case: restricted runtime, hardware/OS selection, timing model, FDIR, toolchain assurance and qualification responsibilities. Preserve the full flight vision in the specification.

**Acceptance:** A reviewed mission-specific scope, gap assessment, prototype plan and separate cost/schedule exist. This work package does not deliver flight qualification or authorise operational use.

**Primary risk:** Giving a generic framework release a certification meaning it cannot carry.

Gate F estimates apply to one bounded pilot or pack as described. They are not a combined estimate for all supported boards, domains, enterprise configurations or qualification programmes. F08 estimates discovery only; implementation and mission assurance require a separately reviewed plan. F work may begin earlier when justified, but it must not consume capacity committed to unmet A–E gates without an explicit roadmap revision.

# 6. Acceptance catalogue and evidence format

Store release evidence under a versioned run/artifact identity. Each result records: test ID; source and deployment hashes; host/board/toolchain/OS; peripheral and firmware versions; workload, calibration, clock and transport settings; expected criterion; actual measurements; pass/fail/not-run; limitations; raw logs/recordings; and reviewer. Set hardware-specific deadlines and safe responses before the test. Required tests that cannot execute block the associated support claim.

<a name="acc-01"></a>

## ACC-01: Project continuity and offline operation

**Procedure:** Create one conventional-control project; build its local/sim/server manifests from pinned inputs; repeat on a clean supported host with dependencies prefetched.

**Pass evidence:** A second engineer repeats the workflow without hidden local files, AI configuration or a cloud account.

**Owners/work packages:** [WP-B02](#wp-b02), [WP-C04](#wp-c04), [WP-E03](#wp-e03), [WP-E05](#wp-e05).

<a name="acc-02"></a>

## ACC-02: Actual board and ABI conformance

**Procedure:** Build with the selected Arduino and MCU toolchains; run independent wire vectors on both physical boards; include unsupported binary64 and boundary-value fixtures.

**Pass evidence:** Unsupported layouts fail safely; supported data agrees; actual resource/timing and board identities are recorded.

**Owners/work packages:** [WP-A03](#wp-a03), [WP-B04](#wp-b04), [WP-B05](#wp-b05).

<a name="acc-03"></a>

## ACC-03: Identity, units and frames

**Procedure:** Reorder same-width fields, change resolved schema/configuration, use wrong units/frames, and change calibration.

**Pass evidence:** Equivalent semantic inputs behave as declared; incompatible wire/semantic conversions reject; behaviour-changing inputs alter resolved identity.

**Owners/work packages:** [WP-A02](#wp-a02), [WP-A08](#wp-a08), [WP-B02](#wp-b02), [WP-B03](#wp-b03).

<a name="acc-04"></a>

## ACC-04: Resources and placement

**Procedure:** Place over-budget buffers, unsupported components and a deadline across an unqualified link; stress declared queues and discovery.

**Pass evidence:** Compiler diagnostics identify the violated assumption; runtime overload follows the declared bounded policy; unknown timing is visible.

**Owners/work packages:** [WP-B02](#wp-b02), [WP-B04](#wp-b04), [WP-B05](#wp-b05), [WP-D03](#wp-d03).

<a name="acc-05"></a>

## ACC-05: Time and authority

**Procedure:** Inject expired, stale, duplicate, future-skewed, non-finite and invalid-range commands; reboot a device and roll over its timer.

**Pass evidence:** Trusted local evaluation produces the specified rejection/fallback; old leases cannot be resurrected. Report rig-specific measured response.

**Owners/work packages:** [WP-A04](#wp-a04), [WP-B03](#wp-b03), [WP-B06](#wp-b06).

<a name="acc-06"></a>

## ACC-06: Simulation and hardware-in-the-loop

**Procedure:** Execute the [Gazebo-independent simulation acceptance contract](implementation/Gazebo-Independent-Simulation-Acceptance.md). At Milestone 5, build/run the reference scenario in a clean Gazebo-free environment and exercise world loading, stepping/reset, sensors, actuators and declared faults. At Milestone 7, replace reference virtual devices with Uno/MCU bindings, calibrate sensors, run HIL/plant/transport faults and compare measured hardware with simulation and program-replay results.

**Pass evidence:** Retain exact artifacts, dependency/runtime inventories, commands, model/engine versions, seeds, calibration, raw traces, predefined budgets/tolerances and repeat counts. Contracts remain consistent; timing and physical model error meet the selected envelope and are reported separately from interface conformance. Missing hardware evidence or unresolved thresholds prevents Milestone 7 and Gate C closure. The AUV fixture alone, a Gazebo wrapper or a Gazebo-backed adapter cannot pass this requirement.

**Owners/work packages:** [WP-C01](#wp-c01), [WP-C02](#wp-c02), [WP-C05](#wp-c05).

<a name="acc-07"></a>

## ACC-07: Program replay and regression

**Procedure:** Capture inputs, run a changed controller, compare outputs, then run closed-loop scenarios with declared tolerance/repeats.

**Pass evidence:** The selected executable demonstrably runs; record integrity and counterfactual/physical outcome claims remain separate.

**Owners/work packages:** [WP-A07](#wp-a07), [WP-C06](#wp-c06).

<a name="acc-08"></a>

## ACC-08: Independent MCAP exchange

**Procedure:** Read independently produced chunked/compressed files and decode supported exports in independent tooling.

**Pass evidence:** Messages, encodings, schemas and timestamp provenance agree; unsupported inputs never silently lose messages; memory stays within budget.

**Owners/work packages:** [WP-A06](#wp-a06), [WP-C06](#wp-c06).

<a name="acc-09"></a>

## ACC-09: Extension containment

**Procedure:** Test blocked stdin, oversized/flooded stdout, live-child closed stdout, hangs, crashes and child-process cleanup.

**Pass evidence:** No unbounded supervisor wait/queue; deadline and resource-limit outcomes are explicit; reference control/fallback continues.

**Owners/work packages:** [WP-A05](#wp-a05), [WP-B07](#wp-b07).

<a name="acc-10"></a>

## ACC-10: Integrated Studio and CLI

**Procedure:** Edit project parameters and scene binding; validate, simulate, build, flash, inspect and diagnose through both interfaces.

**Pass evidence:** Shared services yield matching results and identities; invalid changes are explained; UI loss cannot stop local control.

**Owners/work packages:** [WP-C03](#wp-c03), [WP-C04](#wp-c04).

<a name="acc-11"></a>

## ACC-11: Distributed run recovery

**Procedure:** Run one manifest locally and on two workers; remove a worker during execution; duplicate completions and cancel jobs.

**Pass evidence:** Accepted results have a single verifiable identity; retries/cancellation are bounded; partial evidence is retained and labelled.

**Owners/work packages:** [WP-D01](#wp-d01), [WP-D02](#wp-d02).

<a name="acc-12"></a>

## ACC-12: Disconnect and overload

**Procedure:** Disconnect UI, gateway and server separately; saturate bulk upload; reconnect with old commands and queued telemetry.

**Pass evidence:** The declared local response occurs; old commands are rejected; bounded telemetry reconciliation does not starve control.

**Owners/work packages:** [WP-B06](#wp-b06), [WP-D03](#wp-d03), [WP-D04](#wp-d04).

<a name="acc-13"></a>

## ACC-13: Identity and access isolation

**Procedure:** Exercise unauthorized project/site access, quota exhaustion and audit queries; extend to multiple tenants for F01.

**Pass evidence:** Unauthorized access fails; quotas and audit isolate the qualified scope. Cross-tenant claims require the additional enterprise tests.

**Owners/work packages:** [WP-D04](#wp-d04), [WP-F01](#wp-f01).

<a name="acc-14"></a>

## ACC-14: Release, storage and recovery

**Procedure:** Install pinned bundles offline; reject wrong-target/untrusted artifacts; interrupt updates/uploads; fill storage and restore backups.

**Pass evidence:** Recovery matches the target capability; pinned evidence survives retention; accepted artifacts verify; unsupported secure-boot claims are absent.

**Owners/work packages:** [WP-D02](#wp-d02), [WP-D04](#wp-d04), [WP-E01](#wp-e01).

<a name="acc-15"></a>

## ACC-15: ROS bridge semantics

**Procedure:** Use independent ROS clients for selected topics/services/actions, cancellation, clock changes and QoS mismatches.

**Pass evidence:** Documented mappings and rejection/loss semantics hold for the qualified version matrix.

**Owners/work packages:** [WP-E02](#wp-e02).

<a name="acc-16"></a>

## ACC-16: Support and release evidence

**Procedure:** Review exact artifacts, toolchains, required execution logs, limitations, owners and upgrade policy for each advertised capability.

**Pass evidence:** No required test silently skips and no planned/development-only feature is marketed as supported.

**Owners/work packages:** [WP-A01](#wp-a01), [WP-E03](#wp-e03), [WP-E04](#wp-e04), [WP-E05](#wp-e05).

# 7. Requirement traceability

New v0.6 requirements are defined normatively in the functional specification. Existing subsystem requirement IDs remain in force for their declared scope. This table connects the cross-target additions to work and evidence; it does not claim those requirements are implemented.

| Requirement | Work packages | Acceptance evidence |
|---|---|---|
| NRX-PLAT-001 | [WP-B07](#wp-b07), [WP-C04](#wp-c04), [WP-E03](#wp-e03), [WP-F05](#wp-f05) | [ACC-01](#acc-01) |
| NRX-PLAT-002 | [WP-B01](#wp-b01), [WP-B02](#wp-b02) | [ACC-01](#acc-01), [ACC-04](#acc-04) |
| NRX-PLAT-003 | [WP-A08](#wp-a08), [WP-B02](#wp-b02) | [ACC-03](#acc-03), [ACC-07](#acc-07) |
| NRX-PLAT-004 | [WP-A02](#wp-a02), [WP-A03](#wp-a03) | [ACC-02](#acc-02), [ACC-03](#acc-03) |
| NRX-PLAT-005 | [WP-B02](#wp-b02), [WP-B04](#wp-b04), [WP-B05](#wp-b05) | [ACC-04](#acc-04) |
| NRX-PLAT-006 | [WP-A04](#wp-a04), [WP-B03](#wp-b03), [WP-B06](#wp-b06) | [ACC-05](#acc-05) |
| NRX-PLAT-007 | [WP-B04](#wp-b04), [WP-B05](#wp-b05), [WP-B07](#wp-b07), [WP-D04](#wp-d04) | [ACC-12](#acc-12) |
| NRX-PLAT-008 | [WP-A05](#wp-a05), [WP-B07](#wp-b07) | [ACC-09](#acc-09) |
| NRX-PLAT-009 | [WP-A07](#wp-a07), [WP-C06](#wp-c06) | [ACC-07](#acc-07) |
| NRX-PLAT-010 | [WP-A06](#wp-a06), [WP-C06](#wp-c06) | [ACC-08](#acc-08) |
| NRX-SIM-005 | [WP-C01](#wp-c01), [WP-C02](#wp-c02), [WP-C04](#wp-c04) | [ACC-06](#acc-06), [ACC-10](#acc-10) |
| NRX-SIM-006 | [WP-C05](#wp-c05), [WP-C06](#wp-c06) | [ACC-06](#acc-06), [ACC-07](#acc-07) |
| NRX-PLAT-011 | [WP-C01](#wp-c01), [WP-C02](#wp-c02), [WP-C05](#wp-c05) | [ACC-06](#acc-06) |
| NRX-PLAT-012 | [WP-C03](#wp-c03), [WP-C04](#wp-c04) | [ACC-10](#acc-10) |
| NRX-PLAT-013 | [WP-D01](#wp-d01) | [ACC-11](#acc-11) |
| NRX-PLAT-014 | [WP-B06](#wp-b06), [WP-D01](#wp-d01), [WP-D04](#wp-d04) | [ACC-11](#acc-11), [ACC-12](#acc-12) |
| NRX-PLAT-015 | [WP-D02](#wp-d02), [WP-D04](#wp-d04), [WP-F01](#wp-f01) | [ACC-13](#acc-13), [ACC-14](#acc-14) |
| NRX-PLAT-016 | [WP-E02](#wp-e02) | [ACC-15](#acc-15) |
| NRX-PLAT-017 | [WP-A01](#wp-a01), [WP-E04](#wp-e04), [WP-E05](#wp-e05) | [ACC-16](#acc-16) |
| NRX-PLAT-018 | [WP-F02](#wp-f02), [WP-F04](#wp-f04), [WP-F05](#wp-f05), [WP-F06](#wp-f06), [WP-F07](#wp-f07), [WP-F08](#wp-f08) | [ACC-16](#acc-16) |
| NRX-PLAT-019 | [WP-B03](#wp-b03) | [ACC-03](#acc-03), [ACC-05](#acc-05) |
| NRX-PLAT-020 | [WP-B04](#wp-b04), [WP-B05](#wp-b05), [WP-C05](#wp-c05) | [ACC-02](#acc-02), [ACC-06](#acc-06) |
| NRX-PLAT-021 | [WP-D01](#wp-d01), [WP-D04](#wp-d04), [WP-F01](#wp-f01) | [ACC-01](#acc-01), [ACC-11](#acc-11) |
| NRX-PLAT-022 | [WP-A03](#wp-a03), [WP-B01](#wp-b01), [WP-B02](#wp-b02) | [ACC-02](#acc-02), [ACC-04](#acc-04) |
| NRX-PLAT-023 | [WP-B06](#wp-b06), [WP-D03](#wp-d03) | [ACC-04](#acc-04), [ACC-12](#acc-12) |
| NRX-PLAT-024 | [WP-E01](#wp-e01), [WP-E03](#wp-e03) | [ACC-14](#acc-14), [ACC-16](#acc-16) |

# 8. Release and support policy

- **A:** static defects reproduced/fixed and reviewed baseline established; no hardware support implied.
- **B:** both actual boards and Edge satisfy applicable ACC-01–05/09/12; cross-target foundation only.
- **C:** ACC-06–10 demonstrate the integrated physical/simulated workflow, including mandatory Gazebo-independent Milestone 5 delivery and Milestone 7 hardware qualification; an alpha with a named target/backend matrix. Missing qualification evidence keeps Gate C open.
- **D:** ACC-11–14 demonstrate local/two-worker execution and basic operations; this is a distributed alpha, not enterprise high availability.
- **E:** all ACC-01–16 apply to the supported release matrix; exceptions remove the relevant advertised capability or delay that release. The selected hardware/host workflow is supported; broader Enterprise HA, domain, XR and Flight profiles remain separately versioned.
- **F:** each pack carries additional domain/operational tests and a named maintainer. Flight qualification is project-specific.

Use planned, implemented, independently interoperable, hardware-demonstrated and supported as separate evidence states. Experimental/Preview/Supported/Qualified-by-project remain distribution support labels; neither taxonomy is interchangeable with the other. A board compiling successfully is implementation evidence, not a hardware-demonstrated or supported claim.

# 9. Risk, dependency and decision register

| Risk / unresolved decision | Owner | Resolution gate |
|---|---|---|
| Main/development divergence and hidden skipped checks | Platform lead | A01 records exact integrated revisions and mandatory tool checks |
| Semantic/wire identity and AVR representation | Contracts + Embedded | A02/A03 before cross-device deployment |
| Trusted time, numeric limits and hardware enforcement | Safety/control | A04/B03/C05 before actuator trials |
| Target board availability, rig instrumentation and safe response | Embedded/test | B04/B05/C05; change the named target only with equivalent criteria |
| Physics/import fidelity and backend dependency support | Simulation | C01/C02 pin a backend and publish unsupported properties |
| UI scope and duplicated semantics | Studio/runtime | C03/C04 share services; defer native/WASM/XR parity until justified |
| Dataset/recording scale and retention | Data/platform | A06/D02 measure memory and retain pinned release evidence |
| Retry ambiguity, network partitions and command freshness | Distributed/runtime | B06/D01/D03/D04 fault tests |
| Package/asset licenses and redistribution constraints | Release owner | E01 artifact manifest; selected model/asset terms reviewed separately |
| Test staffing, external pilots and support interruption | Programme owner | Reforecast after A, B spikes and every gate using available capacity |
| Too many board/domain/enterprise promises | Product/platform | Gate F support pack and maintainer policy |

# 10. Documentation maintenance and handover

Functional Specification v0.6 owns normative behaviour; this plan owns sequencing, dependencies and estimates; the capability register owns current evidence. Embedded, Studio and CLI plans refine their work packages without defining independent release dates. The RFC backlog reserves decision IDs and records what remains proposed.

Every implementation PR should state WP/requirement IDs, resulting behaviour, focused verification, remaining limits and documentation changes. Update the capability register at the integrated commit, never pre-emptively. Keep historical document versions labelled as superseded and prevent old generators from replacing current entry points.

The original 8 September 2026 review behind this plan was static: no Rust/AVR build, board trial or cluster benchmark was performed while preparing it. Later work-package entries cite PR and CI build evidence; no board trial or cluster benchmark has been recorded. All new timing, footprint, availability and performance claims need the evidence described above.


## Pending integration: Neuradix Manufacturing

The [Manufacturing integration note](integrations/Neuradix-Manufacturing.md) records a new
consumer requiring one selected machine and robot/cell workflow through this platform. Begin
hardware/contract discovery alongside Manufacturing development; completion of the entire platform
roadmap is not a prerequisite for that application to start. Physical pilot release still requires
the selected identity, authority, Edge supervision, transport and adapter profile to be qualified.

Map RI-01 to RI-05 to existing A04/A08, B07, applicable D03 prerequisites and selected F03 work;
E02 is conditional on ROS use. These are coordination items, not additional claims that the 38
work packages or A–F gates are complete. Record shared capacity once and explicitly approve any
F03 pull-forward before displacing current gate work. The note does not revise existing estimates
or automatically close/reorder gates.
