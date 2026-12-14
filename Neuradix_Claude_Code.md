# Neuradix Robotics Platform
## Claude Code prompts from first offer to supported release

Prepared for Busuttil Technologies Limited • 14 December 2026 • [Repository at the reviewed revision](https://github.com/KevinBusuttil/neuradix-robotics-platform/tree/af4e59f4027bdc11377be18265046ff1946a86f8)

**12 milestones · 70 core steps · one reviewable change per session**

This file is self-contained. Open Claude Code in the repository root and use the tracked `Neuradix_Claude_Code.md` file. No earlier chat, PDF or spreadsheet is required.

## Paste this to begin or resume

Use the [operator instructions](#set-a-spending-limit-before-the-session) to choose the right billing controls. Each prompt uses the [working rules](#working-rules-for-claude-code) and keeps the original acceptance criteria.

```text
Find the heading “Working rules for Claude Code” in Neuradix_Claude_Code.md. Read that section first, including its budget policy. Check delivery status against the repository. Resume unfinished work first. Otherwise take the earliest eligible M01–M12 step. Start at M01.01 if there is no prior milestone work. Read the selected milestone brief, step, checks and decision by heading. Complete one reviewable increment. Protect verification time, record missing evidence and give the next exact ID. Stop there. Defer external sign-off where evidence is missing. Keep Gate F separate.
```

To choose a specific task, paste the following example and replace the step ID when needed.

```text
In Neuradix_Claude_Code.md locate the working rules and budget policy by heading. Read those, the matching milestone brief and decision, and M01.01 including its checks. Execute only M01.01. Verify, record the handover and stop.
```

## Set a spending limit before the session

These prompts limit the work Claude attempts. Billing controls remain with the operator. Confirm which account will be billed and keep raw usage reports, payment details and credentials out of Git.

### Interactive subscription

- Check `/status` for the active account and `/usage` for the available plan windows before a long change and again at handover. Use `/context` to inspect the conversation size separately.
- Use `/effort` where supported to match reasoning to the task. Keep a capable model and sufficient reasoning for critical engineering work. Save usage first by narrowing the change and filtering logs.
- Decide how much of each relevant window this step can use. For example, starting at 60% used with a ten percentage-point allowance, start verification at 67% and stop by 70%. For critical work start verification at 66%. Honour whichever applicable window reaches its boundary first. These numbers are examples for one uninterrupted usage window. Recheck after a reset or concurrent use.
- Leave paid usage credits off unless approved, or set a separate spending limit in account settings. Keep the same billing source when a subscription reaches its limit. These are manual checkpoints. If Claude cannot see the meter, tell it when to wrap up.

### API and automated runs

- Confirm the intended credentials privately. In print mode a configured `ANTHROPIC_API_KEY` can cause API charges even when a subscription is available. Use a workspace spending limit in the Claude Console for direct API billing, or the corresponding provider control. Keep the overall limit separate from any single invocation.
- Set one USD allowance for the task across attempts. Before each run subtract spend so far and a safety margin. Stop if the remainder is unknown or exhausted. A USD 10 task with USD 3 already spent and USD 2 held back leaves at most USD 5 for the next run. Choose your actual amounts before running the example.
- For an authorised run, replace the example amount and step. Check support with `claude --help` and preserve normal tool permissions.

```bash
claude -p --max-budget-usd 5.00 --output-format json "In Neuradix_Claude_Code.md read the working rules and the milestone brief, decision and M01.01 by heading. Apply the usage policy. Complete only that step, verify it and leave a handover."
```

`--max-budget-usd` applies only to print mode. It uses a client estimate, can overshoot and can interrupt work before a final reply. A resume starts a fresh cap. The JSON `total_cost_usd` can include earlier runs of the conversation. For the same resumed conversation count the increase since its last reported total. For a fresh conversation count its full estimate. Reconcile with provider billing. If a run is interrupted, inspect the diff, progress record and actual spend before resuming. Never automatically restart a capped run.

Use the first three to five comparable tasks to calibrate allowances against **verified changes**. Include failed attempts, review fixes and repeated checks. Keep separate figures for subscription usage, API dollars and GitHub Actions minutes.

[Claude Code costs and limits](https://code.claude.com/docs/en/costs) · [Authentication](https://code.claude.com/docs/en/authentication) · [CLI reference](https://code.claude.com/docs/en/cli-reference) · [Automated runs](https://code.claude.com/docs/en/headless)

## How the sequence works

- Start at M01.01. The first output is an offer and a baseline measurement sheet. If customer confirmation is pending, continue with M02.01 while keeping M01 open.
- Use one step per session. A large step may require more than one patch. Repeat its ID to finish it. If a PR is in review, reconcile its findings and CI before doing work that depends on it.
- Track implementation, integration and independent acceptance separately. A pending board, operator, pilot or reviewer blocks the corresponding claim. Work on unrelated prerequisites can continue. If all useful work is blocked, report the smallest missing input and the command or procedure to resume.
- Use the guarded conveyor only as a proposed reference. A late part may indicate a delayed sensor report or a physical change in motion. Keep the two cases distinct from the first measurement plan through the external pilot.
- M05, M06 and M07 follow the approved independent simulator decision. The other milestones organise delivery around the repository’s technical gates. A step count measures work organisation, never percentage complete.
- The core path ends at M12.04. The optional F packs are separate products or studies. F08 is limited to feasibility.

<a id="index"></a>

## Core index

| ID | Outcome | Steps | Scope |
|---|---|---:|---|
| [M01](#m01) | Define the first offer and reference system | 3 | Product discovery and RI-01 scoping |
| [M02](#m02) | Complete the foundation software review | 11 | WP-A01 WP-A02 WP-A03 WP-A04 WP-A05 WP-A06 WP-A07 WP-A08 |
| [M03](#m03) | Compile and execute one project | 6 | WP-B01 WP-B02 WP-B03 WP-B07 |
| [M04](#m04) | Operate two physical boards with Linux Edge | 8 | WP-B04 WP-B05 WP-B06 plus outstanding WP-A03 WP-A04 WP-A08 evidence |
| [M05](#m05) | Deliver independent reference simulation | 6 | WP-C01 WP-C02 |
| [M06](#m06) | Integrate graphical Studio with the CLI | 5 | WP-C03 WP-C04 |
| [M07](#m07) | Qualify the integrated alpha | 5 | WP-C05 WP-C06 plus linked A and B evidence |
| [M08](#m08) | Run scenarios locally and on two servers | 7 | WP-D01 WP-D02 WP-D03 WP-D04 |
| [M09](#m09) | Package a release candidate | 6 | WP-E01 WP-E02 WP-E03 |
| [M10](#m10) | Run paid pilots and measure adoption | 4 | WP-E05 and two independent evaluations |
| [M11](#m11) | Qualify version 1.0 against all sixteen checks | 5 | WP-E04 with WP-E05 evidence |
| [M12](#m12) | Launch and hand over the supported product | 4 | Launch after Gate E |

### Engineering checkpoints

| Review | Decision to preserve |
|---|---|
| M02 · Gate A software | Review A01 through A08. Retain the unresolved device, runtime and closed-loop tests. |
| M04 · Gate B | Require the actual Uno, selected MCU and Edge with applicable ACC-01 to ACC-05, ACC-09 and ACC-12. |
| M05 to M07 · Gate C | Establish simulator independence, graphical workflow and measured hardware agreement in that order. Cover ACC-06 to ACC-10. |
| M08 · Gate D | Verify local and two-server operation, site isolation and recovery through ACC-11 to ACC-14. |
| M09 to M11 · Gate E | Test the candidate, repeat the pilot, resolve blockers and review every ACC-01 to ACC-16 decision. |
| M12 · Launch | Require actual publication authority, successful delivery and a support customer. |

### Optional index

| ID | Outcome | Steps | Scope |
|---|---|---:|---|
| [F01](#f01) | Enterprise availability and tenant isolation | 2 | WP-F01 |
| [F02](#f02) | Fleet deployment and operations | 2 | WP-F02 |
| [F03](#f03) | One industrial adapter or additional board | 2 | WP-F03 |
| [F04](#f04) | Qualify one domain model | 2 | WP-F04 |
| [F05](#f05) | Optional AI assistance | 2 | WP-F05 |
| [F06](#f06) | Multi-robot coordination for a civil test cell | 2 | WP-F06 |
| [F07](#f07) | One XR inspection profile | 2 | WP-F07 |
| [F08](#f08) | Flight assurance feasibility study | 2 | WP-F08 |

### Example handover

This example illustrates the reporting format only.

```text
Step  M04.07   |   Bring up each board without motion
Code  Collector verified on fixtures   |   Integration pending
Checks  Fixture tests PASS   |   Physical board checks NOT RUN
Evidence  Reference the real command log, tested revision and device record
Missing  Operator-approved access to both identified devices
Decision  Gate B stays open
Next  Resume M04.07 with the approved bench results. Do not count fixtures as hardware.
```

# Working rules for Claude Code

Work in https://github.com/KevinBusuttil/neuradix-robotics-platform.git as the engineer responsible for this change. Execute the chosen step now. For engineering work deliver working code and tests. For a decision, trial or business step deliver the named record, evidence, analysis or handover. A plan alone is insufficient. Apply the usage policy to every milestone, individual step and continuation.

## Budget each change and protect verification

1. **Set scope first.** State the step ID, risk, intended change and required checks in one short line. Use the operator’s allowance when supplied. Never guess a quota, infer dollars from context size, enable paid credits, switch billing or start another Claude run to get around a limit. If no meter is available to you, use one small change and the checkpoints below. Ask for a decision only when a real spending or scope decision is needed.
2. **Reserve capacity.** Reserve at least 30% of this step’s allowance for verification, review and handover. Raise that to 40% for high-risk changes. These are starting targets. If the required checks will need more, shrink the implementation earlier. Check the remaining allowance when visible before editing, before broadening scope and after a failed test. Once in the reserve, verify the existing change and prepare the handover. Start no new feature.
3. **Read selectively.** Locate headings first. Read these working rules through the next horizontal rule, the current status entry, the milestone brief and decision, and the active step including its checks. Follow referenced requirements, callers and failure paths as needed. Expand the search for shared interfaces or uncertainty. Avoid reloading the full guide, specifications, unrelated PRs and successful logs. Use a single session by default. Avoid parallel agents unless a specific benefit justifies the extra usage.
4. **Match effort to risk.** Use normal reasoning for well-scoped work. Treat changes to authority, timing, wire formats, concurrency, persistent state, physical devices, recovery or releases as high risk. Preserve deeper reasoning and independent review. Check relevant failure modes and interactions beyond the immediate edit. Never reduce reasoning solely to squeeze critical work into a shrinking allowance.
5. **Avoid repeated work.** Run focused regressions during edits. Preserve full logs privately, check exit codes and test counts, and inspect failure excerpts. After two attempts with the same failure and no new evidence, change the diagnostic approach or pause with the smallest reproducer. Preserve required repeat trials. Avoid speculative pushes and duplicate CI reruns. Rerun after relevant changes, stale results or suspected flakiness.
6. **Protect the result.** All checks under “Verify and hand over” and all gate criteria remain mandatory where applicable. Run the full required checks on the final revision before declaring readiness. Never weaken a test, increase a tolerance, remove a failure or substitute simulation for required hardware to fit a budget. If the budget runs out before verification is complete, mark the step **PARTIAL**. Mark unexecuted checks **NOT RUN**, preserve the diff and state the exact next check. No readiness, merge or release claim follows.

## Recover current state

- Verify repository, CLAUDE.md or AGENTS.md where present, contribution rules, branch and working tree. Refresh origin/main without overwriting local work. Check relevant commits, open PRs, reviews and CI if accessible. State any offline limits. The review baseline was af4e59f4027bdc11377be18265046ff1946a86f8 on 14 December 2026. Never reset to it.
- Read relevant sections of docs/Neuradix_Robotics_Platform_Functional_Specification_v0.6.md for behaviour, docs/Neuradix_Implementation_Plan_v0.4.md for dependencies and acceptance, docs/Neuradix_Capability_Status.md for evidence and docs/Neuradix_RFC_Backlog_v0.4.md for decisions. Follow adopted successors and reconcile claims with actual code and tests. M05–M07 must follow docs/implementation/Gazebo-Independent-Simulation-Acceptance.md.
- Use the existing progress record or maintain a compact docs/implementation/Delivery-Status.md as part of the change. Reconcile it with Git and tests. Track only touched work. Do not duplicate the capability register.

## Choose one change

Within the requested scope, resume an unfinished patch, failed check or review finding first. Otherwise take the earliest eligible step in scope. Verify and skip completed work. Deliver one reviewable increment per session. Split large steps into substeps such as M02.05a and keep the parent open. Propose the smallest sound design, then implement it. Avoid empty scaffolding and unrelated rewrites.

Use an isolated branch from verified main or a known continuation branch. Preserve user changes. No destructive resets or force-pushes. Do not stage prompt files. Commit the focused patch locally when permitted. Open or update a PR only when authorised, otherwise supply its title and body with the relevant IDs. This prompt gives no authority to merge, push to main, tag, publish, spend, contact customers or deploy to a live site. Follow any separately granted, specific authorisation.

## Preserve boundaries

Keep conventional operation offline without mandatory AI, ROS, Gazebo or cloud services. Preserve no_std, resource limits, CLI compatibility, stored data and user-written code. Document necessary migrations. Follow the design review process. Never self-approve an RFC. Graph roles, simulation, replay, UI and ERP requests cannot bypass local physical authority.

Use isolated fixtures by default. Flashing, physical trials and fault injection on real equipment require a specifically authorised target, the responsible operator and an approved procedure. Before motion require agreed limits, protections, independent observation and stop criteria. Stop the affected trial for unexplained motion, missed limits or loss of observation. Keep secrets, customer information and private commercial records out of Git.

## Verify and hand over

1. Reproduce the gap. Test success, refusal, boundaries and recovery. Inspect the final diff and run git diff --check. Validate links and examples for documentation. For Rust run focused tests, cargo fmt --all --check, cargo clippy --locked --workspace --all-targets -- -D warnings, cargo test --locked --workspace and cargo doc --locked --workspace --no-deps where available. Check that filtered tests actually ran. Use the current .github/workflows/rust.yml for required flags, timeouts, no_std, AVR, MCU, Python, memory, interoperability and release sweeps as applicable.
2. Record PASS, FAIL or NOT RUN per check with command, tested source or tree, environment, tool/firmware and deployment identities, workload, expected and actual results, log or artefact reference and reviewer where applicable. A mock, cross-build or unavailable test cannot establish physical readiness. Never invent results, clients, signatures, reviews or approvals.
3. For missing inputs, complete the independent work within this change. Identify the exact missing evidence, who must supply it and the rerun procedure. Keep affected acceptance open. Avoid repeating a completed dry run. Other independent work may proceed only if its prerequisites hold.
4. Update tests, relevant docs, capability claims and the progress record. Record ID, implementation and integration state, evidence, owner and next ID. No self-referential commit hashes or status-only commits to record a hash. Recheck actual merged code and CI next session. Save a short checkpoint before a costly run when time or usage is tight. Keep private usage figures outside the repository.
5. Report files changed, branch, commit or PR, test results, open risks, milestone outcome and one copy-ready continuation using the exact next ID. Include the remaining verification work and reason for any budget stop. Distinguish built, in review, integrated, evidence pending and independently accepted. If already verified, report that without an empty change. Stop after one increment.

---

<a id="m01"></a>

# M01 • Define the first offer and reference system

**Prompt for M01**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M01 brief, decision and current status to select one unfinished, eligible step within M01. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Define a customer problem for Busuttil Technologies, propose one physical reference system and specify how to decide whether a pilot is worthwhile. This is a product and evidence assignment. Leave runtime behaviour unchanged.

**Review lead**  Product lead

**Scope**  Product discovery and RI-01 scoping

**Checks to trace**  ACC-01, ACC-02, ACC-05, ACC-06, ACC-10, ACC-16

**Entry conditions**

Start immediately. Search existing project decisions and user-supplied evidence. The guarded benchtop conveyor is a proposal. If the owner has selected a different application, adopt it and explain any impact on the simulator and instrument requirements.

**Start with these sources**

- docs/integrations/Neuradix-Manufacturing.md
- docs/implementation/Gazebo-Independent-Simulation-Acceptance.md
- docs/Neuradix_Embedded_Profile_Implementation_Plan_v0.2.md

## M01.01 • Draft an offer someone can evaluate

Write a one-page design-partner brief and an interview guide. Propose a fixed-scope review of existing evidence from a machine builder or automation integrator. Work through a late part at a second sensor and distinguish a delayed report from belt slip. State scope, exclusions, evidence requested, buyer, operator, deliverable and purchase decision. Start the minimal progress record.

**How to verify**

Supply a blank baseline for incident frequency, diagnosis time, repeat visits, labour and production loss. Work a clearly hypothetical example with units, avoiding double counting. Explain what finding would make the work uneconomic for the buyer. Keep real names, prices and evidence out of public Git.

## M01.02 • Specify one measurable reference system

Draft the project and trial specification. Propose an Uno R3 observing passage times, one named RP2040-class board for local control, Linux Edge for coordination and an independent motion reference. Distinguish event time, receipt time, command decision, driver response and actual motion. Record board revisions, geometry, sensors, permitted outputs, ownership, access and unresolved decisions. For RI-01, list the separate machine and robot or cell selections, owner and adapter cost questions.

**How to verify**

Trace normal transit, a delayed report and real slip through the proposed measurements. If the observations cannot distinguish the faults, identify the missing measurement. Leave response limits, repeats, calibration and operating envelope unapproved until the responsible owner supplies them. Do not start a Manufacturing driver.

## M01.03 • Review the opportunity and start the evidence register

Reconcile the brief with any actual discovery notes, scope and equipment available. Produce a short decision record with evidence references, open decisions and the next experiment. Track actual capacity and external dependencies separately. Propose owners for the eight A packages and their independent reviews.

**How to verify**

Require attributable evidence for customer interest, baseline and equipment access. If absent, issue a precise list of missing inputs, keep the offer provisional and name M02.01 as independently actionable. Do not keep rewriting a pending decision on later runs.

## M01 decision

An accountable product owner has confirmed a buyer role, recurring fault, current cost or time baseline, access to the named rig and boards, an operator and a budget holder. A written proposal can be complete while these facts are pending. Keep M01 open and allow independent M02 work.

After the milestone review, the next milestone is M02 • Complete the foundation software review. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m02"></a>

# M02 • Complete the foundation software review

**Prompt for M02**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M02 brief, decision and current status to select one unfinished, eligible step within M02. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Resolve the remaining software risks behind Gate A, one verified change at a time. Preserve integrated code. Separate the software review from physical and cross-package evidence still owed.

**Review lead**  Platform lead

**Scope**  WP-A01 WP-A02 WP-A03 WP-A04 WP-A05 WP-A06 WP-A07 WP-A08

**Checks to trace**  ACC-02, ACC-03, ACC-04, ACC-05, ACC-07, ACC-08, ACC-09, ACC-12, ACC-16

**Entry conditions**

M01 customer confirmation is not needed to reproduce repository defects. Follow package dependencies in the plan. As of the review, PR 34 had merged the telemetry gateway and PR 35 had changed simulation requirements. Recheck both before acting.

**Start with these sources**

- docs/implementation/
- docs/Neuradix_RFC_Backlog_v0.4.md
- rust-toolchain.toml
- .github/workflows/rust.yml
- Cargo.toml

## M02.01 • WP-A01 · Reconcile what actually merged

Check the current default branch, first six development increments, PRs 7 and 34–35, workspace manifest, examples and CI history. Reconcile stale current claims in README, capability status, the plan, embedded and CLI guidance and the gateway note. Preserve dated history. Inventory paths, example, test, exact revision and evidence class for each active claim.

**How to verify**

At af4e59f the expected count was 17 library or tooling crates, four runnable example packages and a cross-build harness. Verify the gateway is telemetry-only with a simulated producer. Check links and distinguish pending wire sessions, hardware and graphical Studio.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo metadata --locked --no-deps --format-version 1
cargo run --locked -p neuradix-gateway --example reference_gateway
```

## M02.02 • WP-A01 · Make unavailable checks visible

Audit the actual test helpers and workflow for silently successful missing-tool paths. Define development and required-release behaviour for Rust, Python, C++, AVR, selected MCU cross-builds and independent recording tools. Fix a reproduced gap in the appropriate helper or CI check and cover the remaining gaps in focused follow-ups under this ID.

**How to verify**

Show a working prerequisite and an isolated missing-tool case without uninstalling anything. A required unavailable check cannot pass. Verify the dedicated ignored AVR and release reservation sweeps are accounted for once. Retain the expected Linux launcher privilege rejection test in its controlled environment.

## M02.03 • WP-A02 · Finish the wire decision

Draft or reconcile RFC-0024 using contracts, embedded-codegen, embedded-transport, gateway and legacy migration. Define semantic versus ordered wire identity, scalar v2 precision, target ABI, compact table digest and collisions, compatibility, migration provenance and error behaviour. Specify the boundary between configured claims and a board-reported B06 session. Add missing conformance fixtures.

**How to verify**

Exercise equal-width reordering, a forged digest and table pair, wrong codec, compact-ID collision, foreign route and a real legacy fixture. Check generated Rust and C++ agree or reject. Verify the reference gateway rejects the foreign manifest under its existing CLI contract. Record who can adopt the RFC.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-contracts --test channel_manifest
cargo test --locked -p neuradix-embedded-codegen --test channel_binding --test wire_compatibility
cargo test --locked -p neuradix-record --test legacy_migration
```

## M02.04 • WP-A03 · Build independent device conformance vectors

Extend the relevant independent fixtures for supported integer, bool and binary32 boundaries, byte order, malformed values and binary64 refusal on AVR. Use crates/embedded-codegen/tests and generated projections. Prepare a small board result format consumable by M04. Do not generate both expected values and actual output through the same codec.

**How to verify**

Run the real AVR compiler checks and applicable no_std builds where available. Confirm binary64 rejection has the intended cause. Retain compiler, target, tool versions and independent vector hashes. Distinguish static image size, measured stack and physical vector results.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-embedded-codegen --test avr -- --ignored --nocapture
cargo test --locked -p neuradix-embedded-codegen --test golden --test conformance
```

## M02.05 • WP-A04 · Require reserved permissions at live startup

Trace every public path through crates/safety/src/actuator.rs, crates/embedded-core/src/actuator.rs and crates/command-core/src/reservation. Reproduce the legacy grant before the first reserved grant. Require durable generation reservation from the very first live grant on both adapters. Preserve viable offline callers with an explicit compatibility path and document migration.

**How to verify**

Test ordinary first grant, valid reserved grant, later downgrade, reused or stale generation, failed persistence, restart, clock rollover and non-finite commands. Reject invalid authority before any unauthorised driver call. Preserve required local fallback, allocation guarantees and freshness, watchdog and slew regressions.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-safety --test actuator --test reservation --test freshness
cargo test --locked -p neuradix-embedded-core --test actuator --test actuator_alloc --test reservation
cargo run --locked -p neuradix-safety --example reserved_startup
```

## M02.06 • WP-A08 · Bind a validated graph to runtime authority

Use graph resolution and configuration identities to construct a narrow trusted binding path. Bind target, port, direction, mode, hardware identity and permitted driver to the reviewed deployment. Reuse A04 grants. A graph role or a component called Safety must confer no access by itself. Keep physical dispatch unreachable from simulated or replayed inputs.

**How to verify**

Test a valid instrumented driver and refusals for a changed configuration, substituted destination, wrong mode, revoked grant and label-only claim. Preserve delayed-edge validation and reject instantaneous cycles. Reserve actual scheduler enforcement for B07 and physical confirmation for B04/B05.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-graph --test resolved_identity --test delayed_feedback
cargo test --locked -p neuradix-cli --test graph
```

## M02.07 • WP-A05 · Bound extension resource use as a group

Inspect crates/python and python/neuradix_worker.py. Retain existing launch, heartbeat, timeout, process cleanup and restart accounting. Choose a measurable Linux process-tree budget for a worker and its children, with a clear unavailable mode. Document aggregated CPU and memory measurements and supported host assumptions. Keep supervision off the local control path.

**How to verify**

Exercise blocked input, flooded or closed output, hang, descendant load, termination and failed restart. Measure total wait including cleanup under an external timeout. A failed launch consumes its budget even if Python never executed. Check control continuity, platform limits, no leftover test processes and the Python SDK suite.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
timeout --signal=TERM --kill-after=5s 120s cargo test --locked -p neuradix-python
timeout --signal=TERM --kill-after=5s 30s python3 -B -m unittest discover -s python/tests -v
```

## M02.08 • WP-A06 · Bound all native recording entry points

Inspect crates/cli/src/app/record.rs and the bounded current-format loader in crates/cli/src/app/migrate.rs. Replace the unbounded native read in the shared path. Trace record inspect, replay run, record export, explain command, studio timeline and studio series plus any new callers. Preserve legacy migration, MCAP behaviour, output atomicity and diagnostics.

**How to verify**

Run exact-limit and one-over cases, malformed length, truncation, short reads and valid files in all six operations. Test bounded rejection before a large allocation, unchanged digests and intact existing output on failure. Add regressions under crates/cli/tests and crates/record/tests.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-record --test bounded_native
cargo test --locked -p neuradix-cli --test record --test explain --test studio --test migrate
```

## M02.09 • WP-A06 · Qualify independent MCAP exchange

Extend the existing independent fixture and memory checks for representative raw and compressed chunks, multiple channels, encodings, schema and source/log times. Round-trip a supported export through a genuinely independent reader. Preserve unsupported data opaquely where promised or reject explicitly. Document limits separately for streaming, archive and UI queries.

**How to verify**

Include malformed lengths, corruption, unsupported encoding, constrained memory and failed finalisation. Record workload, peak resident memory and budget for both success and refusal. Verify no silent message loss. Leave actual customer scale pending until observed.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-record --test import --test mcap --test writer
cargo build --locked -p neuradix-record --example mcap_import_memory --example mcap_export
```

## M02.10 • WP-A07 · Distinguish verification and execution

Inspect crates/runtime/src/replay.rs and crates/cli/src/app/record.rs. Preserve replay run digest semantics. Document the three operations clearly. Expose one pinned program regression through shared services with a reviewed CLI migration if the contract permits. Capture program, configuration, input, seed, clock and tolerance identity.

**How to verify**

Show an unchanged case matches, a modified implementation actually executes and changes output, a corrupted recording fails verification and a missing executable never passes as replay. Count executions and show the first difference. Full feedback and incident comparison remain C06.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-runtime --test program_replay
cargo run --locked -p neuradix-runtime --example program_replay
cargo test --locked -p neuradix-cli --test record
```

## M02.11 • Review Gate A software and update remaining work

Reproduce the combined examples and independent tests on the integrated revision. Reconcile all A findings, outstanding reviewer decisions and tool requirements. Create a short matrix of each package, reviewed result, missing test, owner and dependent B or C work. Re-estimate remaining effort from actual changes.

**How to verify**

Specifically trace A03 to B04/B05, A04 to B03–B06 and C05, A08 to B02/B07 and boards, A07 to C06, A05 to B07 and A06 to independent exchange. Keep each missing item open. Name the first dependency-ready project or bench task and any issue that must be repaired first.

## M02 decision

Record an independent software review of A01–A08, the decision status of RFC-0024 and every unresolved requirement. A03 vectors, A04 physical response, A08 trusted runtime and driver tests and A07 closed-loop work retain explicit owners through B and C. Never use this review to waive those tests.

After the milestone review, the next milestone is M03 • Compile and execute one project. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m03"></a>

# M03 • Compile and execute one project

**Prompt for M03**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M03 brief, decision and current status to select one unfinished, eligible step within M03. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Make one versioned project the source for Edge execution, generated board inputs and simulated devices. Deliver an executable demonstration using instrumented adapters and a genuine delayed feedback path.

**Review lead**  Runtime lead

**Scope**  WP-B01 WP-B02 WP-B03 WP-B07

**Checks to trace**  ACC-01, ACC-03, ACC-04, ACC-05, ACC-09, ACC-12

**Entry conditions**

Use the reviewed A02/A08 software contracts and A04/A05 for runtime work. Check B01, B02 and B03 prerequisites in the plan. Develop only unblocked work while related board checks remain open. Preserve the reference vocabulary agreed in M01.

**Start with these sources**

- crates/graph/
- crates/runtime/
- crates/time/
- crates/contracts/
- crates/cli/
- docs/Neuradix_CLI_Command_Specification_v0.2.md
- docs/integrations/Neuradix-Manufacturing.md

## M03.01 • WP-B01 · Decide the project language

Write or reconcile RFC-0023, including a minimal versioned system model, target-specific versus portable properties, calibration and asset identity, device bindings, placement, migration and compatibility. Use the existing contract and graph semantics. Add a concrete example for one rig across Tiny, MCU, Linux Edge and a virtual equivalent.

**How to verify**

Walk a valid project, an unsupported property, an older version and an incompatible target through the proposed design. Make migration losses explicit. Record alternatives and reviewers before freezing a public format.

## M03.02 • WP-B01 · Load and validate a real project

Implement a bounded project loader and typed validation for the approved subset. Resolve components, capabilities, device bindings, geometry, units, frames and calibration. Share the same contract definitions across physical and virtual bindings. Return structured diagnostics usable by Studio and the CLI.

**How to verify**

Read, validate, save and reload the example. Test unknown versions, duplicate IDs, missing assets and unsupported fields. Preserve permitted imported information. Demonstrate a parameter change with an explainable identity change and no overwritten handwritten code.

## M03.03 • WP-B02 · Compile a reproducible lock and placement

Produce an immutable lock and derived firmware inputs and Edge launch plan. Pin target profile, ABI, wire layout, dependencies, assets, configuration, calibration and binding identities. Enforce language, device, memory, queue, bandwidth, trust and timing constraints, distinguishing measured, analysed and unknown values. Update RFC-0013 before stabilising new commands.

**How to verify**

Repeat resolution on clean hosts or record the pending second-host check. Reorder equivalent input, move compatible logic and change a calibration. Verify intended identities. Reject impossible memory, unsupported numeric types and deadlines over unqualified links with actionable source paths.

## M03.04 • WP-B03 · Make time, frames and units explicit

Implement transformations with source, target, version and provenance. Map board ticks to a host timeline with boot epoch, counter width and uncertainty. Separate local monotonic, simulated and wall-clock time. Feed accepted time relations to the existing validity logic.

**How to verify**

Test a bad axis, wrong unit, calibration change, wrap, reboot, clock jumps, high uncertainty and pause. An expired request stays invalid and a paused simulation cannot suspend a physical watchdog. Show the difference between arrival delay and event delay.

## M03.05 • WP-B07 · Run the graph with real delay semantics

Instantiate the compiled graph through existing lifecycle and runtime interfaces. Apply trusted permissions and bounded ports. Execute delayed histories, initial seeds, tick boundaries, cancellation and reset. Keep the example offline with instrumented drivers. Share application services across the CLI and future Studio.

**How to verify**

Use a hand-computed multi-tick oracle including a delayed self-loop. Exercise minimum and maximum supported delay, seed errors, aggregate limits, instantaneous cycles, invalid bindings and reset. Verify deterministic ordering and no stale value survives restart.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo run --locked -p neuradix-graph --example delayed_feedback
cargo test --locked -p neuradix-runtime --test lockstep_replay
```

## M03.06 • WP-B07 · Supervise one complete Edge run

Add lifecycle supervision, health, bounded recovery and the smallest useful operator workflow. Run the same locked configuration from a documented command, capture a fault and shut down. Map an optional Manufacturing task to an illustrative identity and recovery record only. Do not add a live Manufacturing adapter.

**How to verify**

Interrupt an extension and a viewer, exhaust a restart budget, cancel an operation and attempt an old grant. Check the declared local response, absence of orphan workers and clean restart. Retain traces from a fresh build and compare the second host. Keep integration status separate from physical evidence.

## M03 decision

A second clean host reproduces the project lock. The supervised graph starts, runs delayed feedback, rejects unsuitable placement and stops cleanly. Show local continuity under extension and UI failure. A real device trial remains M04.

After the milestone review, the next milestone is M04 • Operate two physical boards with Linux Edge. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m04"></a>

# M04 • Operate two physical boards with Linux Edge

**Prompt for M04**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M04 brief, decision and current status to select one unfinished, eligible step within M04. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Run the same project on an actual Arduino Uno R3 and the chosen 32-bit board with Edge. Demonstrate what the devices do when the link, clock or gateway fails. Build the test path before any live trial.

**Review lead**  Embedded and controls leads

**Scope**  WP-B04 WP-B05 WP-B06 plus outstanding WP-A03 WP-A04 WP-A08 evidence

**Checks to trace**  ACC-01, ACC-02, ACC-03, ACC-04, ACC-05, ACC-09, ACC-12

**Entry conditions**

Check the B02 lock, B03 clock contract, A03 vectors, A04 strict grants and relevant B07 interfaces. Host-only session and board feasibility experiments can start early. Resolve the real hardware profile, storage and timing feasibility before live use.

**Start with these sources**

- docs/Neuradix_Embedded_Profile_Implementation_Plan_v0.2.md
- docs/implementation/WP-A04.4-Generation-Reservation.md
- crates/embedded-core/
- crates/embedded-transport/
- crates/gateway/
- crates/embedded-codegen/

## M04.01 • WP-B04/B05 · Establish the hardware contract

Record exact targets, peripherals, host distribution, toolchains, ABI, clocks, firmware and boot identity. Produce target manifests, initial footprint estimates, instrument points and an owner-reviewed bench protocol. Check storage geometry, available memory, timing and update constraints against A04.4 before committing to a design.

**How to verify**

Validate each manifest and a deliberately incompatible one. Identify where storage or memory budgets cannot be met. Record alternatives and trade-offs, including an observation-only prototype if required. Such a prototype does not satisfy the physical control requirement.

## M04.02 • WP-B06 · Establish a verified device session

Build a bounded serial session over the existing framing, compact binding and reference routing. Define attach, negotiation, active, disconnect, reboot and recovery with a full manifest or reviewed identity proof. Attribute device-reported and configured values separately. Preserve the existing telemetry example. Begin with deterministic host loopback.

**How to verify**

Test partial reads, malformed lengths, CRC errors, wrong firmware, unknown channel, mixed digest, incompatible version, silent peer and bounded retries. A compact tag and CRC cannot authenticate the device. Document physical-link trust and required authentication on capable network endpoints.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-gateway --test init --test bounded --test routing
cargo test --locked -p neuradix-embedded-transport --test framing --test channel
```

## M04.03 • WP-B06 · Preserve freshness through reconnect

Use the current command metadata and independent command validity checks. Define how duplicate, gap and reordered telemetry affect diagnostics versus state consumers. Inspect the R11 test in crates/gateway/tests/routing.rs. Keep the existing observation contract at the lower layer. Preserve original source time, sequence, generation and deadline.

**How to verify**

Exercise transport sequence wrap, a peer reboot, reconnect with buffered traffic, old and duplicated commands, expired authority and saturated telemetry. Ensure earlier state cannot overwrite fresh state or renew authority. Bound queues and show control jobs remain responsive.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-embedded-transport --test link
cargo test --locked -p neuradix-gateway --test routing r11_sequence_numbers_are_observed_but_not_enforced
```

## M04.04 • WP-B04 · Build the first native MCU package

Implement the selected 32-bit board package with one static executor, HAL, startup, bounded ports, local trusted evaluation, watchdog, health, reset reason, firmware identity and instrumented driver ownership. Keep portable interfaces independent of the HAL. Add host-driven build, size and monitor services with explicit target selection.

**How to verify**

Cross-build the full image and retain the map. Run the existing allocation and actuator suites, a host comparison and instrumented loss cases. Check that the only physical driver handle belongs to the trusted boundary. With no board, report the cross-build and the missing measurements separately.

## M04.05 • WP-B05 · Generate actual Uno firmware

Generate bounded C++ topology for the Uno R3 using the reviewed project and ABI. Include the instrumented passage sensor, monitored test output, timing, health, compact identities, serial handling and local expiry response. Wire in the pinned Arduino build and size workflow. Account for drivers, interrupts, stack reserve and transport.

**How to verify**

Build the complete sketch. Measure image and static data and compare with configured reserves. Test generated byte vectors on an independent host and preserve binary64 refusal. Do not equate the old scalar compiler harness with the full application or measured board stack.

## M04.06 • WP-B04/B05 · Qualify persistent authority on each target

Apply the current A04.4 storage contract C1–C8 and its scheduling rules. Address one board per patch as necessary. Provide genuinely independent persistence units, exclude reserved regions from normal image and update erasure, separate provisioning and operational firmware, and handle latency, exhaustion and failed recovery. Stop live grants when a guarantee is missing.

**How to verify**

Use an isolated storage model first. Verify interrupted commits, corrupt or missing media, exhausted capacity and repeated boot refuse unsafe reuse. Check linker and update assumptions separately for each board. Retain the real interruption and latency tests as pending until an approved supervised trial.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo check --locked -p neuradix-embedded-core --no-default-features
timeout --signal=TERM --kill-after=5s 420s cargo test --locked --release -p neuradix-command-core --test reservation_faults -- --ignored --nocapture
```

## M04.07 • WP-B04/B05 · Bring up each board without motion

Provide a target-specific preflight and reproducible non-actuating build, flash, monitor and evidence-capture procedure. For an explicitly authorised identified device, have the operator use the reviewed procedure. Capture device-reported identity and independent wire vectors, boot reason, timestamps, stack headroom, queue usage and reset behaviour. Repeat for the other board.

**How to verify**

Compare against A03 vectors and accepted host arithmetic. Include boundaries, rollover, interrupted communications, restart and malformed traffic. A mismatched device must stop target mutation. Record each device separately. If hardware is absent, deliver the working collector and validate it with clearly labelled fixtures.

## M04.08 • Run the supervised Gate B comparison

Integrate both boards and Edge under one lock. Bring forward the C05 instrument and test-procedure requirements for this bench trial without declaring C05 complete. Require the controls owner’s approved rig, independent measurements, protective measures, stop criteria, response limits and authorised operator before any physical trial. Collect normal, sensor-loss, link-loss, gateway-loss, overloaded logging, power interruption and restart cases using the agreed procedure.

**How to verify**

Compare intended command, actual driver response and independently observed physical behaviour on a common timeline. Report jitter, deadlines, resources and recovery for each board. Reconcile linked A evidence and all applicable B checks. Keep unresolved timing, unexplained motion or missing trace evidence blocking. Reforecast M05–M12.

## M04 decision

Keep Gate B open until both physical boards and Edge meet applicable ACC-01 through ACC-05, ACC-09 and ACC-12. Revisit outstanding A items. Require attributable physical observations, including fallback and restart, with approved criteria and independent review.

After the milestone review, the next milestone is M05 • Deliver independent reference simulation. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m05"></a>

# M05 • Deliver independent reference simulation

**Prompt for M05**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M05 brief, decision and current status to select one unfinished, eligible step within M05. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Implement the approved November simulation decision. Run the actual reference project without Gazebo libraries, services, processes or an installed distribution. Neuradix owns the project, clock, device bindings, scenario control and evidence.

**Review lead**  Simulation lead

**Scope**  WP-C01 WP-C02

**Checks to trace**  ACC-01, ACC-03, ACC-06, ACC-07

**Entry conditions**

Check B01, B03 and B07 and the chosen physical interface. An engine comparison can begin early. Before C02 implementation, obtain the reviewed reference scope, host and engine matrix, measurement plan, workloads, repeats and tolerances. An unresolved input can support an experiment only.

**Start with these sources**

- docs/implementation/Gazebo-Independent-Simulation-Acceptance.md
- docs/Neuradix_RFC_Backlog_v0.4.md
- crates/sim/
- crates/time/
- crates/runtime/
- examples/auv-depth-sim/

## M05.01 • WP-C01 · Compare engines and draft RFC-0025

Build a small reproducible feasibility experiment with credible reusable physics backends. Compare licensing and redistribution, CPU headless operation, available sensors and contact behaviour, imports, deterministic stepping, reset, packaging and actual dependency trees. Specify what Neuradix owns and how Studio and CLI share the services.

**How to verify**

Use the same small scene, target hardware, step size and recorded workload. Separate measured results and desk review. Document rejected alternatives, gaps and timing uncertainty. Record the chosen scope and owners for thresholds before C02. Replace the old simulation estimate using observed work.

## M05.02 • WP-C01 · Define a versioned simulator service

Implement backend capabilities and lifecycle for loading, binding, running, pausing, stepping, resetting and closing a scenario. Pin engine, solver, time source, assets, calibration, seeds and interface hashes. Keep the one-axis AUV as a rapid regression case alongside an actual reference backend.

**How to verify**

Use the same component contracts for virtual and physical bindings with distinct authority. Test illegal transitions, step boundaries, deterministic resets, explicit unsupported fidelity and closed physical ports. A simulated pause cannot affect a real local watchdog.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-sim --test simulation
cargo run --locked -p neuradix-example-auv-depth-sim
```

## M05.03 • WP-C02 · Load the reference world and device model

Implement the agreed world, robot, joint, geometry, material, sensor, actuator and frame subset. Provide independent parsing for the selected URDF/SDF subset where required. Resolve assets from pinned local inputs. Surface unsupported properties and their effect instead of silently substituting defaults.

**How to verify**

Check a real reference scene, a missing or changed mesh, incorrect unit or axis, malformed model and an unsupported feature affecting behaviour. Show the model, configuration and limitations in machine-readable output. Verify the supported asset set resolves offline.

## M05.04 • WP-C02 · Simulate the real fault mechanism

Use the chosen engine to model the reference system, including drive response, contacts or coupling, part travel, sensing, encoder feedback and timing effects as applicable. Run the same portable controller and virtual device interfaces. Keep sensor reporting delay separate from physical motion and slip.

**How to verify**

Create baseline, delayed report and genuine motion error scenarios. Verify expected event order, units and direction, independent motion reference, numerical stability, actuator bounds and sensor timing. Avoid implementing test outcomes as a hard-coded trajectory. Reserve physical accuracy claims for M07.

## M05.05 • WP-C02 · Automate the scenario workflow

Add a CPU-only scenario runner through the shared application service. Support pinned inputs, fault schedules, repeated runs, reset, time stepping, cancellation, bounded recording and structured outcomes. Preserve CLI compatibility and review proposed commands. Export trace and solver metadata for M06 and M07.

**How to verify**

Run a repeat with the same seed, a changed parameter, a changed seed where meaningful, missing configuration, a declared fault and cancellation. Check tolerance-based comparisons where exact equality is not claimed. A failed trial must survive in the result set.

## M05.06 • Verify M05 independently of Gazebo

Build a clean isolated installation from the documented prerequisites. Inspect direct and transitive dependencies, link requirements, runtime processes, service calls and asset resolution. Prepare the reproducible offline bundle and execute the full reference scenario and fault matrix without external services.

**How to verify**

Retain the environment and dependency manifests, versions, commands, solver and seed settings, repeated numerical comparisons and limitations. A Gazebo wrapper or the AUV depth test alone cannot pass. Record the actual M05 decision and list remaining Studio and hardware evidence.

## M05 decision

A clean environment builds and executes the reference workflow with no Gazebo dependency. A pinned offline installation repeats the tests within predefined limits. Provide the M05 portion of ACC-06 and the revised effort forecast. Gate C still needs Studio, actual hardware and program replay.

After the milestone review, the next milestone is M06 • Integrate graphical Studio with the CLI. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m06"></a>

# M06 • Integrate graphical Studio with the CLI

**Prompt for M06**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M06 brief, decision and current status to select one unfinished, eligible step within M06. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Deliver a local engineering interface that opens, edits, validates, simulates, builds, deploys and diagnoses the same project as the CLI. Keep control and permissions in shared Rust services.

**Review lead**  Studio lead

**Scope**  WP-C03 WP-C04

**Checks to trace**  ACC-01, ACC-04, ACC-06, ACC-07, ACC-10, ACC-12

**Entry conditions**

Inspect B07 and A06 before inspection work. C04 depends on B02, B04–B06, C02 and C03. Use the independent simulator already validated in M05 for acceptance. Keep unavailable hardware steps explicit.

**Start with these sources**

- docs/Neuradix_Studio_Implementation_Plan_v0.2.md
- docs/Neuradix_CLI_Command_Specification_v0.2.md
- docs/implementation/Gazebo-Independent-Simulation-Acceptance.md
- crates/studio/
- crates/cli/src/app/studio.rs

## M06.01 • WP-C03 · Build a local Studio shell on shared services

Inspect existing headless queries. Implement a small local web application backed by Rust services shared with the CLI. Choose the simplest measured framework and rendering approach. Expose one real project, its components, device capabilities, active versions and run state. Keep generated types aligned with the service schema.

**How to verify**

Start offline without an account. Show an actual project, a missing project and an incompatible schema. Test service unavailability and reconnection. Keep server binding and access scoped to the intended user. Screens backed only by static fixtures do not satisfy the workflow.

## M06.02 • WP-C03 · Inspect signals and explain decisions

Implement project graph, indexed timeline, signals, clocks and frames, units, health, firmware, resource view and command lineage. Display live, simulated, replayed, stale, estimated and predicted values distinctly where present. Show event versus receipt time and uncertainty. Use bounded native queries, cancellation and backpressure.

**How to verify**

Compare the UI with CLI results on identical data. Measure first useful view, scrub latency, working set and dropped or decimated samples under a named workload. Verify missing values are visible and display decimation leaves the source recording intact.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-studio --test inspection
cargo test --locked -p neuradix-cli --test studio --test explain
```

## M06.03 • WP-C04 · Edit and validate a project

Add focused forms for controller parameters, scene properties and physical or virtual bindings. Show a proposed-versus-active diff, target identity, firmware and configuration. Use the existing compiler for validation. Keep generated output paths separate from user-written components and preserve unrelated edits.

**How to verify**

Round-trip a valid edit. Reject bad units, wrong frames, unsupported targets, impossible budgets and an attempt to overwrite a manual file. Compare diagnostics and compiled lock with the CLI. Check cancellation, a failed save and recovery of the previous version.

## M06.04 • WP-C04 · Control the independent simulator

Connect configure, run, pause, step, reset and inspect to the same M05 service used by the CLI. Visualise part movement and sensor timing for the reference scene, including current controller state, fault markers and active model identity. Disable physical dispatch in every simulated and replayed route.

**How to verify**

Exercise both fault cases and baseline from UI and CLI on a Gazebo-free host. Check identical inputs, step numbers, clock, reset, outcomes and explicit tolerances. Capture meaningful screenshots and automated interaction tests, including stale data and reconnect.

## M06.05 • WP-C04 · Build, flash and diagnose through both interfaces

Connect the reviewed build, size, target selection, flash, monitor, launch and health operations to shared services. Show target identity and actionable preflight refusal, including stale preview detection. Require explicit physical authority and retain an operation record. Keep the local control loop independent of browser and host rendering.

**How to verify**

Walk a second engineer through both paths with actual authorised devices. Compare proposed, written and reported identities. Disconnect and overload the UI during an instrumented run, verify the agreed local behaviour and record failures. Without hardware, validate the dry run and leave physical ACC-10 pending.

## M06 decision

An engineer completes the documented edit-to-device workflow through both interfaces using matching project, run, configuration and firmware identities. Require the physical flash evidence and UI-loss test for the full claim. Retain M07 incident and qualification work.

After the milestone review, the next milestone is M07 • Qualify the integrated alpha. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m07"></a>

# M07 • Qualify the integrated alpha

**Prompt for M07**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M07 brief, decision and current status to select one unfinished, eligible step within M07. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Demonstrate the same reference system in software simulation, hardware in the loop and the physical rig. Give an independent engineer a recorded incident and prove the modified controller actually ran.

**Review lead**  Test and controls leads

**Scope**  WP-C05 WP-C06 plus linked A and B evidence

**Checks to trace**  ACC-06, ACC-07, ACC-08, ACC-09, ACC-10

**Entry conditions**

Check Gate B results, M05 independence, M06 shared services and A06/A07 evidence. Before qualification require the approved hardware matrix, calibration, separate validation cases, thresholds and repeat counts. Proceed with a dry run if equipment is unavailable.

**Start with these sources**

- docs/implementation/Gazebo-Independent-Simulation-Acceptance.md
- docs/Neuradix_Studio_Implementation_Plan_v0.2.md
- crates/runtime/src/replay.rs
- crates/record/
- crates/studio/
- crates/sim/

## M07.01 • WP-C05 · Lock the qualification protocol

Create a versioned test manifest and validator for the selected rig. Include firmware, host, backend, plant and controller, model and clock settings, independent instruments, calibration, uncertainty, workloads, repeats, timing, physical errors and stop conditions. Separate calibration from held-out trials. Obtain controls-owner review before trials.

**How to verify**

Reject missing or ambiguous units, thresholds, duplicate IDs, unsigned decisions where required, overlapping calibration and validation data and stale configuration. A protocol change creates a new revision and invalidates affected results. Do not choose limits after seeing results.

## M07.02 • WP-C05 · Build a software and HIL harness

Use one scenario definition with explicit software, simulated-plant plus real-controller, and physical bindings. Make allowed outputs mode-specific. Record sensor event, reception, authority decision, driver status and independently observed position. Preserve original timestamps, clock uncertainty, watchdog events and firmware identity.

**How to verify**

Run a synthetic self-test for wrong binding, dropped data, invalid clock and lost instrument. Prove simulation and replay cannot drive live hardware. Label all synthetic artefacts. Exercise a physical HIL path only under its approved conditions and identify the real and virtual components separately.

## M07.03 • WP-C05 · Execute and compare the trial matrix

Under the approved procedure, cover nominal behaviour, sensor delay, real motion error, communication loss, process failure, clock discontinuity and restart. Use both actual boards and the calibrated model. Retain every trial. Compute transit-time and speed error, observed jitter, deadline misses, recovery, model residual and measurement uncertainty per case.

**How to verify**

Report interface conformance, physical fidelity and timing separately against the predeclared criteria. Preserve failures and raw trace hashes. An acknowledgement alone cannot prove motion. Stop the affected physical test for unexplained motion, missed limits or loss of the independent reference.

## M07.04 • WP-C06 · Reproduce an incident with a changed controller

Capture an indexed recording and portable regression bundle with exact component, configuration, executable, model, input, seed, clock and tolerance identity. Provide distinct views for file integrity, open-loop program execution and closed-loop simulation. Connect Studio and CLI to the same comparison results.

**How to verify**

Prove execution with an unchanged run and a deliberate controller change, locate the first divergent decision and compare the subsequent simulated trajectory. Validate supported MCAP exports through an independent decoder. A simulated counterfactual cannot serve as a physical measurement.

**Existing regression checks**

Confirm the targets still apply. Add tests for the new behaviour.

```bash
cargo test --locked -p neuradix-runtime --test program_replay --test lockstep_replay
cargo test --locked -p neuradix-record --test roundtrip
```

## M07.05 • Review Gate C with another engineer

Supply a clean handover for a second engineer to distinguish a late report from belt slip, make a controlled change, rerun it and repeat an authorised hardware comparison. Record assistance and any misleading labels. Re-run worker containment and UI-loss tests under load. Reconcile delayed A/B evidence.

**How to verify**

Index ACC-06 to ACC-10 with the release identities, all raw traces, calibration, pass criteria, error summaries, reviewer and limits. Show what failed or did not run. If any required trial is missing, withhold Gate C closure and specify the exact rerun. Issue a new forecast for D and E.

## M07 decision

The independent reviewer can reproduce the tests and explain the error budget. Gate C requires ACC-06 through ACC-10 on the declared matrix, actual hardware, independent MCAP exchange, changed-program replay and a documented independent workflow. A partial HIL run leaves the alpha unqualified.

After the milestone review, the next milestone is M08 • Run scenarios locally and on two servers. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m08"></a>

# M08 • Run scenarios locally and on two servers

**Prompt for M08**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M08 brief, decision and current status to select one unfinished, eligible step within M08. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Run a pinned scenario locally and on two distinct worker servers. Recover after loss, keep results trustworthy and preserve local operation while the site is disconnected. Limit claims to the tested deployment.

**Review lead**  Operations lead

**Scope**  WP-D01 WP-D02 WP-D03 WP-D04

**Checks to trace**  ACC-01, ACC-04, ACC-11, ACC-12, ACC-13, ACC-14

**Entry conditions**

Check B02, B06, B07, C01, C06 and the A06 interfaces. Use the same validated scenario as M07 for acceptance. Design work can proceed against stable interfaces while external evidence is outstanding.

**Start with these sources**

- crates/transport-api/
- crates/record/
- docs/Neuradix_RFC_Backlog_v0.4.md
- docs/Neuradix_Studio_Implementation_Plan_v0.2.md
- docs/integrations/Neuradix-Manufacturing.md

## M08.01 • WP-D01 · Specify durable runs and implement local submission

Draft or reconcile RFC-0026 for immutable inputs, worker capabilities, run identity versus attempt identity, leases, heartbeats, cancellation and result acceptance. Use a durable local implementation first. Wire submit, inspect and cancel to the common CLI and Studio service.

**How to verify**

Submit the same scenario twice with an idempotency key, restart the service mid-run and reconcile status. Reject identity reuse with different input and incompatible workers. Keep failed or cancelled runs discoverable.

## M08.02 • WP-D01 · Add two-server workers

Implement capability negotiation, bounded lease renewal, attempt ownership, retry ceilings, cancellation and idempotent final publication across two worker endpoints. Restrict retries to independent offline jobs. Prevent any scheduler from replaying a physical command. Expose status and attempt history in both clients.

**How to verify**

Simulate worker death, delayed results, duplicate completion, clock discontinuity and cancellation races. A stale attempt cannot overwrite an accepted result. Verify one canonical accepted artefact, retained partial work and a terminal outcome when the retry budget expires.

## M08.03 • WP-D02 · Make results durable and recoverable

Implement content and version identity, scoped catalogue, checksums, bounded staging, explicit finalisation, pinning and retention. Start with a filesystem backend and add a compatible object-store implementation for server mode in a separate patch if needed. Keep indexes recoverable.

**How to verify**

Interrupt upload, fill a disposable quota, corrupt a staged object and run retention while release evidence is pinned. Verify incomplete data cannot become accepted, checksum errors are visible and the accepted result can be located and restored on another worker.

## M08.04 • WP-D03 · Qualify the network path

Draft or reconcile RFC-0027. Assess Zenoh as the first native backend behind the existing transport abstraction. Specify site discovery, authentication, routing, priorities, freshness, backpressure and bounded reconciliation. Keep backend types outside public project contracts. Measure a high-volume path before deciding on shared memory.

**How to verify**

Saturate bulk transfer in an isolated test network, introduce a partition, replay stale telemetry and reconnect with expired requests. Measure control latency, queue depth, loss and memory with payloads and hardware named. Verify old physical requests never resume.

## M08.05 • WP-D03 · Profile and qualify data locality

Use the measured large-payload case to implement the selected locality optimisation when justified. For shared memory, define ownership, lifetime, access scope, reclamation and a bounded fallback. If the planned feature lacks a demonstrated use case, record the decision and remaining D03 scope explicitly.

**How to verify**

Compare equivalent workloads with a baseline, cancellation, slow reader, process exit and producer restart. Report memory, copies and latency. Reject unreadable or stale buffers. No broad performance claim may rest on a single workload.

## M08.06 • WP-D04 · Operate a disconnected site

Implement project and site identities, roles, quotas, audit and desired-state reconciliation. Preserve local decision authority during loss of the server or viewer. Include a documented backup and restore mechanism for metadata and assets. Keep single-server operation usable without Kubernetes.

**How to verify**

Use controlled test identities for allowed and denied access, quota exhaustion, delayed state, disconnect and rejoin. Restore into an isolated empty environment, verify artefact hashes and reproduce a run. Reconnection cannot authorise an earlier physical operation.

## M08.07 • Review Gate D on real infrastructure

Provide a repeatable qualification procedure. Run one immutable case locally and on two explicitly designated servers with recorded topology. Exercise worker failure, duplicate response, cancellation, storage pressure, restore, link loss and overload. Retain the identity of the worker that produced each attempt.

**How to verify**

Compare outcomes under the declared policy and independently read restored data. Record ACC-11 to ACC-14 and relevant ACC-12 physical evidence. Two processes on one host count only as development coverage. Document actual limits, recovery observations and unresolved checks.

## M08 decision

Gate D requires ACC-11 through ACC-14 evidence on local and real two-server execution, including the applicable recovery and storage checks. Keep release installer checks with E01. Enterprise high availability and multi-tenant claims belong to F01.

After the milestone review, the next milestone is M09 • Package a release candidate. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m09"></a>

# M09 • Package a release candidate

**Prompt for M09**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M09 brief, decision and current status to select one unfinished, eligible step within M09. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Prepare a versioned offline Linux distribution for the declared host, boards, simulator and ROS 2 bridge. Package it for a clean external installation without relying on the developer’s checkout.

**Review lead**  Release lead

**Scope**  WP-E01 WP-E02 WP-E03

**Checks to trace**  ACC-01, ACC-02, ACC-08, ACC-10, ACC-14, ACC-15, ACC-16

**Entry conditions**

Check the relevant B02–B07, C04, D02 and D03 results for E01–E03. Gate D and applicable hardware proofs are needed for a fully evidenced release candidate. Contract and packaging development can use isolated rehearsal environments.

**Start with these sources**

- Cargo.lock
- rust-toolchain.toml
- docs/decisions/ADR-0002-license.md
- docs/Neuradix_CLI_Command_Specification_v0.2.md
- docs/Neuradix_Embedded_Profile_Implementation_Plan_v0.2.md

## M09.01 • WP-E01 · Define a reproducible release bundle

Define the exact host, architecture, toolchains, runtime, native dependencies, simulator and assets, board revisions, firmware and supported operations. Build a deterministic manifest, checksums, provenance, dependency and licence inventory, notice files and compatibility statements. Keep proprietary and customer data outside the bundle.

**How to verify**

Build on clean workers with the same inputs. Compare hashes and explain remaining variability. Verify missing assets, changed dependencies, unsupported architecture and unqualified operations are detected. Include documented offline prerequisites and resource budgets.

## M09.02 • WP-E01 · Verify signing and target identity

Implement signed metadata and verification at the supported host, gateway and device boundaries. Provide isolated test credentials only for rehearsals. Use an approved signing service or custodian for real candidates. Keep secrets out of the tree and logs. Clarify what each small board can actually verify.

**How to verify**

Exercise correct, wrong-target, modified, unknown-key, expired or superseded bundles according to policy. Reject failures before mutation. Verify production configuration rejects test trust. Record the approved signing reference and digest or mark signing outstanding.

## M09.03 • WP-E01 · Prove update and recovery

Provide staged activation, preflight, interruption handling, recovery instructions and rollback for each declared host or board capability. Preserve configuration, calibration and persistent authority across legitimate upgrades. Specify when wired recovery or an operator is required.

**How to verify**

Rehearse interrupted copy and activation in disposable installations. For actual devices use only approved supervised procedures. Reboot after failure and verify the active identity, old-authority rejection and an intact recovery path. Avoid unsupported secure-boot or dual-bank claims.

## M09.04 • WP-E02 · Implement one ROS 2 bridge

Select one maintained, explicitly named ROS 2 distribution, client library, driver and middleware matrix based on current project requirements. Implement the necessary topic, service, action and cancellation paths. Map quality of service, time, frames, units, errors and provenance. Keep native operation independent of ROS and Gazebo.

**How to verify**

Use independent ROS clients in both directions. Check clock jumps, incompatible QoS, conversion loss, timeout, cancellation and stale data. Verify native control cannot be bypassed and exported recordings remain independently readable. Run the core without ROS installed.

## M09.05 • WP-E03 · Install and use the SDK offline

Package the Linux installer, board toolchains, simulator assets, templates, example project, documented APIs, command help and completions, upgrade policy and troubleshooting. Separate implemented commands from proposals. Keep tool paths independent of the original user account.

**How to verify**

Install on a clean supported host with networking disabled and empty application caches using the prepared bundle. Build, run and inspect the example. Exercise uninstall or recovery on a disposable installation. Keep a second engineer’s independent reproduction pending until observed.

## M09.06 • Freeze and hand over the candidate

Create an immutable candidate evidence index containing source and output hashes, configuration, target matrix, build log, dependency inventory, signed artefact references, offline instructions, failure recovery and current exclusions. Prepare a clean handover to the external test lead. Use approved distribution channels only.

**How to verify**

Independently verify the candidate digest against installation and firmware reports. Confirm tests apply to the exact candidate or retain gaps. Any candidate change requires a new identity, impact review and reruns. Keep public tags and release publication outside this task.

## M09 decision

An independent engineer can install the exact candidate offline, reproduce the reference workflow and recover from a failed update. Require genuine authorised signing, matching provenance and an independently tested ROS 2 matrix for the candidate claim. M09 does not authorise a public release.

After the milestone review, the next milestone is M10 • Run paid pilots and measure adoption. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m10"></a>

# M10 • Run paid pilots and measure adoption

**Prompt for M10**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M10 brief, decision and current status to select one unfinished, eligible step within M10. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Determine whether a customer can install the candidate, diagnose a recurring fault, come back for another task and justify paying for ongoing support. Separate pilot preparation, execution and purchase evidence.

**Review lead**  Product lead

**Scope**  WP-E05 and two independent evaluations

**Checks to trace**  ACC-01, ACC-07, ACC-08, ACC-10, ACC-14, ACC-16

**Entry conditions**

A verified M09 candidate, an agreed operator procedure, a customer agreement and authority to use the data are required for an actual pilot. Prepare reusable materials without customer data while those decisions are open.

**Start with these sources**

- docs/Neuradix_Capability_Status.md
- docs/Neuradix_Studio_Implementation_Plan_v0.2.md
- docs/integrations/Neuradix-Manufacturing.md
- docs/Neuradix_Implementation_Plan_v0.4.md

## M10.01 • WP-E05 · Prepare a bounded pilot

Draft a customer-facing scope of work, installation checklist, architecture overview, reference tutorial, fault-finding guide, migration notes, role assignments, support window, exclusions and feedback form. Include an embedded or controls engineer, integrator and test or operations perspective. Prepare the material for review without sending it.

**How to verify**

Dry-run the instructions in an isolated setting with public or synthetic inputs. Verify every published command against the candidate and flag all undocumented assistance. Record missing authority, installation equipment and participation decisions separately.

## M10.02 • WP-E05 · Design the comparison and cost model

Predefine matched incidents, correct diagnosis, start and stop times, repeat visits, help, exclusions and failures. Reverse tool order for the second team. Build a small reproducible calculator using anonymised inputs. Compute median diagnosis improvement against a positive comparable baseline and contribution after labour, travel, equipment and support reserve.

**How to verify**

Test missing, zero, invalid, mixed-unit and incomplete data. Include failure counts separately to prevent an apparent speed gain from wrong diagnoses. The review proposed 30% faster median diagnosis with no increase in errors. Use it only as a proposal until agreed. Mark all demonstration data synthetic.

## M10.03 • Run and assess the first paid pilot

When authorised evidence is available, check candidate identity, independent installation, incident reproduction, change verification, recovery and a second task. Process only permitted de-identified records. Capture assistance, misunderstandings, setup time, support effort and the customer’s actual purchase response. If access is missing, provide only the precise participant handover and collection procedure.

**How to verify**

Reconcile run IDs with protected evidence references and an accountable observer. Distinguish an enquiry, a signed pilot, a paid trial and a support commitment. Exclude customer identifiers, invoices, production logs and commercial terms from the public repository.

## M10.04 • Repeat with an independent team and decide

Use a second team with the counterbalanced order and unchanged scoring definitions. Record comparable results and uncertainty. Fix a repeated onboarding or usability problem in a bounded change, then rerun the affected workflow on an identified replacement candidate. Keep pre-fix results.

**How to verify**

Report both teams separately, unsuccessful diagnoses, assistance, subsequent use, annual value estimates, pilot contribution and the decision to continue, narrow or stop. Link only permitted evidence. Do not infer demand from a two-team experiment or turn missing observations into success.

## M10 decision

Require evidence of a scoped paid evaluation, an independent second team, repeat use, reported effort, support costs and a purchasing decision. Record a negative result honestly. A plan or rehearsal does not satisfy this milestone.

After the milestone review, the next milestone is M11 • Qualify version 1.0 against all sixteen checks. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m11"></a>

# M11 • Qualify version 1.0 against all sixteen checks

**Prompt for M11**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M11 brief, decision and current status to select one unfinished, eligible step within M11. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Evaluate the exact candidate against the repository’s entire acceptance catalogue. Find and fix release blockers one at a time. Prepare the Gate E decision for independent human review.

**Review lead**  Test and release leads

**Scope**  WP-E04 with WP-E05 evidence

**Checks to trace**  ACC-01, ACC-02, ACC-03, ACC-04, ACC-05, ACC-06, ACC-07, ACC-08, ACC-09, ACC-10, ACC-11, ACC-12, ACC-13, ACC-14, ACC-15, ACC-16

**Entry conditions**

Use the immutable candidate, Gates A–D, all current E04 dependencies and the applicable external results from M10. Qualification preparation may begin earlier. Any missing mandatory proof prevents a positive decision for the associated release.

**Start with these sources**

- docs/Neuradix_Implementation_Plan_v0.4.md
- docs/Neuradix_Robotics_Platform_Functional_Specification_v0.6.md
- docs/implementation/Gazebo-Independent-Simulation-Acceptance.md
- .github/workflows/rust.yml

## M11.01 • WP-E04 · Create a release evidence validator

Derive all 16 procedures and pass conditions from section 6 of the current plan. Build a small reusable validator or extend the existing release tooling. Require exact release, source, environment and deployment identities, instrument and tool settings, criteria, raw evidence, observed results, limitations, reviewer and status for each group.

**How to verify**

Exercise missing IDs, duplicates, stale hashes, wrong board, placeholder paths, silent skips, failed mandatory cases, incomplete reviews and a complete synthetic manifest. Even a structurally valid synthetic bundle cannot authorise release. Retain a human-readable report and non-success outcome for unresolved blockers.

## M11.02 • WP-E04 · Verify ACC-01 through ACC-05

Run the defined candidate checks for offline project reproduction, physical board and ABI conformance, identity and units, deployment constraints and live authority. Reuse earlier records only when the tested identities still match and the plan accepts the evidence. Address the first genuine failure in a focused change.

**How to verify**

Require independent offline reproduction, real board vectors, calibration and placement refusal, invalid deadline and clock cases, reset and rollover traces and physical response within approved limits. A required unavailable test stays NOT RUN. Distinguish measured timing from a guaranteed upper bound.

## M11.03 • WP-E04 · Verify ACC-06 through ACC-10

Check clean independent simulation and HIL, changed-controller execution, standard MCAP exchange, process-tree limits and the full Studio and CLI workflow. Exercise parser robustness on local owned fixtures and sustained overload in disposable test environments. Validate identical inputs across the comparison.

**How to verify**

Retain calibration, held-out errors, seeds, execution counts, changed trajectories, independently decoded recordings, measured memory, extension cleanup, live identity and operator results. Confirm viewer and extension failures leave the required local behaviour intact.

## M11.04 • WP-E04 · Verify ACC-11 through ACC-16

Execute the real distributed recovery, network loss and overload, project isolation, installation, storage and backup recovery, independent ROS 2 semantics and external support checks. Audit tool execution and the proposed compatibility, security, migration and deprecation commitments against the candidate.

**How to verify**

Require two worker hosts, restored matching artefacts, failed access outside authorised roles, quota outcomes, rejected obsolete requests, interrupted-update recovery, ROS action cancellation and transparent unsupported mappings. Confirm independent engineer adoption records exist for the release under review.

## M11.05 • Triage defects and submit the Gate E decision

Sort by effect on correctness, control, data integrity, recovery, customer outcome and support. Fix one blocker per reviewable patch, issue a revised candidate as needed, invalidate affected evidence and rerun. When the register is complete, assemble a signed-off scope proposal, known limitations, owner assignments and a go or hold recommendation.

**How to verify**

Verify the exact final candidate and every required group again. Never exempt a mandatory feature silently. A scope change needs an explicit owner decision and matching plan and public claims. Human authorisation must be real. Do not tag, publish or imply independent certification.

## M11 decision

All 16 acceptance groups have current attributable evidence, all applicable checks pass, critical defects are resolved, the supported scope matches the demonstrated configuration and accountable reviewers have authorised Gate E. A decision to postpone is a valid review result. Keep launch blocked.

After the milestone review, the next milestone is M12 • Launch and hand over the supported product. Confirm dependencies before recommending it.

[Return to index](#index)

---

<a id="m12"></a>

# M12 • Launch and hand over the supported product

**Prompt for M12**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. Use the M12 brief, decision and current status to select one unfinished, eligible step within M12. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Prepare the supported distribution of Neuradix Robotics Platform, complete the first customer onboarding and transfer ongoing responsibility to named owners. Separate release readiness from actual publication and paid support.

**Review lead**  Business and release owners

**Scope**  Launch after Gate E

**Checks to trace**  ACC-01, ACC-14, ACC-15, ACC-16

**Entry conditions**

Require the reviewed Gate E decision on the exact candidate for public release, plus commercial, licensing, regulatory and operational approval appropriate to the offer. Drafts and private rehearsals can proceed earlier. This prompt alone grants no permission to publish, send, charge or deploy.

**Start with these sources**

- LICENSE
- docs/decisions/ADR-0002-license.md
- docs/Neuradix_Robotics_Platform_Functional_Specification_v0.6.md
- docs/Neuradix_Capability_Status.md
- docs/integrations/Neuradix-Manufacturing.md

## M12.01 • Define the supported offer and responsibilities

Draft a service catalogue covering the tested distribution, commissioning, training, maintenance, annual support, optional adapters, scope, exclusions, pricing basis, response objectives, updates and end-of-support terms. Preserve Apache-2.0 obligations and dependency notices. Create a review checklist for the exact offer and jurisdiction, including name clearance, EU product and cybersecurity responsibilities where relevant.

**How to verify**

Trace each public claim to approved evidence and each promise to a staffed owner and budget. Record review decisions from authorised specialists. Do not invent prices, legal clearance, certifications, response guarantees or purchase commitments. Keep private commercial assumptions outside the public tree.

## M12.02 • Rehearse release and support recovery

Prepare versioned release notes, checksums, notices, install and rollback guidance, known limitations, escalation contacts, vulnerability intake, maintenance calendar and a publication checklist. Rehearse in a private staging location with a clean download, signature verification, install, upgrade, recovery and support ticket exercise.

**How to verify**

Identify the exact build to be distributed. A rebuild, version change or re-signing requires an impact check and applicable requalification. Test a missing approval, wrong digest and broken download. Output the proposed irreversible actions for the authorised owner. Do not execute them from this prompt alone.

## M12.03 • Verify launch and onboard the first customer

Only under separate explicit release authority, assist with the approved action for the exact destination and version. Otherwise prepare the operator checklist. Collect the actual publication reference, post-distribution checksum, handover, agreed support terms, named contacts, recovery rehearsal and first support decision. Keep private data in approved business records.

**How to verify**

Confirm the external artefact matches Gate E. Record actual onboarding and recovery evidence, open incidents and ownership. If only a rehearsal exists, report READY FOR APPROVAL. If published without a first supported customer, report ONBOARDING PENDING. Close M12 only with real completion evidence.

## M12.04 • Close the first release and schedule the service review

Once handover is evidenced, write a concise closure record with approved scope, remaining risk, incident ownership and a proposed 30-day service review. Record diagnosis time, support burden, margin, repeat use, update reliability and customer feedback when available. Rank future packs by the buyer problem they solve.

**How to verify**

Reconcile every M01–M12 decision with current source, release, commercial and operator evidence. List anything still pending. Leave the 30-day observations pending until measured. End the core programme here. Do not automatically start optional F work.

## M12 decision

The approved build is available through the authorised channel, verified after delivery, and covered by accepted terms and an assigned support owner. Require the first actual support agreement, independent installation, recovery and customer handover. Otherwise distinguish ready for approval, released and awaiting onboarding.

End the core sequence at M12.04. Await a separate decision for an extension.

[Return to index](#index)

---

<a id="f01"></a>

# F01 • Enterprise availability and tenant isolation

**Prompt for F01**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. I selected this optional pack separately. Use the F01 brief, decision and current status to select one unfinished, eligible step within F01. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Qualify redundancy and isolation for one named topology. Establish a separate support and test budget.

**Review lead**  Operations and security leads

**Scope**  WP-F01

**Checks to trace**  ACC-11, ACC-12, ACC-13, ACC-14

**Entry conditions**

Start only on the owner’s selection with D04 and E04 evidence, a service owner and a consented test deployment. Obtain target recovery times, permitted data loss and representative load before trials.

**Start with these sources**

- docs/Neuradix_RFC_Backlog_v0.4.md
- docs/Neuradix_Implementation_Plan_v0.4.md

## F01.01 • Design a bounded deployment

Amend RFC-0027 as needed. Define redundant services, data ownership, tenant boundaries, quota accounting, failover, backup and recovery. Implement the smallest independently testable redundancy increment using disposable sites. Treat Kubernetes as an optional deployment choice.

**How to verify**

Simulate an unavailable service and an interrupted restore. Demand a consistent accepted result and isolation between two synthetic tenants. Prevent the control plane from issuing duplicate physical operations.

## F01.02 • Qualify availability and isolation

Complete the approved topology and retention plan. Run controlled loss, failover, noisy-neighbour and disaster recovery trials with representative load on named infrastructure.

**How to verify**

Measure recovery and data loss against targets. Verify role and quota isolation, restored audit continuity and site-local behaviour. Publish a candidate matrix for owner review.

## F01 decision

Only the measured topology, workload and recovery limits have independent support evidence. Exclude untested cloud or Kubernetes environments.

Finish with this pack’s review. No other extension is automatically authorised.

[Return to index](#index)

---

<a id="f02"></a>

# F02 • Fleet deployment and operations

**Prompt for F02**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. I selected this optional pack separately. Use the F02 brief, decision and current status to select one unfinished, eligible step within F02. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Deliver staged software distribution and recovery for one selected industrial fleet.

**Review lead**  Fleet operations lead

**Scope**  WP-F02

**Checks to trace**  ACC-11, ACC-12, ACC-13, ACC-14, ACC-16

**Entry conditions**

Require D04, E01 and E04 evidence plus an operator-approved pilot scope. Use a disposable fleet for development.

**Start with these sources**

- docs/Neuradix_RFC_Backlog_v0.4.md
- docs/Neuradix_Implementation_Plan_v0.4.md

## F02.01 • Build inventory and cohort plans

Implement scoped site inventory, reported versus desired versions, signed immutable rollout plans, cohort selection, progress, operator approval and pause criteria. Keep the existing local permissions and preserve incident ownership through disconnection.

**How to verify**

Test mixed versions, a missing target, an offline site and a failed initial cohort. Subsequent rollout must pause according to policy. Show the prior active build and responsible operator.

## F02.02 • Rehearse partial failure and recovery

Provide incident and rollback views, reconciliation and a controlled multi-site qualification procedure. Run a dry rehearsal first and record actual operator-run pilot results separately.

**How to verify**

Verify bounded retries, no duplicate execution, old-request rejection and recoverable site state. Record tested fleet count, traffic, rejoin time, supported versions and limitations.

## F02 decision

A supervised multi-site evaluation measures staged deployment, failure, rejoin and rollback within a declared support envelope.

Finish with this pack’s review. No other extension is automatically authorised.

[Return to index](#index)

---

<a id="f03"></a>

# F03 • One industrial adapter or additional board

**Prompt for F03**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. I selected this optional pack separately. Use the F03 brief, decision and current status to select one unfinished, eligible step within F03. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Select one new industrial interface or board family. For Neuradix Manufacturing, start with one named machine or cell interface and an approved task.

**Review lead**  Embedded and integration leads

**Scope**  WP-F03

**Checks to trace**  ACC-02, ACC-03, ACC-04, ACC-05, ACC-12, ACC-14

**Entry conditions**

Check B04, B05, B06, E03 and E04. For Manufacturing, record RI-01 scope, A04/A08, B07, applicable D03 and equipment-specific dependencies. An earlier experimental adapter requires an explicit roadmap and resourcing decision. Discovery may occur earlier.

**Start with these sources**

- docs/integrations/Neuradix-Manufacturing.md
- docs/Neuradix_Embedded_Profile_Implementation_Plan_v0.2.md

## F03.01 • Implement a bounded interface

Define capabilities, semantics, bindings, identity, clock relation, errors, operator authority and unsupported actions. Start with a read-only emulator. For Manufacturing record idempotency, task, work order, equipment, lot, hold and outcome references, including unknown outcome. Reuse shared services and the existing permission boundary.

**How to verify**

Check unsupported commands, wrong principal, stale telemetry, duplicate events, expired tasks, a hold and acknowledgement loss. Recover the previous outcome before considering any repeat. Keep ERP confirmation separate from physical execution.

## F03.02 • Qualify the selected profile

Implement the approved path in small patches and capture reviewed compatibility, diagnostics, update and commissioning evidence. For Manufacturing, map the work onto RI-02 to RI-05 without changing other repositories unless explicitly scoped.

**How to verify**

Test actual transport loss, reset, upgrade, timing, manual override and outcome recovery on approved equipment. Defer ROS integration for this adapter unless the equipment needs it. Keep the core E02 requirement intact.

## F03 decision

Require real hardware, exact protocol, controller, firmware and driver versions, measured failure and recovery tests, maintainer and renewal budget. Keep Manufacturing acceptance separate from general platform support.

Finish with this pack’s review. No other extension is automatically authorised.

[Return to index](#index)

---

<a id="f04"></a>

# F04 • Qualify one domain model

**Prompt for F04**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. I selected this optional pack separately. Use the F04 brief, decision and current status to select one unfinished, eligible step within F04. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Extend the shared simulator for one approved civil research or industrial use case. An instrumented laboratory water tank is a suitable proposal if marine work is selected.

**Review lead**  Simulation and domain leads

**Scope**  WP-F04

**Checks to trace**  ACC-03, ACC-05, ACC-06, ACC-07, ACC-10

**Entry conditions**

Require C02, C05, E04 and expertise, measurement access and cost approval for that domain. Do not select multiple domains automatically.

**Start with these sources**

- docs/implementation/Gazebo-Independent-Simulation-Acceptance.md
- crates/sim/
- examples/auv-depth-sim/

## F04.01 • Establish model scope

Define state variables, frames, sensors, response model, calibration uncertainty and held-out scenarios. For the tank example address buoyancy, drag, measured response and underwater sensing only within the selected experiment. Extend the existing shared interfaces and preserve the fast depth fixture.

**How to verify**

Test dimensions, coordinate transformations, repeatability and boundary conditions. Expose unsupported physics. Do not extrapolate the simple depth example to a full vehicle.

## F04.02 • Validate against instruments

Implement the selected model and comparison harness one subsystem at a time. Compare raw measured and simulated traces from the agreed independent validation cases.

**How to verify**

Report residuals, repeatability, uncertainty and applicability. Identify where the model fails. Keep every unsupported state explicitly outside the qualified envelope.

## F04 decision

An independent domain reviewer accepts measured error, assumptions, operating range and known limits for the chosen application.

Finish with this pack’s review. No other extension is automatically authorised.

[Return to index](#index)

---

<a id="f05"></a>

# F05 • Optional AI assistance

**Prompt for F05**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. I selected this optional pack separately. Use the F05 brief, decision and current status to select one unfinished, eligible step within F05. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Choose one opt-in analysis use case, such as explaining equipment faults from past incidents. Keep conventional control fully usable offline with AI disabled.

**Review lead**  Data and test leads

**Scope**  WP-F05

**Checks to trace**  ACC-01, ACC-05, ACC-07, ACC-09, ACC-16

**Entry conditions**

Check C06, D01, E01 and E04. Require a named model adapter, approved local data source and an independent evaluation set. No customer data may leave the approved environment.

**Start with these sources**

- docs/Neuradix_Studio_Implementation_Plan_v0.2.md
- docs/Neuradix_Implementation_Plan_v0.4.md

## F05.01 • Build a repeatable comparison

Version the data conversion, features, preprocessing, model metadata, licences, held-out split and baseline. Add shadow analysis of an incident bundle, with evidence links and an uncertainty or abstention outcome. Keep outputs advisory.

**How to verify**

Prevent train-test leakage across repeated incidents. Measure correctness, coverage, latency, memory and cost against the non-AI method. Flag insufficient evidence and missing artefacts.

## F05.02 • Integrate optional review

Show suggestions in Studio with references. Apply any accepted project edits through normal validation and human review. Keep the model outside the authority path and disable upload by default.

**How to verify**

Test absent model, offline operation, stale and invalid output, timeouts and removal of the adapter. Verify identical conventional control and no live dispatch from suggestions.

## F05 decision

Model and data provenance, held-out benefit and limits are measured. Ordinary builds and operation remain independent of model, network and cloud.

Finish with this pack’s review. No other extension is automatically authorised.

[Return to index](#index)

---

<a id="f06"></a>

# F06 • Multi-robot coordination for a civil test cell

**Prompt for F06**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. I selected this optional pack separately. Use the F06 brief, decision and current status to select one unfinished, eligible step within F06. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Evaluate one supervised indoor logistics scenario using two simulated material carts first.

**Review lead**  Distributed systems lead

**Scope**  WP-F06

**Checks to trace**  ACC-04, ACC-05, ACC-06, ACC-11, ACC-12

**Entry conditions**

Check F02 and F04 evidence. Establish the bounded operating environment, test owner and local priority rules. Additional domains require separate decisions.

**Start with these sources**

- docs/Neuradix_RFC_Backlog_v0.4.md
- docs/Neuradix_Implementation_Plan_v0.4.md

## F06.01 • Coordinate an indoor transfer

Specify membership epochs, exclusive task claims, shared state and bounded reconciliation. Use the existing offline scenario interfaces to model two carts sharing a transfer station. Preserve local operating limits and operator intervention.

**How to verify**

Check duplicate allocation, stale membership, delayed updates and loss of the coordinator. Old reservations cannot overwrite a newer decision.

## F06.02 • Test partial failure

Add reproducible loss, partition, rejoin and single-cart unavailability scenarios. Record progress, ownership, local constraints and event order. Prepare a separate supervised demonstration plan if equipment is in scope.

**How to verify**

Check no duplicate completed task, bounded retry, conservative local state and measured communication load. Publish tested scale and visible exclusions.

## F06 decision

Membership changes, communication loss and reconciliation preserve declared local behaviour under the measured load. A simulation qualifies only the tested simulated scope.

Finish with this pack’s review. No other extension is automatically authorised.

[Return to index](#index)

---

<a id="f07"></a>

# F07 • One XR inspection profile

**Prompt for F07**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. I selected this optional pack separately. Use the F07 brief, decision and current status to select one unfinished, eligible step within F07. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Provide a read-only headset inspection workflow first, using existing Studio services and one named headset.

**Review lead**  Studio and XR leads

**Scope**  WP-F07

**Checks to trace**  ACC-04, ACC-10, ACC-12

**Entry conditions**

Require C03, C04 and F04 plus a real device and agreed comfort, accessibility, frame stability and fallback criteria.

**Start with these sources**

- docs/Neuradix_Studio_XR_Implementation_Plan_v0.2.md
- docs/Neuradix_Studio_Implementation_Plan_v0.2.md

## F07.01 • Compare rendering approaches

Compare a small web and native option on the selected device. Load one known scene from Studio, preserve units and frames, and visibly distinguish live, stale, estimated, simulated, predicted and replayed state. Record the decision.

**How to verify**

Check clock drift, source changes, lost tracking, degraded data, frame stability and handoff to desktop. A desktop mock-up alone cannot establish headset performance.

## F07.02 • Complete one supervised inspection

Implement a repeatable inspection and annotation task. Route any subsequent operator intent through the normal reviewed authority path. Retain the conventional display and avoid direct headset control.

**How to verify**

Test headset and link loss, reconnection, reduced accessibility and stale data. Record user feedback and independent control continuity before claiming support.

## F07 decision

A real-device review confirms state labels, observed responsiveness, accessible desktop fallback and uninterrupted control after headset loss.

Finish with this pack’s review. No other extension is automatically authorised.

[Return to index](#index)

---

<a id="f08"></a>

# F08 • Flight assurance feasibility study

**Prompt for F08**

```text
In Neuradix_Claude_Code.md find the working rules by heading and apply the budget policy. I selected this optional pack separately. Use the F08 brief, decision and current status to select one unfinished, eligible step within F08. Read its instructions and checks. Implement one increment, verify it, record any missing evidence, give the next exact ID and stop.
```

Prepare a feasibility and evidence study for a named civil scientific payload. Restrict this assignment to documentation, scope and assurance planning.

**Review lead**  Assurance lead

**Scope**  WP-F08

**Checks to trace**  ACC-04, ACC-05, ACC-16

**Entry conditions**

Check E04 and F04 evidence and identify a responsible operator, qualified engineering reviewers and one proposed civil use. Stop at discovery.

**Start with these sources**

- docs/Neuradix_Implementation_Plan_v0.4.md
- docs/Neuradix_Robotics_Platform_Functional_Specification_v0.6.md

## F08.01 • Assess the assurance gap

Map proposed use, restricted runtime, hardware and OS assumptions, timing evidence, fault handling, toolchain provenance, responsibilities and external review needs. Preserve existing specification identifiers. Identify unavailable expertise and evidence.

**How to verify**

Separate existing software tests from evidence that the new use would require. Record unresolved responsibilities and stop conditions. Do not implement or operate a vehicle.

## F08.02 • Prepare a decision on further study

Draft an independently reviewable prototype research plan, team and equipment requirements, cost and schedule assumptions, unknowns and explicit exclusions.

**How to verify**

Require an owner decision before any follow-on programme. A feasibility review provides no certification, operational approval or authority to launch.

## F08 decision

An accountable reviewer has considered a bounded feasibility report, gap map, proposed prototype study and separately costed work. No flight release or operational authority follows.

Finish with this pack’s review. No other extension is automatically authorised.

[Return to index](#index)
