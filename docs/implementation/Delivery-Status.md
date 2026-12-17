# Delivery status

Compact progress record for the milestone steps in
[Neuradix_Claude_Code.md](../../Neuradix_Claude_Code.md). It tracks only steps that have been
worked on. Implementation claims and their evidence stay in
[Capability Status](../Neuradix_Capability_Status.md); this record does not repeat them.

Reconcile this record with Git, open pull requests and CI at the start of each session. The review
baseline is `af4e59f4027bdc11377be18265046ff1946a86f8` (14 December 2026).

**States:**

- *Implementation:* not started, PARTIAL or built. A milestone decision has n/a here.
- *Integration:* in review on a branch or pull request, or integrated on `main`.
- *Acceptance:* evidence pending, independently accepted or, for a milestone decision, open or
  closed.

Step counts measure how work is organised, not percentage complete.

## Steps

| ID | Step | Implementation | Integration | Acceptance | Owner | Next |
|---|---|---|---|---|---|---|
| M01.01 | Draft an offer someone can evaluate | Built | Integrated on `main` at `41bc653` (PR #36) | Evidence pending: product-lead review and customer interviews | Product lead, to be named | M01.02 |
| M01.02 | Specify one measurable reference system | Built | Integrated on `main` at `41bc653` (PR #36) | Evidence pending: owner selection and approvals | Platform lead and test/control owner, to be named; product owner confirms | M01.03 |
| M01.03 | Review the opportunity and start the evidence register | Built | Integrated on `main` at `41bc653` (PR #36) | Evidence pending: MI-1 to MI-8, and product-lead and product-owner review | Product owner, to be named | M02.01 |
| M01 | Milestone decision | n/a | n/a | Open, decision pending; see the [decision record](../product/M01-Decision-Record.md) | Product owner, to be named | n/a |
| M02.01 | WP-A01 · Reconcile what actually merged | Built | Integrated on `main` at `7d360d0` (PR #37) | Evidence pending: independent Platform-lead review | Platform lead, to be named | M02.02 |
| M02.01a | WP-A01 · Reconcile stale current claims in evidence notes and RFCs | Built | Integrated on `main` at `7d360d0` (PR #39 merged into the PR #37 branch as `77f0f39`) | Evidence pending: independent Platform-lead review | Platform lead, to be named | M02.02 |
| M02.02 | WP-A01 · Make unavailable checks visible | Built, including follow-ups M02.02a to M02.02c | Integrated on `main` at `96e9e79` (PR #40); follow-ups as below | Evidence pending: independent Platform-lead review | Platform lead, to be named | M02.03 |
| M02.02a | WP-A01 · Inventory self-test mutation dropped | Built | Integrated on `main` at `294c916` (PR #41) | Evidence pending: independent Platform-lead review | Platform lead, to be named | M02.02b |
| M02.02b | WP-A01 · MCU allocator scan | Built | Integrated on `main` at `7e2a414` (PR #42) | Evidence pending: independent Platform-lead review | Platform lead, to be named | M02.02c |
| M02.02c | WP-A01 · Recording-tool checks under optimisation | Built | Integrated on `main` at `61ebc3a` (PR #43) | Evidence pending: independent Platform-lead review | Platform lead, to be named | M02.03 |
| M02.03 | WP-A02 · Finish the wire decision | Built; RFC-0024 drafted as Proposed, not adopted | Integrated on `main` at `8ad6f45` (PR #44) | Evidence pending: independent Embedded review, then adoption of RFC-0024 by the platform lead through design review | Contracts/runtime, to be named | M02.04 |
| M02.04 | WP-A03 · Build independent device conformance vectors | Built: vectors, harness, result format and host checker; no board run | Integrated on `main` at `01ea453` (PR #45) | Evidence pending: independent Contracts/runtime review; physical Uno vectors and measured stack in M04.07 | Embedded, to be named | M02.05 |
| M02.05 | WP-A04 · Require reserved permissions at live startup | Built: live adapters need a reserved generation from the first grant; Simulation and Replay keep an explicit offline compatibility path | Integrated on `main` at `da84f66` (PR #46) | Evidence pending: independent Embedded review | Safety/runtime, to be named | M02.06 |
| M02.06 | WP-A08 · Bind a validated graph to runtime authority | Built: declared actuator paths on resolved graphs and a host binding crate that joins them, through a reviewed deployment, to the A04 reserved grant; no scheduler, board or embedded binding; RFC-0019 amendment drafted as Proposed, not adopted | Integrated on `main` at `5d616ce` (PR #47) | Evidence pending: independent Runtime review, then adoption of the RFC-0019 amendment through design review | Contracts/runtime, to be named | M02.07 |
| M02.07 | WP-A05 · Bound extension resource use as a group | Built: an opt-in cgroup v2 leaf per worker launch with a supervisor-checked lifetime CPU budget for the whole tree, an optional kernel memory limit and whole-leaf cleanup; an unconfigured worker is unchanged; RFC-0018 amendment drafted as Proposed, not adopted | Integrated on `main` at `40e1a4f` (PR #48) | Evidence pending: independent Runtime review, then adoption of the RFC-0018 amendment through design review | Runtime/SDK, to be named | M02.08 |
| M02.08 | WP-A06 · Bound all native recording entry points | Built: the six commands that load a recording and `record migrate` read native input through one bounded reader that refuses an oversized regular file from its size, caps container bytes, records and the manifest, and reads pipes; reports over repeated manifest channels take linear work; RFC-0015 amendment drafted as Proposed, not adopted | Integrated on `main` at `a9ee98e` (PR #49) | Evidence pending: independent Runtime/test review, then adoption of the RFC-0015 amendment through design review | Data/recording, to be named | M02.09 |
| M02.09 | WP-A06 · Qualify independent MCAP exchange | Built: representative independent fixtures (raw, LZ4 and refused Zstandard chunks; eight channels, five schema encodings, separate log and publish times), truncation, byte-flip and chunk-removal tests, with detection depending on the CRCs and Statistics a file carries, a round trip through the official Python reader, memory and address-space sweeps for streaming, archive and CLI queries, and importer fixes so its copies, lists, decoded chunks and new schemas refuse with `OutOfMemory`; a late-abort fix (PR #51) admits its read buffer, parsed records, LZ4 decoder and manifest parse before they are allocated, leaving small allocations without a fallible path | Integrated on `main` at `a252d9b` (PR #50); the late-abort fix in review in PR #51 | Evidence pending: independent Runtime/test review; customer-scale workloads | Data/recording, to be named | M02.10 |

## M01.01 · Draft an offer someone can evaluate

Recorded 14 December 2026 against `main` at `8699d14`. No pull request was open at the start.

**Delivered** (documentation only; runtime behaviour unchanged):

- [Design-partner brief](../product/M01-Design-Partner-Brief.md): one page proposing a fixed-scope
  evidence review for a machine builder or automation integrator. It states scope, exclusions,
  evidence requested, buyer, operator, deliverable and the purchase decisions. It separates a
  delayed report from belt slip and from part slip.
- [Cause-separation notes](../product/M01-Cause-Separation-Notes.md): the signatures of five cases
  and the seven measurement conditions those signatures depend on. These notes are input to M01.02.
- [Interview guide](../product/M01-Interview-Guide.md): screening, questions, a private record and
  commitment signals.
- [Baseline measurement sheet](../product/M01-Baseline-Measurement-Sheet.md): blank baseline for
  incident frequency, diagnosis time, repeat visits, labour and production loss. It includes two
  purchase tests, rules against double counting, a hypothetical worked example with units and seven
  findings that make the work uneconomic.

**Decisions searched.** No owner-selected reference application was found in the specification,
plan, decision records or the [Manufacturing note](../integrations/Neuradix-Manufacturing.md). The
plan's default reference system is an "instrumented motor/sensor rig or small mobile robot". The
guarded benchtop conveyor is a motor/sensor rig variant and remains a proposal for M01.02, pending
the owner's selection.

**Checks traced:**

- **ACC-16:** the brief does not market development features as supported.
- **ACC-06:** the brief proposes the delayed-report and slip cases as a candidate fault case. Under
  the [Gazebo-independent contract](Gazebo-Independent-Simulation-Acceptance.md), selection rests
  with the platform lead and the test/control owner.
- **ACC-05:** not affected. The distinction between detection and receipt time is an input to the
  M01.02 time model, not ACC-05 evidence.
- **ACC-01, ACC-02 and ACC-10:** not affected. M01.02 names the boards and the project.

**Verification.** Checks ran on the working tree of this change, based on `8699d14`. They used local
Python 3.13, pandoc and the pre-installed Chromium.

| Check | Method | Result | Reviewer |
|---|---|---|---|
| Whitespace | `git diff --check` | PASS | Self |
| Links and anchors in changed files | Scripted check of relative targets and heading anchors | PASS, 0 broken | Self |
| Privacy | Search for currency symbols, organisation and person names, emails and URLs | PASS | Self |
| Worked example | Recomputed every figure from the formulas in a script | PASS | Self |
| One-page brief | pandoc to HTML, then Chromium print at A4 with 11 pt body and 15 mm margins; pages counted with `pdfinfo` | PASS, 1 page. pandoc's default 12 pt DOCX style gives 2 pages | Self |
| Content against the M01.01 instructions | Two independent Claude reviewers with separate lenses: compliance and economics, technical claims | 1 blocker, 10 major and 10 minor findings, all applied | Automated, not the product lead |
| Product-lead review | Not yet requested | NOT RUN | Product lead |
| Rust workspace checks | Not applicable: no Rust source changed | NOT RUN locally | CI |

**CI.** The `fmt • clippy • test • doc` job fails on `main` from `2624b59` onwards, for a reason
unrelated to M01. The runner now uses Python 3.14, and the pinned `lz4==4.4.4` cannot be imported
there, so the A06 fixture step fails. This branch fixes it (PR #36), as the user requested. The fixture venv
alone now uses Python 3.13 through `actions/setup-python` with `update-environment: false`, and the
other steps keep the runner's `python3`. Locally on 3.13 the following pass:

- `generate.py --check`, byte for byte.
- `neuradix-record`, 80 tests.
- `memory.py`.
- `verify_export.py`.

(Resolved: PR #36 merged this fix as `41bc653` on 15 December 2026, and main CI 49534770143
passed; recorded in M02.01.)

**Missing evidence:**

- Customer interest and a baseline from real records: the product owner supplies these.
- Access to the named rig and boards: the product owner supplies this.

To rerun:

1. Screen candidates and hold interviews using the guide.
2. Fill the baseline privately, with an evidence reference and confidence for each figure.
3. Run M01.03 to reconcile the brief and record the decision.

The brief stays provisional until then.

## M01.02 · Specify one measurable reference system

Recorded 15 December 2026 on the same branch as M01.01 (PR #36), with `main` at `8699d14`.

**Delivered** (documentation only; runtime behaviour unchanged): the
[reference system and trial specification](../product/M01-Reference-System-Specification.md). It
proposes a guarded benchtop conveyor with these parts:

- An Uno R3 that observes passage times.
- An RP2040 board for local conveyor control. The Raspberry Pi Pico is proposed, pending selection.
- Linux Edge for coordination.
- A belt-contact encoder as the independent motion reference, read by the RP2040 and checked
  against belt marks, with a separate reference recorder as ground truth.

It also covers:

- The difference between event time, receipt time, command decision, driver response and actual
  motion. Beam crossing is separated from sensor output, and controller output from driver output.
- Board identities to record, geometry, sensors, the electrical interface and permitted outputs.
- The safe state:
  - It holds while the RP2040 is unpowered, in reset or in its bootloader.
  - A watchdog bounds a firmware stall.
  - Restart after any latch needs a local start input, never an Edge message. The start counts
    only while the stop chain is closed and the motor supply is present.
- The trusted boundary, by owning work package, and a separate maintenance mode for flashing,
  debugging and store provisioning.
- Ownership, access and 20 unresolved decisions.
- The RI-01 machine, robot or cell, owner and adapter-cost questions.

**Scenario trace.** The specification traces normal transit, a delayed report and real belt slip
through every measurement, using illustrative values that are not an envelope. Every traced value
is one the specified rig can measure, or is marked with the extra relation it needs. For each
reduced configuration it states the missing measurement:

- Without a belt-contact encoder, belt slip and part slip cannot be separated.
- Without a belt-mark check, a slipping measuring wheel looks like belt slip.
- Without S3, part slip and late detection cannot be separated.
- With receipt times in place of event times, a delayed report and late detection at S2 cannot be
  separated.

**Left unapproved:**

- Response limits, repeat counts, calibration and the operating envelope.
- The safe-state response time, the stopping time, the watchdog timeout, the gate slew rate and the
  maximum report wait.
- The hardware stop chain, the local start input, restart prevention and the guard design.
- The trial fault-creation methods.

No trial can pass against an unfilled threshold. No Manufacturing driver or adapter was started.

**Checks traced** (none of these traces is acceptance evidence):

- **ACC-01:** no cloud, AI, ROS or Gazebo dependency.
- **ACC-02:** named boards, identities to record and binary64-free channels in supported contract
  types. The 128-bit A04 fields still need an AVR representation.
- **ACC-05:** command validity under the integrated A04 rules, the safe state, and the T7 trials
  with every ACC-05 command fault, device reboot and timer rollover. Out-of-range duty is clamped,
  as the integrated gate does. RP2040 rollover needs an approved test hook.
- **ACC-06:** the physical behaviour the virtual counterpart must model.
- **ACC-10:** the configuration that Studio and the CLI will later edit and inspect, and the
  maintenance mode they will use to flash.
- **ACC-16:** no claim of support for any board, rig or adapter.

**Verification.** The final checks ran on the working tree based on `9862b53`.

| Check | Method | Result | Reviewer |
|---|---|---|---|
| Whitespace | `git diff --check` | PASS | Self |
| Links and anchors | Scripted check of relative targets and heading anchors | PASS, 0 broken | Self |
| Privacy | Search for currency symbols, organisation and person names, emails and URLs | PASS | Self |
| Scenario trace arithmetic | Recomputed, in a script, the 27 numeric cells of the section 7 trace, the 2 absolute delays, the timer wrap and the drift example | PASS, 31 values | Self |
| Recorder channel count | Counted the inputs listed in section 2 | PASS, 21 | Self |
| Review round 1 of `4b0b141` | Two lenses: compliance and measurement; safety, authority and claims | 39 findings: 1 blocker, 24 major, 14 minor. Applied in `2c34312`. The blocker was an unexpected restart after a stop-chain reset. | Automated, not the owner |
| Review round 2 of `2c34312` | Fix confirmation of round 1, and a fresh regression pass checked against the integrated gate code | Round 1: 31 resolved, 8 partial. New: 1 blocker, 11 major, 17 minor, some overlapping. Applied in `0f00f15`. The blocker was a restart after an RP2040 reboot, because a RAM latch does not survive it. | Automated, not the owner |
| Review round 3 of `0f00f15` | Fix confirmation of round 2, by a safety and authority lens and a measurement and record lens | Round 2: 29 resolved, 7 partial, 1 unresolved. New: 7 major, 13 minor. Two majors, one from each lens, were this record: the round-2 rows had overwritten the M01.01 table, which is now restored from `2c34312`. The safety majors were a start accepted with the stop chain open, a motor-supply loss outside the chain, and a watchdog paused by a debugger. Applied in `9862b53`. | Automated, not the owner |
| Review round 4 of `9862b53` | Bounded fix confirmation of round 3, reporting only blocker and major findings | Round 3: 21 resolved, 7 partial. M01.01 record confirmed identical to `2c34312`. New: 2 major (Uno cases placed under T8, and safe-state entries on idle ticks and latches not logged). Applied in this revision, with the 7 partials. Not re-reviewed: the owners' review is the next check. | Automated, not the owner |
| Product-lead review | Not yet requested | NOT RUN | Product lead |
| Owner approval of the specification | Not yet requested | NOT RUN | Product owner, platform lead, test/control owner and safety approver |

**Missing evidence:**

- The owners' selection of the reference application.
- Named owners for each role in section 10.
- Approved limits, envelope, calibration, repeat counts and maximum report wait.
- An approved hardware stop chain, motor-supply-loss handling, local start input and restart
  prevention, with the safe state, stopping time, watchdog and procedure.
- Both board generation stores provisioned with a registry-issued epoch; no registry exists yet.
- Board revisions and component identities from section 3, recorded at bring-up.
- Rig and board access.

To rerun, the owners answer the unresolved decisions in section 11. M01.02 is then revised once,
and the answers are recorded in M01.03.

**Follow-up outside this step:** nine documents still call the WP-A02.5 reference gateway
proposed and not merged, although PR #34 merged it. Reconcile them separately (done in M02.01):

- `docs/Neuradix_Capability_Status.md`
- `docs/README.md`
- `docs/Neuradix_Embedded_Profile_Implementation_Plan_v0.2.md`
- `docs/Neuradix_Implementation_Plan_v0.4.md`
- `README.md`
- `docs/implementation/WP-A02-Reference-Gateway.md`
- `docs/implementation/Gate-A-Embedded-Wire-and-ABI.md`
- `docs/implementation/WP-A02-Compact-Channel-Binding.md`
- `docs/implementation/WP-A02-Legacy-Recording-Migration.md`

## M01.03 · Review the opportunity and start the evidence register

Recorded 15 December 2026 on the same branch (PR #36), with `main` at `8699d14`.

**Delivered** (documentation only; runtime behaviour unchanged): the
[M01 decision record and evidence register](../product/M01-Decision-Record.md). Its sections are
the decision and its revision rule, the reconciliation, the missing inputs, the evidence register,
actual capacity, external dependencies, the proposed A-package owners and reviewers, the open
decisions, the next experiment and independent work. The missing inputs replace the open-inputs
table that M01.01 started here. The [brief](../product/M01-Design-Partner-Brief.md) status line now
links the record.

**State:** decision pending, offer provisional, M01 open.

**Checks traced:** ACC-16 only. No other traced check is affected.

**Verification.** Checks ran on the working tree based on `83d16d1`.

| Check | Method | Result | Reviewer |
|---|---|---|---|
| Whitespace | `git diff --check` | PASS | Self |
| Links and anchors | Scripted check of relative targets and heading anchors | PASS, 0 broken | Self |
| Privacy | Search for currency symbols, organisation and person names, emails and URLs other than this repository's | PASS | Self |
| Package table | Script: owner roles match the plan, M02 steps match the guide, no package has its owner as reviewer, each consumer or supplier relation matches the plan's dependencies, and the reviewer owns a named consumer or supplier | PASS, 8 of 8. Negative tests confirmed it rejects a wrong relation or owner; it caught a wrong A02 relation during drafting. | Self |
| Inputs coverage | Script: every M01 decision input and every M01.03 evidence class maps to an MI row | PASS, 9 rows (MI-7 has two parts) | Self |
| Content against M01.03, review of `83d16d1` | Two automated Claude reviewers with separate lenses: compliance with M01.03 and the working rules; factual accuracy against the repository | 24 findings: 10 major, 14 minor, no blocker. Applied in `8c3eecb`. The majors covered the revision rule, the operator and budget-holder inputs, the session-capacity claim, the private-evidence format, the missing first step (MI-1), the retained A-package work and the reviewer rationale, now based on the plan's dependencies. | Automated, not the product lead |
| Confirmation of the 24 fixes in `8c3eecb` | One automated Claude reviewer; verdict per finding, and new blocker or major findings only | 22 resolved, 2 partial. New: 5 major, no blocker. A single buyer's finding could rewrite the decision; owner decisions could not confirm an input; Proceed waited for the rig and skipped the milestone review; three reviewer relations overstated the plan; the fee basis had no supplier. All applied in this revision, which was not re-reviewed. | Automated, not the product lead |
| Product-lead and product-owner review | Not yet requested | NOT RUN | Product lead, product owner |

**Missing evidence:** MI-1 to MI-8 in the decision record. To rerun, company management names the
product owner (MI-1). The product owner then confirms the other inputs, supplied as section 3 of the
record lists, runs discovery round 1 and sets the fee basis privately. Section 1 of the record says
what each arrival changes.

## M02.01 · WP-A01 · Reconcile what actually merged

Recorded 15 December 2026 on branch `claude/modest-clarke-leqhcd` (PR #37), restarted from
`main` at `41bc653` after PR #36 merged. No pull request was open at the start. M01 stays open.

**Delivered:**

- [WP-A01 merged-state inventory](WP-A01-Merged-State-Inventory.md): 33 active claims, each with
  its merge commit, paths, example, cargo test targets, evidence document, post-merge `main` CI
  run and evidence class. It also holds the merged-PR ledger, the six development increments, the
  workspace counts, and the pending items that no row establishes.
- `tools/ci/check_claim_inventory.py` and the CI job *Merged-state claim inventory*. The job checks
  every row against the repository with the full history, including that each row names the source
  files under its paths whose unit tests or `compile_fail` doctests have no target name, following
  the files each pulls in. A self-test requires 30 mutations to be rejected, each for its own
  reason, and 31 source cases to be classified as expected.
- `crates/testkit/tests/architecture.rs`: the dependency-boundary test walked a hand-written list
  that omitted `neuradix-gateway`, so the existing check no longer fully applied, and its line
  parser missed some manifest forms. It now takes the packages and their normal dependencies from
  `cargo metadata`, and a dependency is internal when it names any workspace package. Every
  workspace package under `crates/`, at any depth, needs a rule. Each of these fails: a manifest
  under `crates/` outside the workspace, a symbolic link under `crates/`, a workspace package
  outside `crates/` and `examples/`, a local path package in `Cargo.lock` that is not a workspace
  member, whatever brings it in, and a rule that names a missing package. A throwaway workspace
  test requires each dependency form, a nested member, a member without the `neuradix-` prefix and
  an excluded path dependency to be read or reported. Dev and build dependencies, the dependencies
  of example packages, and dependencies through registry or git packages are not checked against
  the rules. The inventory row `BASE.TESTKIT` describes the test as it is at `41bc653`.
- Reconciled current claims in `README.md`, `docs/README.md`, Capability Status, Plan v0.4, the
  embedded plan, the CLI specification and the four WP-A02 and Gate A notes. The nine documents
  listed under M01.02 no longer call WP-A02.5 proposed. Dated history was kept and, where needed,
  pinned to its revision. One sentence in the M01 reference-system specification stated what
  this step changed, so it now says what happened; it changes no M01 decision. The M01 decision
  record is unchanged, as its rule for later runs requires.

Runtime behaviour is unchanged: the only Rust change is to a test.

**Checks traced:** ACC-16, through WP-A01 (a maintainer can map each claim to a commit, example
and test result). No other traced check is affected.

**Verification.** Checks ran on the working tree based on `41bc653`, on Linux with Rust 1.94.1
and Python 3.13, and were run again after each round of review fixes. The inventory check also ran
under Python 3.12, which the CI job uses.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #36 | Actions API, run 49534770143 on `41bc653` | All jobs pass | PASS, all four jobs | Self |
| Workspace manifest | `cargo metadata --locked --no-deps --format-version 1` | 17 crates, 4 runnable examples, 1 harness, as at `af4e59f` | PASS, exit 0; 22 packages, 17, 4 and 1; members unchanged since `af4e59f` | Self |
| Gateway example | `cargo run --locked -p neuradix-gateway --example reference_gateway` | Exit 0; telemetry only, simulated producer | PASS, exit 0; banner `host simulation: no board, no link session`; 5 delivered, 8 rejected; `result: all outcomes as expected` | Self |
| Gateway refusal and tests | The same example with `foreign-manifest.json`; `cargo test --locked -p neuradix-gateway` | Exit 2; tests pass | PASS, exit 2; 24 passed | Self |
| Inventory check | `python3 tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md --self-test` | PASS, every mutation rejected for its reason | PASS: 33 rows, 139 paths, 27 examples, 88 tests, 33 merge commits (24 distinct), 44 unnamed-evidence sources (31 distinct); 30 of 30 mutations rejected, including a merge into another branch, an indented row, an empty Tests cell and a row that omits a source of unnamed evidence; 31 of 31 source cases classified as expected | Self |
| Inventory check, shallow clone | The same check in a `--depth 1` clone | FAIL, not skip | FAIL as expected, exit 1: each row's commit (24 distinct) reported as not in this clone, and the self-test not run | Self |
| Cited CI runs | Actions API for every run that the inventory and the changed lines cite | Each exists, ran on the revision the text names, and passed unless the text names it as failed | PASS, 33 runs: 25 passing push runs on `main` for their merge commits; 5 passing runs on reviewed heads, which the text names as such; and the 3 failed `main` push runs 36524973547, 49403994274 and 49405377585, which the inventory names as failures | Self |
| PR ledger | GitHub API for PRs #1 to #36, with `git log --first-parent` | Every merge commit matches | PASS; PR #6 merged into the development branch and reached `main` through PR #7 | Self |
| Whitespace | `git diff --check` | No output | PASS | Self |
| Links and anchors | Scripted check of relative targets and heading anchors in every tracked Markdown file | No new broken link | PASS for every touched file. 32 broken links already exist in the superseded Plan v0.1 and Specification v0.4 and v0.5 (missing figures); the count is the same before and after. | Self |
| Privacy | Search of the diff for currency symbols, emails, names and URLs other than this repository's | None | PASS | Self |
| Dependency-boundary test | `cargo test --locked -p neuradix-testkit --test architecture`, then 30 scripted mutations in an exported copy of the tree | 8 pass; each mutation fails for its reason | PASS: 8 passed; 30 of 30 mutations rejected for their reason. A forbidden gateway dependency was caught in ten manifest forms: `[dependencies]`, a target-specific table, a target-specific dotted table, a header comment, a quoted key, a quoted dotted table, a dotted key in a target table, a renamed dependency, an optional dependency and a renamed workspace dependency. Also caught: a nested member with no rule, and with a rule but a forbidden dependency; symbolic-link members with a hidden name and named `target`; excluded path-dependency shims in a hidden directory, under `crates/target` and outside `crates/`; a `[patch]` entry pointing at an excluded local package; excluded shims brought in as a dev dependency and by an example package; a member without the `neuradix-` prefix; a package under `examples/` standing between two crates; a decoy package reusing an allowed crate's name; a member outside `crates/` and `examples/`; a new member with no rule; a manifest under `crates/` outside the workspace; the gateway's rule removed; a rule for a missing package; a rule allowing a missing package; and a duplicate rule. As a control, the previous version of the test rejected 25 of the 30; the two before it rejected 18 and 10 of the first 25 | Self |
| Rust formatting and Clippy | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings` | Clean | PASS, both exit 0 | Self |
| Workspace tests and docs | Run by the pull request's CI | Pass | See PR #37 CI | CI |
| Content review of `be27b28` | Automated Claude reviewers with four lenses (base rows, A rows, reconciled text, checker and CI), each followed by an adversarial verifier | No blocker | 44 findings: 14 major, 30 minor, no blocker; none refuted, 10 corrected by the verifiers. All except the toolchain-install step, a follow-up below, were applied in the next revision; the confirmation row records three that were only partly resolved. Among the majors: the generated C++/Rust exchange was wrongly classed independently interoperable; the architecture test missed the gateway; record commands were said to verify integrity; `doctor` and `contract inspect` have no test; transport-api was said to have only doctests; the ignored AVR tests were said to run in `build-test`; the class qualifiers were undefined; evidence outside named targets was unrecorded; and the checker skipped indented rows, empty cells, side-branch merges and unclassified packages. The decision-record edit broke its rule for later runs and was reverted. | Automated, not the Platform lead |
| Confirmation of the review fixes | Two automated Claude verifiers re-checked each of the 44 findings against the fixed revision and looked for new blocker or major defects | Every finding resolved; no new blocker or major | Not met at first: 40 resolved, 3 partial and 1 deferred as planned (the toolchain-install step). The partial ones were the `BASE.TESTKIT` wording, the MCAP qualifiers on `BASE.REC`, and the statement about unnamed evidence. 5 new major findings, 4 distinct, no blocker: the layering test still walked a hand-written list, so a crate left out of it escaped; row `BASE.TESTKIT` claimed the unmerged test change; the method's statement about unnamed evidence was still false for most rows; and this table's cited-run count, its "all applied" and its list of majors were stale. All were applied in the next revision, and the check now enforces the unnamed-evidence statement. | Automated, not the Platform lead |
| Second confirmation | Two automated Claude verifiers re-checked the round-two fixes and looked for new blocker or major defects | Every item resolved; no new blocker or major | Not met at first: 8 of the 9 items in scope resolved, and the ninth, the toolchain-install step, was still deferred as planned. 3 new major reports, 2 distinct, no blocker. Packages nested under `crates/` were never scanned. The line parser missed target-specific dotted tables, which the record said were read, and also header comments, quoted keys and renamed dependencies. Both were fixed in the next revision by reading `cargo metadata`, and the mutation row above covers each one. Most minor notes were applied with them: the profile condition and an untested export path on `BASE.REC`, a narrower unnamed-evidence rule, the shallow-clone traceback, and wording in this table. The next row records the rest. | Automated, not the Platform lead |
| Third confirmation | Two automated Claude verifiers re-checked the second round of fixes and tried further escape routes in exported copies | Every item resolved; no new blocker or major | Not met at first: 10 of the 11 items in scope resolved; the doctest patterns were partly resolved. 3 new major findings, no blocker. A member reached through a symbolic link with a hidden or `target` name escaped the dependency test. A path dependency on an excluded or outside package, or on a decoy reusing an allowed name, carried a forbidden dependency past it. `compile_fail` doctests in block comments, `#[doc]` attributes or tilde fences escaped the inventory check. All were fixed in the next revision. The test then refused symbolic links, checked every normal path dependency of a crate and every package's location, and covered optional and inherited-alias dependencies. The check then found fences in any comment or attribute form and scanned files pulled in, one level deep, by `#[path]` or a literal `doc = include_str!`. The minor notes were applied too: the distinct-commit count, the exact `BASE.REC` profile condition, and wording in this table. | Automated, not the Platform lead |
| Fourth confirmation | Two automated Claude verifiers checked each claim of the third round of fixes against the code and tried escape routes outside the stated limits; each finding was then reproduced in a fresh copy | Every claim true; no new blocker or major | Not met at first: the counts and both mutation controls reproduced, but 13 of 14 reports were confirmed and 1 refuted, giving 10 distinct findings, 3 major and 7 minor, and no blocker. Majors: the dependency test treated only `neuradix-` names as internal; an excluded local package reached through `[patch]` carried a forbidden dependency past it, although the record said no excluded package could stand in between; and the check missed `cfg_attr(doctest, doc = include_str!(...))` and a path built with `concat!`. Minors: files pulled in two levels deep, `include!`, a `cfg` that rustfmt splits across lines, `#[cfg_attr(test, test)]` and an aliased `test` attribute escaped the check; a package under `examples/` could stand between two crates; and two sentences overstated what was checked. All were fixed in the next revision. The test identified internal dependencies by workspace package name and refused any local package in `Cargo.lock` outside the workspace. The check followed pulled-in files to any depth, counted what it could not resolve and read attributes as tokens across lines. The self-test's source cases and the mutation row above cover each route | Automated, not the Platform lead |
| Fifth confirmation | Two automated Claude verifiers checked the fourth round of fixes as before. Under a severity rule fixed beforehand, an escape is major only if an ordinary contributor could plausibly write it | Every claim true; no new blocker or major | Not met at first: every count, both mutation controls and the scan of every tracked Rust file held, with no crash. 11 reports, all reproduced: 3 major and 8 minor, no blocker. Majors: a `mod` with alternative `cfg_attr(…, path = …)` attributes was followed only through the nearest one, and its default file not at all when every alternative was conditional; and the source cases never used four of the five named test attributes, although the record said they covered each form. Fixed in this revision, with a case for each. Minors fixed too: a test path with a leading `::`, a regression; a false failure for a `#[path]`-loaded file that a row names; and the wording of the `cfg` rule. Four contrived routes are now stated limits and a follow-up below: a module declared through a macro, a renamed `include!`, `test` renamed in another file, and a workspace member nested in another package's `tests/` directory | Automated, not the Platform lead |
| Independent Platform-lead review | Not yet requested | n/a | NOT RUN | Platform lead |

**Missing evidence:** an independent Platform-lead review of the inventory rows and the
reconciled text. To rerun, check out the branch with its full history and run the commands above.

**Follow-ups outside this step**, found by the audit but not in M02.01's named documents:

- Stale current claims in other evidence documents: the WP-A04.1 to A04.4, A05, A06 and A08
  notes under `docs/implementation/`, eight RFCs under `docs/rfcs/` and the Manufacturing note.
  The WP-A04.4 note, for example, still lists A02 transport binding as remaining work. Done in
  M02.01a.
- No automated test covers `neuradix doctor` or `neuradix contract inspect` (row `BASE.CLI`).
- The CI jobs install the pinned toolchain through `rustup show`, which rustup has deprecated for
  installing; `rustup toolchain install` is the replacement. The new job follows the existing
  pattern.
- `rust-toolchain.toml` cites `docs/decisions/ADR-0001-toolchain-pin.md`; the file is
  `ADR-0001-toolchain-and-edition.md`. Done in PR #38 (`f7715a5`).
- The `crates/cli/src/exit.rs` doc comment says the CLI uses exit codes 0 to 3; `channel` and
  `record migrate` return 4, and `graph validate` documents 10. Done in PR #38 (`f7715a5`).
- 32 missing figure and document links in the superseded Plan v0.1 and Specification v0.4 and
  v0.5.
- The inventory check's stated limits could be narrowed further: a module declared through a
  macro, a renamed `include!` or `include_str!`, `test` renamed in another file, and a workspace
  member nested in another package's `tests/`, `examples/` or `benches/` directory are not
  recognised. Each needs deliberate effort to write.

## M02.01a · WP-A01 · Reconcile stale current claims in evidence notes and RFCs

Recorded 15 December 2026 on branch `claude/cool-edison-gxwoxs` (PR #39). The branch is stacked
on the M02.01 branch (PR #37), because the merged-state inventory it relies on exists only there.
It started from `be27b28`; the M02.01 review-fix commits up to `3f4f063` were later merged in,
and the checks below were rerun. `main` was still at `41bc653`. This step takes the first
M02.01 follow-up. M02.01 and M01 stay open.

**Delivered.** Each item from the M02.01 audit was checked against the code, `git log
--first-parent` on `main` and the GitHub pull-request API before it was changed. All 19 were still
stale, and every one is corrected. A sentence pinned to a date, PR or revision was kept and, where
needed, pinned more precisely. Present-tense status that is now wrong was corrected. Each
correction names the PR and merge commit that changed the state.

| Document | What was stale | Correction |
|---|---|---|
| WP-A04.1 note | PR #8 "tracks integration"; freshness, sequence, deadline, slew and reboot items listed as open | Records the merge as `b4aae739`, after checking that `9b9d2b2` to `5f7b7bd` changed docs only and that `5f7b7bd` and `b4aae73` have identical trees. The open list is pinned to A04.1, then A04.2 (PR #9), A04.3 (PR #10) and A04.4 (PR #24) are recorded. The rig response and the board store remain open. |
| WP-A04.2 note | Slew alignment "reserved for" and "must" be done by A04.3; durable allocation unqualified | A04.3 merged in PR #10; host durable allocation merged in A04.4; the board store remains |
| WP-A04.3 note | "Durable startup" missing | A board store is missing; host reservation is in A04.4 |
| WP-A04.4 note | A02 binding, collisions and the migration fixture listed as remaining and as the next task | The list and the next task are pinned to PR #24. WP-A02.1 to A02.5 (PRs #26, #27 and #31 to #34) are recorded, and the A01 inventory from M02.01. RFC-0024 and WP-B06 remain open. |
| WP-A05 I/O note | "Durable startup" unavailable | A board store is unavailable; host startup is in A04.4 |
| WP-A05 heartbeat note | Resource-limit enforcement remains | Per-process limits merged in PR #13; aggregate, GPU and deployment work remain |
| WP-A06 import note | Buffered writer current; streaming writer and corrected summaries pending | PR #15 replaced the buffered writer (`McapWriter` now wraps `McapStreamWriter`) |
| WP-A06 writer note | "Pending integration"; WP-A07 needs a runner | Integrated as `3e47e7f`; PR #16 added the runner; `replay run` still does not re-execute the program |
| WP-A08 delayed-feedback note | Embedded enforcement separate; A01 inventory open | PR #22 added embedded enforcement (compiler-checked only); A01's optional-tool audit remains |
| WP-A08 embedded note | A01 and A02 items listed as remaining | The list is pinned to PR #22; a dated note records PRs #26 to #34 and the A01 inventory |
| RFC-0003 | A cross-crate clock-domain sync test claimed; none existed | The test was added (below); the RFC names it. The same claim in the doc comments of `crates/time/src/domain.rs` and `crates/contracts/src/model.rs` is now true. |
| RFC-0005 | FDIR future; dependencies `contracts`, `frames`; embedded binding open | Single-component FDIR exists (`neuradix_safety::fdir`, RFC-0017). The dependencies are `time`, `runtime` and `command-core`, and there is no `frames` crate. PR #22 added the embedded binding. |
| RFC-0013 | `graph`, `record`, `replay`, `explain` reserved | The original sentence is pinned; the implemented commands are listed; `run`, `sim` and `embedded` stay reserved |
| RFC-0014 | Header pinned to PR #7; legacy migration open | A reconciliation date is added to the header without changing its status. Migration is recorded (PRs #31 and #32), and so is the telemetry-only gateway (PR #34). WP-B06 remains open. |
| RFC-0015 | MCAP "is intended" | The MCAP backend (`d653866`), import (PR #14) and streaming writer (PR #15) are recorded |
| RFC-0018 | Resource limits "on a branch" | Merged in PR #13 (`741b5bc`) |
| RFC-0019 | `deployment_identity` listed | Removed by PR #17; the `GraphReport` accessors are named |
| RFC-0022 | "No canonical wire codec yet" | Pinned to the time of writing; scalar v2 now exists, and there is still no general payload encoding |
| Manufacturing note | Current evidence stops at PR #20 | A dated update records PRs #22, #24, #26 to #36 and RI-01 still open, with no hardware, session, Studio or adapter claim |

**Test added.** `crates/testkit/tests/clock_domains.rs` has 4 tests. They check that
`neuradix_time::ClockDomain::ALL` equals `neuradix_contracts::ClockDomainRef::ALL`, and that every
variant is listed once with the same spelling. Both parsers must accept every listed spelling and
reject the same reserved spellings and near misses. Exhaustive matches stop a new variant in either
enum from compiling until the test lists it. Runtime behaviour is unchanged.

No RFC decision status was changed and no RFC was approved. No claim of hardware, WP-B06 link
sessions, graphical Studio or Gazebo-independent simulation was added. No names, prices or
customer information were added.

**Checks traced:** ACC-16, through WP-A01: a maintainer reading an evidence note or RFC sees
the same merged state as the inventory. No other traced check is affected.

**Verification.** Checks ran on Linux with Rust 1.94.1, g++ 13.3.0 and Python 3.13, first on the
working tree based on `be27b28` and again after merging `3f4f063`, except where a row says
otherwise.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| Items still stale on `main` | Read each cited line; `git log --first-parent origin/main`; pull-request API for PRs #8 to #37 | Each stale, or shown to be correct | All 19 still stale at `41bc653`; `main` had not moved | Self |
| Merge hashes in the changed text | Every `PR #N` and short hash pair in the diff compared with `git log --first-parent` | All match | PASS: every pair in the diff matches its merge on `main` | Self |
| Code facts behind the corrections | CLI tree in `crates/cli/src/cli.rs`; `neuradix-safety` dependencies; graph exports; MCAP writer modules; FDIR module | Matches the corrected text | PASS | Self |
| New test | `cargo test --locked -p neuradix-testkit --test clock_domains` | 4 pass | PASS, 4 passed | Self |
| New test rejects drift | Temporarily removed `replay` from the contracts `ALL`, then renamed the time parser's `replay`; both reverted | Fails each time | FAIL as intended: 2 of 4, then 1 of 4; sources restored and confirmed clean with `git diff` | Self |
| Formatting and lint | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings` with `RUSTFLAGS="-D warnings"` | Pass | PASS | Self |
| Workspace tests | `cargo test --locked --workspace` with `RUSTFLAGS="-D warnings"` | Pass | FAIL locally on the `be27b28` base, for a reason outside this change; see the note below the table. After the merge, `cargo test --locked -p neuradix-testkit` passed (`architecture` 8, `clock_domains` 4, unit tests 5). CI runs the full suite unprivileged. | Self |
| Docs | `cargo doc --locked --workspace --no-deps` | Pass | PASS | Self |
| Inventory check | `python3 tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md --self-test` | PASS | PASS after the merge: 33 rows, 139 paths, 27 examples, 88 tests, 33 merge commits (24 distinct), 44 unnamed-evidence sources (31 distinct); 30 of 30 mutations rejected; 23 of 23 source cases classified as expected | Self |
| Relative links and anchors | Scripted check of every tracked Markdown file, before and after | No new broken link | PASS: 0 broken in the 20 changed Markdown files. The same 32 links as M02.01 are broken in the superseded Plan v0.1 and Specification v0.4 and v0.5, before and after. | Self |
| GitHub links added | Pull-request and commit API for each added URL | Each resolves to the named merge | PASS: PRs #22, #24, #35 and #36, and commit `b4aae73` | Self |
| Whitespace | `git diff --check` | No output | PASS | Self |
| Privacy | Search of the added lines for currency symbols, emails, person and organisation names, and URLs other than this repository's | None | PASS | Self |
| AVR, MCU and release reservation jobs | Not run locally: no code they build changed | n/a | NOT RUN; CI runs them on the pull request | n/a |
| Independent Platform-lead review | Not yet requested | n/a | NOT RUN | Platform lead |

*Workspace tests.* This container runs only as root, and the trusted Python launcher refuses
root. Under root, `cargo test --locked --workspace --no-fail-fast` gave 559 passed, 5 ignored and
54 failed. All 54 failures are in four `neuradix-python` suites (`bounded`, `heartbeat`,
`resources` and `worker`). Each traces to `ResourceSetup { stage: Privileges }`; in
`handshake_failures` that error appears as the wrong failure cause. The new
`clock_domains` suite passed 4 of 4. The same four test binaries were then run as `nobody`, and
60 of 61 tests passed. The one failure, `privileged_launcher_rejected`, needs passwordless `sudo`
from an unprivileged user, which is not available here. Run directly as root, the launcher printed
the rejection that test expects: `limitError` at stage `privs`, exit 125. No `neuradix-python`
source changed.

**Missing evidence:** an independent Platform-lead review of the corrected text and the new test.
PR #39 merged into the M02.01 branch as `77f0f39`, and that branch merged to `main` in PR #37 as
`7d360d0`. To rerun, check out `main` with its full history and run the commands above.

**Still open from the M02.01 follow-ups:**

- no automated test for `neuradix doctor` or `neuradix contract inspect`;
- the deprecated `rustup show` toolchain install in CI;
- the inventory check's stated limits;
- the 32 superseded figure links.

The ADR path in `rust-toolchain.toml` and the exit-code doc comment in `crates/cli/src/exit.rs`
were fixed in PR #38, merged to `main` as `f7715a5`.

## M02.02 · WP-A01 · Make unavailable checks visible

Recorded 15 December 2026 on branch `claude/modest-clarke-leqhcd`, restarted from `main` at
`7d360d0` after PR #37 merged. No pull request was open at the start. M01 stays open.

**Audit.** Three automated Claude auditors each took one area: the Rust test helpers and
examples; the CI workflow and `tools/ci/mcu_actuator.sh`; and the Python SDK and recording
scripts. Each candidate case was run with its tool removed from `PATH` or replaced by a failing
stand-in; nothing was uninstalled. An adversarial verifier then checked each reported gap. There
were 7 reports and 5 distinct gaps:

- confirmed by all three areas: the `neuradix-python:worker` suite passed when `python3` was
  missing or failed (fixed in this step);
- confirmed: a partial `llvm-nm` failure in the MCU allocator scan reads as a pass (M02.02b);
- confirmed: the recording scripts' bare `assert` checks are removed under `python -O` or
  `PYTHONOPTIMIZE` (M02.02c);
- refuted as missing-tool paths: an empty `unittest` discovery, which needs the tests removed,
  and an unchecked memory workload, which needs the measured binary replaced.

Every other tool use in scope fails when its tool is missing. This was an automated audit, not
the independent review. Verification for this step found one more gap, outside the audit's
missing-tool scope. Since PR #37 merged the M02.01 branch into `main`, the inventory check's
self-test has dropped one of its mutations without failing (M02.02a). PR #37's own pull-request
run showed the drop before that PR was merged. It went unnoticed because the self-test still
passed.

**Delivered:**

- `crates/python/tests/worker.rs`: the four tests each returned early with a pass when
  `python3 --version` could not run or failed. Under libtest's default output capture the skip
  message was hidden, so a run reported `4 passed`. The rest of the package fails in that case,
  and CI's tool step runs first, so CI could not reach the skip; a developer's run of this target
  could. Each test now calls `require_python3()`, which fails the test and says whether the
  interpreter could not be run or `--version` failed. The module comment no longer promises a
  skip. The inventory rows that cite this target, `BASE.PY` and `A05.1`, need no change.
- [Required tools and unavailable checks](WP-A01-Tool-Prerequisites.md) defines what a
  development run and a required release check do when a tool is missing, for Rust, Python,
  C++, AVR, the MCU cross-builds and the independent recording tools. It accounts for the five
  ignored tests and names the three follow-ups.
- Reconciled current claims in `README.md`, Capability Status and the WP-A01 row of the Gate A
  note.
- Corrected the integration status of M02.01, M02.01a and PR #38 in this record.

Runtime behaviour is unchanged: the only Rust change is to a test.

**Checks traced:** ACC-16, through WP-A01 (Python, C++ and board checks report executed, failed
or unavailable; required release checks cannot silently skip). No other traced check is
affected.

**Verification.** Checks ran on the working tree based on `7d360d0`, on Linux with Rust 1.94.1,
`RUSTFLAGS="-D warnings"` as in CI, Python 3.13.18 and g++ 13.3.0. The container runs as root.
The `neuradix-python` binaries were therefore run as `nobody` or, for the privilege-rejection
test, as an unprivileged local user with passwordless `sudo`, as on the CI runner.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #37 | Actions API, run 49580941568 on `7d360d0` | All jobs pass | PASS, all five jobs | Self |
| Gap reproduced before the fix | `worker` test binary as `nobody`: full `PATH`; `PATH=/usr/sbin`, with no `python3`; and a stand-in `python3` that exits 127 placed first on `PATH` | Pass, then fail, then fail | Gap confirmed: `4 passed`, exit 0, in all three cases, the last two in 0.00 s | Self |
| Working prerequisite after the fix | The same binary as `nobody` with full `PATH` | 4 pass | PASS, 4 passed, exit 0 | Self |
| Missing tool after the fix | As `nobody` with `PATH=/usr/sbin`; with the failing stand-in; and as root with `PATH=/usr/sbin` | Every test fails | FAIL as intended, exit 101 each time: 4 failed with `python3 is required but could not be run`; 4 failed with ``python3 is required but `python3 --version` failed (exit status: 127)``; 4 failed as root | Self |
| Other missing-tool cases | C++ `conformance` with no compiler on `PATH`; `avr` with `--ignored` and no `avr-g++` on this host; `python-worker` example and `generate.py --check` without `python3` or `mcap`; each also with the tool present, where it is installed here | Fail when missing; pass when present | PASS: missing gave 1 of 4 failed, 2 of 2 failed, exit 1 and exit 1; present gave 4 passed, example exit 0 and `generate.py --check` exit 0 in the pinned 3.13 environment. AVR present is shown by the *Arduino Uno codec ABI* job in run 49580941568. | Self |
| Ignored tests accounted once | `cargo test --locked --workspace -- --ignored --list`; search of the workflow for `--ignored` and `--include-ignored` | Five, each run by one job | PASS: the 2 `avr` tests and F6 to F8, run only by the *Arduino Uno codec ABI* and *Generation reservation fault campaign (release)* jobs; no other step names either option | Self |
| Privilege rejection retained | `resources` binary as the unprivileged user with passwordless `sudo`; the same as `nobody` | Passes in its controlled environment; fails outside it | PASS: 17 of 17 passed. As `nobody`, `privileged_launcher_rejected` failed because `sudo` needs a password, and the other 16 passed | Self |
| Python package | Every `neuradix-python` test binary as `nobody`; doctests | Pass, apart from the test above | PASS: unit 13, `worker` 4, `heartbeat` 17, `bounded` 23, `resources` 16 of 17 as above, `platform` 0, launcher 0; doctests 3 | Self |
| Workspace tests | `cargo test --locked --workspace --exclude neuradix-python --no-fail-fast` | Pass | PASS, exit 0; no failure; 5 ignored, the five above | Self |
| Python SDK suite | `python3 -B -m unittest discover -s python/tests -v` as `nobody` | Pass | PASS, 6 tests | Self |
| Formatting, Clippy and docs | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings`; `cargo doc --locked --workspace --no-deps` | Clean | PASS, each exit 0 | Self |
| Inventory check | `python3 tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md --self-test`, on this tree, on `7d360d0`, and in worktrees at `3f4f063` and `658a048` | PASS, every mutation rejected | PASS, exit 0, with the same output on this tree and on `7d360d0`: 33 rows, 139 paths, 27 examples, 88 tests, 33 merge commits (24 distinct), 44 unnamed-evidence sources (31 distinct); 29 of 29 mutations rejected; 31 of 31 source cases. At `658a048`, and at PR #37's head `77f0f39` (push run 49575293620), 30 of 30 were rejected. The missing case is *merge into another branch*. It has not been built since PR #37 merged the branch into `main`, where `77f0f39` is a second parent (M02.02a). PR #37's pull-request run 49575311996, on the merge with `main`, already printed 29 of 29. So did the *Merged-state claim inventory* job of run 49580941568 on `7d360d0`. | Self |
| Links, whitespace and privacy | Scripted check of relative links and anchors in the changed Markdown files; `git diff --check`; search of the added lines for currency symbols, emails, names and URLs other than this repository's | No new broken link; no output; none | PASS: 0 broken links or anchors in the 4 changed Markdown files and the new note; `git diff --check` silent; no match | Self |
| CI on `cb39bdd`, the first commit of this step | PR #40: push run 49587979325 and pull-request run 49588054852 | All jobs pass | PASS, 5 of 5 jobs in each run. The MCU and AVR jobs were not run locally, because no code they build changed. The `build-test` log shows the four `worker` tests passing in both the package step and the workspace step. | CI |
| Automated review of `cb39bdd` | Two automated Claude reviewers. One checked every added documentation statement against the repository, Git and CI. The other tried to make the fixed tests pass without a working `python3`, searched for other silent-pass paths, and checked the follow-up diagnoses. | No blocker or major | Not met at first: 10 reports, 9 distinct, 2 major and 7 minor, no blocker. Both reviewers found the test fix sound: no case they tried let a `worker` test pass without a working `python3`. Majors: M02.02a gave PR #39's merge as the trigger, not PR #37's merge into `main`; and the note said every job installs or checks its tools first, but the AVR job has no toolchain step and GNU time is not checked first. Minors: `memory.py` was placed in the pinned environment; a file count; an incomplete list of open M02.01 follow-ups; "every tool" and the `doctor` sentence overclaimed; closure statements omitted the independent review; "every check" in M02.02c; and the PR #6 wording in M02.02a. All were applied in this revision, which was not re-reviewed. The commit message of `cb39bdd` keeps the wrong trigger. | Automated, not the Platform lead |
| Independent Platform-lead review | Not yet requested | n/a | NOT RUN | Platform lead |

**Missing evidence:** an independent Platform-lead review of the fix and the behaviour table.
To rerun, check out the branch and run the commands above.

**Follow-ups under this step**, recorded in
[Required tools and unavailable checks](WP-A01-Tool-Prerequisites.md#follow-ups):

- **M02.02a · Inventory self-test mutation dropped:** build the *merge into another branch*
  mutation from a merge whose pull request a row names (PR #6's `e893bfe`), and fail the
  self-test when it cannot be built. Restores 30 of 30. Done in M02.02a.
- **M02.02b · MCU allocator scan:** capture the `llvm-nm -u` output before the allocator check
  in `tools/ci/mcu_actuator.sh`, so that a failing `llvm-nm` aborts instead of reading as a pass.
  Done in M02.02b.
- **M02.02c · Recording-tool checks under optimisation:** replace the bare `assert` checks in
  the three recording scripts with checks that exit non-zero under `python -O`.
  Done in M02.02c.

**Follow-ups outside this step:**

- `python/__pycache__/neuradix_worker.cpython-311.pyc` has been tracked since `426df56`, and
  `.gitignore` does not exclude `__pycache__`.
- The Python SDK suite runs on the runner's unpinned `python3` and asserts no test count. On
  Python 3.11 an empty discovery exits 0; Python 3.12 and later fail it.
- The WP-A04.4, A05, A06, A07 and A08 notes, the inventory's status line and Plan v0.4's WP-A01
  progress still describe the optional-tool audit as open or partial. Reconcile them when M02.02
  closes.

## M02.02a · WP-A01 · Inventory self-test mutation dropped

Recorded 15 December 2026 on branch `claude/modest-clarke-leqhcd`, restarted from `main` at
`96e9e79` after PR #40 merged. No pull request was open at the start. This step takes the first
M02.02 follow-up. M02.02 and M01 stay open.

**Problem.** The self-test of `tools/ci/check_claim_inventory.py` had built its *merge into
another branch* mutation from the first merge it found off the first-parent line of `HEAD`. It
added the mutation only if a row named that merge's pull request, and otherwise dropped it
without a word. Since PR #37 merged the M02.01 branch into `main`, that first merge has been PR
#39's `77f0f39`, which no row names. The required *Merged-state claim inventory* job has
therefore passed with 29 of 29 mutations instead of 30 of 30. That includes the `main` run on
`96e9e79` after PR #40 merged. The check itself still refused an off-mainline commit; only the
self-test's proof of that was missing.

**Delivered:**

- `tools/ci/check_claim_inventory.py`: the self-test now looks for a merge off the first-parent
  line whose pull request a row names, in pull-request order. That is PR #6's `e893bfe`, which
  rows `BASE.CODEC` and `BASE.AVR` name; the mutation uses the first of those rows, as it did
  at `658a048`. If there is no such merge, the self-test prints that the case was not built and
  fails, so the case can no longer be dropped. Only the self-test changed. The check, its other
  29 mutations and its 31 source cases are unchanged.
- The method text of the [merged-state inventory](WP-A01-Merged-State-Inventory.md) describes
  this mutation and the failure. Its count of 30 mutations is true again.
- Updated the M02.02 follow-up in [Required tools and unavailable checks](WP-A01-Tool-Prerequisites.md#follow-ups),
  Capability Status and the WP-A01 row of the Gate A note. M02.02 is now integrated on `main` at
  `96e9e79`.

Runtime behaviour is unchanged. No Rust or workflow file changed.

**Checks traced:** ACC-16, through WP-A01: a required check cannot lose a case silently. No other
traced check is affected.

**Verification.** Checks ran on the working tree based on `96e9e79`, on Linux, with Python
3.13.18, and with Python 3.12.3, which ubuntu-24.04 ships and the CI job uses.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #40 | Actions API, run 49593228937 on `96e9e79` | All jobs pass; the inventory job shows the regression | PASS, all five jobs; the inventory job printed `self-test: 29 of 29` | Self |
| Regression reproduced | The previous checker on this tree: `python3 -B <copy of the previous script> docs/implementation/WP-A01-Merged-State-Inventory.md --self-test` | 29 of 29, exit 0 | Confirmed: 29 of 29, exit 0; no line for the missing case | Self |
| Fix | `python3 -B tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md --self-test`, under Python 3.13.18 and 3.12.3 | 30 of 30 | PASS, exit 0 under both: `merge into another branch: rejected (commit e893bfef63 is not on the first-parent history of HEAD)`; 30 of 30 mutations; 31 of 31 source cases; the summary line is the same as before | Self |
| Missing case made visible | A temporary copy of the inventory, in the same directory, with the PR #6 link removed from rows `BASE.CODEC` and `BASE.AVR`, so that no row names a pull request merged off the first-parent line. Run with the new and the previous checker, then deleted. | New: fails, names the case; previous: passes silently | FAIL as intended with the new checker: the check passed, then `self-test merge into another branch: not built (...)`, 29 of 30, `FAIL mutation 'merge into another branch' changed nothing`, exit 1. The previous checker printed 29 of 29 and exited 0. | Self |
| No other case can be dropped | Reading every other mutation and helper in `self_test` | None is conditional | PASS: every other mutation is always built; one whose text cannot apply leaves the text unchanged and is reported as `changed nothing`, and a missing anchor row raises an error | Self |
| Links, whitespace and privacy | Scripted check of relative links and anchors in the changed Markdown files; `git diff --check`; search of the added lines for currency symbols, emails, names and URLs other than this repository's | No broken link; no output; none | PASS: 0 broken links or anchors in the 5 changed Markdown files; `git diff --check` silent; no match | Self |
| CI on this branch | PR #41: push run 49595717932 and pull-request run 49595774932 on `5d7f62f` | Pass, with 30 of 30 in the inventory job | PASS, 5 of 5 jobs in each run; both inventory jobs printed `self-test: 30 of 30 mutations rejected` | CI |
| Automated review | Two automated Claude reviewers. One covered the code, the controls and any remaining silent-loss path. The other checked every changed documentation statement against the code, Git and CI. | No blocker or major | Met: 1 distinct finding, minor, reported by both. The new code comment said only the merge's position could reject the mutation, but row `BASE.CODEC` also names PR #7, so the check reports a second problem; the self-test still requires the position problem. The comment was corrected, and one sentence of the inventory method text made exact. They reproduced every result in this table, found no remaining path where a mutation is dropped silently, and confirmed that every inventory job since PR #37 merged printed 29 of 29. Not re-reviewed after the fix. | Automated, not the Platform lead |
| Independent Platform-lead review | Not yet requested | n/a | NOT RUN | Platform lead |

**Missing evidence:** an independent Platform-lead review of the change. To rerun, check out the
branch with its full history and run the commands above.

## M02.02b · WP-A01 · MCU allocator scan

Recorded 15 December 2026 on branch `claude/modest-clarke-leqhcd`, fast-forwarded to `main` at
`294c916` after PR #41 merged. No pull request was open at the start. This step takes the second
M02.02 follow-up. M02.02 and M01 stay open.

**Problem.** `tools/ci/mcu_actuator.sh` scanned for heap-allocator references with
`if "$nm" -u ... 2>/dev/null | grep -Ei '...'; then`. Under `pipefail` a pipeline takes the
failing status of `llvm-nm`, so the condition was false whenever `llvm-nm` failed on that pass,
even when `grep` had just printed a match. The script then reported `no heap allocator
references`, and the error went to `/dev/null`. An absent `llvm-nm` was already refused. One that
failed on every call was stopped by the next check, the manifest-digest check, with the wrong
message.

Verifying the fix found a second fault in that check. It piped `llvm-nm -C` into `grep -q`, which
stops reading at its first match, so `llvm-nm` could fail on SIGPIPE: the toolchain's LLVM 21
build is killed by it (status 141), and the system LLVM 18 build exits with status 74. The check
then reported `manifest digest check not compiled ... scan is blind` for objects that contain the
function. That fails safe, but at random.

**Delivered:**

- `tools/ci/mcu_actuator.sh`: the allocator scan captures the `llvm-nm -u` listing before
  searching it, so a failing `llvm-nm` stops the script under `set -e`, and its error stays in
  the log. The listing must contain at least one undefined-symbol line, or the script fails with
  `allocator scan is blind`. The allocator pattern and the objects scanned are unchanged. The
  manifest-digest check captures its `llvm-nm -C` listing first in the same way, which removes
  the SIGPIPE failure. The provisioning-symbol checks already did this. Two `llvm-nm` pipes
  remain, and neither uses `grep -q`: the footprint count, which fails unless the footprint
  symbol is listed, and the size listing, which only prints. The script's other two pipes do not
  run `llvm-nm`: `rustc -vV | sed`, and `ls -t ... | head -n 1`, which can only fail closed, and
  only with dozens of stale builds of one library. The undefined-symbol line proves that the
  listing is not empty, not that every object was listed: a tool that exits 0 after doing less
  work, such as an `llvm-nm` that skips objects or an `ar` that extracts nothing for some
  libraries, still passes, as it did before.
- Updated the M02.02b follow-up and the MCU row in
  [Required tools and unavailable checks](WP-A01-Tool-Prerequisites.md#follow-ups), Capability
  Status and the WP-A01 row of the Gate A note. M02.02a is now integrated on `main` at `294c916`,
  and the CI results of its pull request are recorded.

Runtime behaviour is unchanged. No Rust, cargo-test or workflow file changed; the only code change
is to the CI check script `tools/ci/mcu_actuator.sh`.

**Checks traced:** ACC-16, through WP-A01: a required check cannot pass when its tool fails. The
WP-A08 and WP-A02 MCU compilation evidence keeps its meaning, because the scanned objects and
patterns are unchanged. No other traced check is affected.

**Verification.** Checks ran on the working tree based on `294c916`, on Linux, with Rust 1.94.1,
the three bare-metal targets added with `rustup target add`, GNU bash 5.2.21, and two builds of
`llvm-nm`: the system LLVM 18.1.3 one and LLVM 21.1.8 from the toolchain's `llvm-tools`
component, which CI uses. The stand-in `llvm-nm` passes every call to the system `llvm-nm`
except `-u`, which it answers as each case requires. The container had no `llvm-tools`
component at the start, and the stand-in runs were made in that state, with the stand-in first
on `PATH`. The script's own fallback therefore chose it, and the script was not edited for the
test. The component was added for the toolchain runs, and nothing present at the start was
removed. The previous script ran as an untracked copy of `294c916`'s
`tools/ci/mcu_actuator.sh` in `tools/ci/`, deleted afterwards.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #41 | Actions API, run 49625076852 on `294c916` | All jobs pass, with 30 of 30 in the inventory job | PASS, all five jobs; `self-test: 30 of 30 mutations rejected for their reason` | Self |
| Gap reproduced | Previous script with the stand-in, 3 runs per case. Its `-u` call printed `U __rust_alloc` and failed; printed the real listing and failed; failed with no output; or succeeded with no output. | Each case should fail. The previous script reports `no heap allocator references`. | Gap confirmed. In all 12 runs, every target reached printed `no heap allocator references`, also right after the stand-in's own `U __rust_alloc` line. 5 of the 9 runs with a failing `llvm-nm` ended `MCU actuator compilation evidence complete` with exit 0. The other 7 of the 12 runs, the other 4 with a failing `llvm-nm` and the 3 with an empty listing, exited 1 later, each at the manifest-digest check's SIGPIPE failure. | Self |
| Fix | Fixed script with the same four cases, 3 runs each | Stops at the first `-u` call | FAIL as intended: exit 1 in all 12 runs, on the first target. The three failing cases stop at the capture and show the stand-in's error. The empty case reports `no undefined symbols listed for thumbv6m-none-eabi; allocator scan is blind`. | Self |
| Allocator still detected | Both scripts with a stand-in that adds `U __rust_alloc` to the real listing and succeeds, 3 runs each. A scratch `no_std` crate with one `Box::new`, built in release for each target, its `llvm-nm -u` listing searched with the script's pattern. | Detected | PASS: both scripts print the symbol and `heap allocator reference found for thumbv6m-none-eabi`, exit 1. On all three targets the `Box` objects reference `_RNvCs1Y7DaGC1cwg_7___rustc12___rust_alloc`, which the pattern matches. | Self |
| Working prerequisite | Fixed script with the stand-in passing every call to the system `llvm-nm`, 3 runs. With the toolchain's `llvm-nm`, as in CI: 3 runs on the existing build and 1 from an empty `CARGO_TARGET_DIR`, which made 37 crate builds: 12 crates for each target and one host build dependency. | Pass on all three targets | PASS, exit 0 in all 7 runs; each target reports `no heap allocator references` and `no provisioning symbols`. The previous script failed all 3 pass-through runs with the system `llvm-nm`, at the manifest-digest check. | Self |
| `llvm-nm -u` on the real objects | The `-u` call alone on each target's extracted objects, with each `llvm-nm` | Exit 0, no error output | PASS: exit 0 and no error output with both builds; 124, 110 and 114 `U` lines (81, 72 and 76 distinct symbols) across 8 objects for thumbv6m, thumbv7em and riscv32imc | Self |
| Manifest-digest SIGPIPE | The previous and the new form of the check, 200 times each per target, in a subshell with `set -euo pipefail`, on the extracted transport objects: with the toolchain's `llvm-nm` on all three targets (the previous form in two rounds, the new form in one), and with the system `llvm-nm` on thumbv6m and riscv32imc, not thumbv7em | The new form never fails | PASS for the new form: 0 failures in 600 runs with the toolchain's `llvm-nm` and in 400 with the system one. The previous form failed with the toolchain's `llvm-nm` 1 of 200 times on thumbv6m in one round and 1 of 200 on riscv32imc in the other, 2 of 1,200 overall. With the system `llvm-nm` it failed 5 of 200 on thumbv6m and 131 of 200 on riscv32imc. Thumbv7em is affected too: the third `listing-then-fail` run of the previous script failed there. Rates vary between rounds. | Self |
| Static checks | `bash -n`; ShellCheck 0.11.0 at style level on the fixed and the previous script | No new finding | PASS: syntax clean. The only note on either is SC2012 (info) on the unchanged `ls -t ... \| head -n 1` line. | Self |
| Rust workspace checks | `cargo fmt`, `clippy`, `test` and `doc` | n/a | NOT RUN locally: no Rust file changed. The *fmt • clippy • test • doc* job of the pull request's CI runs them. | CI |
| Links, whitespace and privacy | Scripted check of relative links and anchors in the changed Markdown files; `git diff --check`; search of the added lines for currency symbols, emails, names and URLs other than this repository's | No broken link; no output; none | PASS: 0 broken among 62 relative links and anchors in the 4 changed Markdown files; `git diff --check` silent; no match | Self |
| CI on this branch | PR #42: push run 49632125982 and pull-request run 49632191757 on `52b84ed` | All five jobs pass; the MCU job passes on all three targets | PASS, 5 of 5 jobs in each run; each MCU job printed `no heap allocator references` and `no provisioning symbols` for all three targets, with no blind failure | CI |
| Automated review | Two automated Claude reviewers, each followed by a verifier that tried to refute its findings. One covered the script, the cases and any remaining silent pass; it ran the cases again and added stand-ins of its own. The other checked every changed documentation statement against the code, Git, CI and the logs. | No blocker or major | Met: 13 reports, 11 distinct, 5 minor and 6 nits, no blocker or major. Minors: "two pipes remain" ignored the script's two pipes that do not run `llvm-nm`; this row's result was a placeholder; the rerun procedure removed the `llvm-tools` component, which the M02.02 brief rules out; the SIGPIPE row did not say that thumbv7em was not run with the system `llvm-nm`; and "the other 7 runs" was unclear. Nits: LLVM 18's `llvm-nm` exits 74 on SIGPIPE rather than being killed; `U` lines, not distinct symbols; crate builds, not crates; the "test file" wording; the empty-listing proof does not show that every object was listed; and a capture killed by an external signal stops the script without naming the check. All were applied except the last two: the first is now described under *Delivered* as a remaining limit, and the second still fails. Both reviewers reproduced the gap, the fix and the controls. Their own stand-ins (a listing on stderr only, a listing followed by SIGPIPE, `-C` failing) passed the previous script or failed it with the wrong message, and stopped the fixed one. The new forms failed in none of their runs. Not re-reviewed after the fixes. | Automated, not the Platform lead |
| Independent Platform-lead review | Not yet requested | n/a | NOT RUN | Platform lead |

**Missing evidence:** an independent Platform-lead review of the change. To rerun, check out the
branch, add the three targets and the `llvm-tools` component, and run `tools/ci/mcu_actuator.sh`.
For the failure cases, uninstall nothing. Put two scripts first on `PATH`: a stand-in `llvm-nm`
that answers `-u` as each case above requires and passes every other call on, and a `rustc` that
answers only `rustc --print sysroot`, with a path that does not exist, and passes every other
call to the real `rustc`. The script then falls back to the stand-in without being edited. This
procedure was checked on this tree with the component installed: the failing and the empty
listings stopped the script, and the pass-through case passed.

## M02.02c · WP-A01 · Recording-tool checks under optimisation

Recorded 15 December 2026 on branch `claude/modest-clarke-leqhcd`, fast-forwarded to `main` at
`7e2a414` after PR #42 merged. No pull request was open at the start. This step takes the last
M02.02 follow-up. M02.02 stays open for its independent review, and M01 stays open.

**Problem.** The independent recording-tool scripts in `crates/record/tests/fixtures` checked
their results with bare `assert` statements. There were 2 in `generate.py`: the pinned package
versions and the committed fixture bytes. There were 3 in `memory.py`: Linux, the RSS budgets and
the growth limit. And there were 21 in `verify_export.py`: the reader version, Linux, every record
of the export, the record structure, offsets and CRCs, the RSS budget, the workload size and the
growth limit. Python removes `assert` statements under `python -O` or `PYTHONOPTIMIZE`, so with
either option a violation could report success: each of the eleven violations tried below did.
The workflow sets neither, so CI was not affected, but a run with either option could print false
evidence. The exit-status checks of the subprocesses did not depend on `assert`. Nor did the
reader's CRC validation, but the pinned `mcap` 1.3.1 reader checks a data-section CRC only when
it is non-zero and never checks the footer's summary CRC; only the removed asserts covered those
two cases.

**Delivered:**

- `generate.py`, `memory.py` and `verify_export.py`: each defines `require(condition, message)`,
  which exits with status 1 and prints `<script>: check failed: <message>`. `verify_export.py`
  also defines `expect(actual, expected, what)`, which reports both values. Every assert is
  replaced, keeping its condition and its diagnostic. The chained comparisons in
  `verify_export.py`, for the data-section CRC, the summary CRC and the leading and trailing
  magic, became two checks each, so the 26 asserts are now 29 checks. The scripts contain no
  `assert`. The order of the original checks, their inputs and the evidence lines are
  unchanged. Within the split comparisons, each CRC is now tested for zero before it is
  compared, and each end of the file is compared with the magic directly; the outcome is the
  same.
- The fixtures README says the checks hold under `python -O` and `PYTHONOPTIMIZE`.
- Updated M02.02c and the recording-tools row in
  [Required tools and unavailable checks](WP-A01-Tool-Prerequisites.md#follow-ups), Capability
  Status and the WP-A01 row of the Gate A note. M02.02b is now integrated on `main` at `7e2a414`,
  and the CI results of its pull request are recorded.

No Rust, cargo-test, workflow or fixture data file changed: the committed hex fixtures and
`provenance.json` are unchanged.

**Checks traced:** ACC-16, through WP-A01: a required check cannot pass because an interpreter
option removed it. The WP-A06 independent MCAP evidence (fixture regeneration, bounded import
memory, independent export verification and writer memory) keeps its meaning, because the checked
conditions are unchanged. No other traced check is affected.

**Verification.** Checks ran on the working tree based on `7e2a414`, on Linux. `generate.py` and
`verify_export.py` ran in a Python 3.13.18 virtual environment with the pinned `mcap` 1.3.1,
`lz4` 4.4.4 and `zstandard` 0.23.0, as in CI; pyflakes 4.1.0, used for the static check, was
added to it. `memory.py` ran on Python 3.14.6, because the runner's `python3` is 3.14, and on
3.13.18. Python 3.12.3, the README's alternative, was also used for all three scripts. The runs used
GNU time at `/usr/bin/time` and the debug `mcap_import_memory` and `mcap_export` examples. The
previous scripts were copies of `7e2a414`'s. Every violation was made outside the tree:

- a scratch copy of the fixtures directory with one hex digit of `chunked.mcap.hex` changed;
- a second virtual environment with `mcap` 1.3.0;
- stand-in importers and exporters;
- a wrapper that sets `sys.platform` to `darwin` before running a script.

No tracked file was edited for a test.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #42 | Actions API, run 49633763096 on `7e2a414` (push to `main`) | All jobs pass | PASS, all five jobs; the MCU job passed all three targets, and the inventory job rejected 30 of 30 | Self |
| Baseline | Previous scripts on the real inputs: `generate.py --check --memory`; `memory.py` on Python 3.13, 3.14 and 3.12; `verify_export.py` | Pass | PASS, exit 0 in each run, with the evidence lines | Self |
| Gap reproduced | Previous scripts, eleven violations, each run normally, with `-O` and with `PYTHONOPTIMIZE=1`: a changed fixture byte; `mcap` 1.3.0, for `generate.py` and for `verify_export.py`; an importer holding 80 MiB; an importer growing from 4 to 40 MiB; `sys.platform` reported as `darwin`, for `memory.py` and for `verify_export.py`; an exporter writing a valid MCAP from the Python writer; an exporter holding 80 MiB in its workload runs; an exporter whose file has one bit of the footer's summary CRC flipped; an exporter whose file has its data-section CRC set to zero | Fail every time | Gap confirmed. Each normal run failed with `AssertionError`, and each of the 22 optimised runs exited 0. With the 80 MiB importer, `memory.py` printed `MCAP_MEMORY_EVIDENCE` with a peak of about 92,800 KiB against its 64 MiB budget. In each of the six `verify_export.py` violations, including the Python writer's file and both CRC cases, it printed `INDEPENDENT_EXPORT_EVIDENCE=mcap-python-1.3.1 exact semantic/structure/CRC agreement`. | Self |
| Fix | The same 33 runs on the fixed scripts | Fail every time, naming the check | PASS: exit 1 in all 33 runs, each naming its check. With `-O`, for example: `generate.py: check failed: chunked.mcap.hex differs from the regenerated output`; `memory.py: check failed: stream 8 MiB: peak RSS 92856 KiB exceeds the 64 MiB budget`; `verify_export.py: check failed: header: expected ('neuradix-export-evidence', 'neuradix-record/0.0.1'), found ('independent-fixture', 'python mcap 1.3.1')`; `verify_export.py: check failed: summary CRC: expected 3866102549, found 3866102548`; and `verify_export.py: check failed: data section CRC: expected 4180868090, found 0` | Self |
| Every check holds under `-O` | Mutation sweep: one mutant per check with its condition forced false (for `expect`, an expected value that nothing equals), run on the real inputs | Previous: each mutant fails normally and passes under `-O`. Fixed: each fails under `-O`. | PASS. Previous: 26 of 26 failed normally with `AssertionError` and exited 0 under `-O`. Fixed: 29 of 29 exited 1 under `-O` with `check failed`. | Self |
| CRC control | An exporter whose fixture file has one payload byte changed, so that its data CRC is wrong, on both scripts, normally, with `-O` and with `PYTHONOPTIMIZE=1` | Fail every time | PASS: exit 1 in all 6 runs with the reader's `CRCValidationError`, before and after the fix. The reader catches this case; it does not catch the two CRC violations above. | Self |
| Working prerequisite | Fixed scripts on the real inputs, each output saved with its exit status: `generate.py --check` and `verify_export.py` in the 3.13 and the 3.12 environments, normally and with `-O`; `memory.py` on Python 3.14, 3.13 and 3.12, normally and with `-O`; with `PYTHONOPTIMIZE=1`, the three scripts as in CI; and `generate.py --check --memory`, which made the memory workloads | Pass | PASS, exit 0 in all 18 runs; the committed fixtures match, and the evidence lines are printed | Self |
| No assert left; syntax | `ast` count of `assert` statements; compiling the three files on Python 3.11, 3.12, 3.13 and 3.14; pyflakes 4.1.0 | None left; compiles; clean | PASS: 2, 3 and 21 before, 0 after; all three compile on all four versions; pyflakes reports nothing for the previous or the fixed scripts | Self |
| Rust workspace checks | `cargo fmt`, `clippy`, `test` and `doc` | n/a | NOT RUN locally: no Rust file changed. The *fmt • clippy • test • doc* job of the pull request's CI runs them, with the three scripts. | CI |
| Links, whitespace and privacy | Scripted check of relative links and anchors in the changed Markdown files; `git diff --check`; search of the added lines for currency symbols, emails, names and URLs other than this repository's | No broken link; no output; none | PASS: 0 broken among 65 relative links and anchors in the 5 changed Markdown files; `git diff --check` silent; no match | Self |
| CI on this branch | PR #43: push run 49641185878 and pull-request run 49641266473 on `0d201cb` | All five jobs pass, including the three scripts | PASS, 5 of 5 jobs in each run; each *fmt • clippy • test • doc* job printed the three MCAP evidence lines, and each inventory job printed `self-test: 30 of 30 mutations rejected` | CI |
| Automated review | Two automated Claude reviewers, each followed by a verifier that tried to refute its findings. One covered the three scripts, the cases and anything left that `-O` could remove; it ran the cases again and added stand-ins of its own. The other checked every changed documentation statement against the code, Git, CI and the logs. | No blocker or major | Met: 14 reports, 13 distinct; 4 minor and 8 nits confirmed, 1 refuted; no blocker or major. Minors: the scratch harness wrote the process environment into its logs; the CRC caveat above was missing, because the reader skips a zero data-section CRC and never checks the summary CRC; the `main` CI row cited the branch's push run; and "every violation reported success" overclaimed. Nits: the order inside the split CRC checks; the `generate.py` message also covers `provenance.json` and the comparison is on text; two confusable statistics labels; no saved logs for some 3.12 runs; an elided quoted message; "optional-tool follow-ups" in the Gate A note; "Built, with follow-ups"; and a count sentence in the WP-A01 note. All were applied. The affected logs were deleted, never left the scratch directory, and the harness was fixed; the two CRC cases became violations; the message and label changes were run through every case and the mutation sweep again. The refuted report said pyflakes was in the environment during the earlier runs; it was installed after them, but it is there for this revision's runs, as stated above. Both reviewers reproduced the gap and the fix and found nothing left in the scripts that `-O` or `PYTHONOPTIMIZE` changes. Not re-reviewed after the fixes. | Automated, not the Platform lead |
| Independent Platform-lead review | Not yet requested | n/a | NOT RUN | Platform lead |

**Missing evidence:** an independent Platform-lead review of M02.02 and its follow-ups. To rerun,
check out the branch, create the pinned 3.13 environment from `requirements.txt`, build the two
examples and run the three scripts as in CI, with and without `-O`. For the violations, make the
inputs listed above outside the tree.

## M02.03 · WP-A02 · Finish the wire decision

Recorded 15 December 2026 on branch `claude/modest-clarke-leqhcd`, fast-forwarded to `main` at
`61ebc3a` after PR #43 merged. No pull request was open at the start. M02.02 stays open for its
independent review, and M01 stays open.

**Decision status.** [RFC-0024](../rfcs/RFC-0024-Target-ABI-Wire-Layout-and-Cross-Device-Conformance.md) is drafted with status **Proposed** and is not adopted. Its
section 1 records who can adopt it, as a proposal. The A02 row of the
[M01 decision record](../product/M01-Decision-Record.md#7-proposed-owners-and-independent-reviews-for-the-a-packages),
itself a proposal for the owners to accept or change, names the platform lead, through design
review. The RFC proposes that an independent review by the Embedded role comes first, and that
another platform-level owner or an external design reviewer adopts it if the platform lead directed
this draft. The author cannot adopt it. For this automated draft the author is the person who
directed the session. Neither the session nor an automated review can adopt it. No role holder is
confirmed and no written design-review procedure exists, so adoption cannot happen yet. WP-A02 stays
open.

**Problem.** The WP-A02 wire decision was implemented in five crates and four notes, but the RFC
the backlog reserves for it did not exist. A cross-check of the code, tests and notes found these
gaps against the M02.03 cases:

- Rust and C++: no Rust-to-C++ test with independent literal bytes for a reordered receiver; the
  C++ decoder was never given a wrong-codec or foreign wire identity; binary64 special values were
  claimed in the Gate A note but untested.
- Identity: no test showed that a semantic edit with identical offsets is refused.
- Gateway: it was never configured with a wrong codec, a compact-ID collision or a board table
  compiled from the foreign manifest, and it never received the authentic legacy payloads. The CI
  step for the foreign manifest checked only exit status 2. Nothing checked that the foreign-manifest
  fixture is what its description says.
- Host and board: the shared constants of the manifest and the board table were duplicated without
  a parity test, and their different reports of a non-adjacent duplicate ID were untested.
- The `WireLayout` documentation still said that compact IDs need a mapping that did not exist yet
  and that nothing was truncated.

**Delivered:**

- [RFC-0024](../rfcs/RFC-0024-Target-ABI-Wire-Layout-and-Cross-Device-Conformance.md), Proposed: status and adoption authority; semantic and ordered
  wire identity; scalar v2 representation and precision; target ABI; the generated endpoint
  contract and its errors; the manifest, digest and collision rules; the envelope, board table,
  gateway and its CLI contract; a definition of foreign routes; compatibility; legacy migration and
  provenance; the boundary between configured claims and a WP-B06 board-reported session; the
  conformance fixtures; rejected alternatives; and ten open questions. Q1 is a conflict with spec
  §10.4: any version change, a patch or minor release included, changes the wire identity, and
  scalar v2 has no optional fields. Q10 is the deployment identity that spec §10.6 requires compact
  IDs to resolve to, which no manifest entry carries.
- `crates/embedded-codegen/tests/cross_language.rs`, 4 tests: a Rust sender and a reordered C++
  receiver agree on hand-written bytes in both directions of the encoding; both languages refuse the
  same bytes under eight foreign peer identities (schema ID, the v1 and another codec label, the
  equal-width range contract, a unit change, a patch release, the unversioned legacy label, empty),
  and C++ leaves its output unchanged; eleven binary64 special values, two of them signalling NaNs,
  cross both languages bit for bit; a unit change or patch release changes both identities with
  identical offsets and is refused by `verify_layout`, while description and delivery edits change
  neither.
- `crates/embedded-codegen/tests/wire_compatibility.rs`: two binary32 signalling NaNs added to the
  special values that cross both languages.
- `crates/gateway/tests/conformance.rs`, 8 tests: a wrong codec refused in the configured manifest,
  a decoder registration and the board table (`c1`); collisions, adjacent and not, in the manifest
  and the board table (`c2`); forged digest and table pairs, including a self-consistent foreign
  board table that the transport alone accepts (`c3`); the foreign fixture rebuilt from its sources
  (`c4`); a frame assembled by hand with a bitwise CRC-32 that equals the producer's and is
  delivered (`c5`); every payload of the authentic c8aa467 recording, framed here with the frame
  layer of that era (byte-identical since c8aa467) and no envelope, refused at the envelope with no
  handler call (`c6`; the c8aa467 producer only wrote the recording and framed nothing); the
  migrated records accepted with their recorded values, while unmigrated ones sealed by a
  configured producer arrive swapped, which the RFC states as a limit (`c7`); and decoders with the
  right codec and length but another schema ID, another wire ID, or both, as a decoder generated
  from the equal-width `range` contract claims, refused at registration (`c8`).
- `crates/embedded-transport/tests/channel.rs` test `t7`: the board table and host manifest share
  their constants, accept the same limits, refuse one past each, and both refuse `[1, 2, 1]`.
- CI: the foreign-manifest run now also requires banner-only stdout and the exact contract error
  on stderr; the compact-channel step names `wire_compatibility` and `cross_language`.
- `neuradix-gateway` gains a `neuradix-record` dev-dependency for the legacy fixture
  (`Cargo.lock`: one line). The `WireLayout` documentation now describes the compact-ID mapping and
  the tag.
- Links to the RFC and its status in the RFC backlog, the Gate A note, the three WP-A02 notes,
  Capability Status and the plan's A02 progress line. M02.02c is now integrated on `main` at
  `61ebc3a` (PR #43), and its pull request's CI is recorded above.

No library, generator or CLI behaviour changed.

**Review follow-up.** An automated adversarial review of the first M02.03 commit (`fb00ce3`) ran two
reviewers, one for the fixtures and CI and one for the RFC and notes, each followed by a verifier
that tried to refute every finding. It is recorded as a check, not as the independent review. The
second commit on this branch applies every confirmed finding:

- Fixtures: `c8` and the signalling NaNs above close two gaps where a fault survived the whole
  suite (a registration check without its schema-ID or wire-ID comparison; a decoder that quietens
  NaNs). `c6`, its module documentation and this record no longer say the c8aa467 producer framed
  its payloads, and the `c7` documentation no longer calls migration the only accepted path.
- RFC-0024: the §10.6 requirement is split, and its deployment-identity part is marked not met
  (Q10); the §10.4 minor-version conflict is recorded and Q1 widened; the `schema_id` preimage
  shape is spelled out, with worked examples for both identities; the adoption authority is marked
  as a proposal, with a fallback adopter, rule 2 and the proposed review-then-adopt order; a rule
  for board-reported identities that differ from configured ones; the legacy-envelope statement
  limited to the authentic payloads; and corrections to a cross-reference, the wrapper alternative,
  the `avr-uno` error behaviour and the regression commands.
- Notes: the backlog, Gate A and reference gateway notes say the RFC can be adopted only through
  design review, never by its author; the backlog no longer calls the draft complete; the reference
  gateway note records the tightened CI check and `c1` to `c8`; Capability Status no longer says
  "real legacy traffic".

**Checks traced:** WP-A02 acceptance: reordered endpoints, mixed codecs, ID collisions and the
migration fixture. NRX-PLAT-004 and §10.6, through the RFC's requirement table. ACC-02 (board and
ABI conformance) is not met: host and compile/link evidence only.

**Verification.** Checks ran on the working tree based on `61ebc3a`, on Linux with Rust 1.94.1,
`RUSTFLAGS="-D warnings"` as in CI, g++ 13.3.0 and Python 3.13.18. The container runs only as root,
so the `neuradix-python` binaries ran as `nobody`, as in M02.01a. Every mutation below was made in
the working tree, run, and reverted by copying the saved original back; `git status` showed only
the intended changes afterwards.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #43 | Actions API, run 49641989790 on `61ebc3a` (push to `main`) | All jobs pass | PASS, all five jobs; the inventory job rejected 30 of 30, and the test job printed the three MCAP evidence lines | Self |
| Format and lints | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings` | Clean | PASS, after `cargo fmt` reflowed the two new test files | Self |
| Brief's regression commands | `cargo test --locked -p neuradix-contracts --test channel_manifest`; `-p neuradix-embedded-codegen --test channel_binding --test wire_compatibility`; `-p neuradix-record --test legacy_migration` | Pass | PASS: 7, 12 and 10 tests | Self |
| New fixtures | `-p neuradix-embedded-codegen --test cross_language`; `-p neuradix-embedded-transport --test channel`; `-p neuradix-gateway` | Pass | PASS on `fb00ce3`: 4; 7, including `t7`; 31, including `c1` to `c7` | Self |
| Fixtures detect their faults | One change at a time: an expected byte of the literal vector; the C++ generator without its wire-ID comparison; the Rust generator without it; the gateway without its decoder codec comparison; without its board-to-manifest equality check; the board envelope without its magic, version and tag checks | Each fails the intended test | PASS: the byte change failed both tests that use the vector; the C++-only and Rust-only changes each failed `both_languages_refuse_foreign_peer_identities` in their own harness; the three gateway and transport changes failed `c1`, `c3` and `c6` respectively, each with 6 of 7 passing | Self |
| CI step | The new foreign-manifest block run locally; then with the reference manifest, and with a wrong expected banner | Pass; fail; fail | PASS: exit 2, banner only, the exact error line; both negative variants failed the step | Self |
| Workspace tests | `cargo test --locked --workspace --no-fail-fast --exclude neuradix-python` | Pass | PASS: 604 passed, 0 failed, 5 ignored, in 152 suites | Self |
| `neuradix-python` | Its test binaries, run as `nobody` | Pass, except the privilege test | 60 of 61 integration tests and 13 of 13 unit tests passed. `privileged_launcher_rejected` failed because it needs passwordless `sudo` for an unprivileged user, which this container lacks, as in M02.01a. No `neuradix-python` source or dependency changed; CI runs it with `sudo`. | Self |
| Documentation build | `cargo doc --locked --workspace --no-deps`, also with `RUSTDOCFLAGS="-D warnings"` | No warning | PASS | Self |
| Claim inventory | `python3 tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md --self-test` | Pass, 30 of 30 | PASS: `self-test: 30 of 30 mutations rejected for their reason`; 31 of 31 source cases | Self |
| Legacy fixture is authentic | `crates/record/tests/fixtures/legacy-scalar-c8aa467/generate.sh --check` | Byte-identical regeneration from c8aa467 | PASS: `legacy fixture matches c8aa4671bcee8739354beb7880551db7f64314fa`; the temporary worktree was removed | Self |
| Links, whitespace and privacy | Scripted check of relative links and anchors, including `<a name>` anchors, in the changed Markdown files; `git diff --check`; search of the added lines for currency symbols, emails, names and URLs other than this repository's | No broken link; no output; none | PASS: 0 broken among 398 relative links and anchors in the 9 changed Markdown files; `git diff --check` silent; the only match is this repository's own URL | Self |
| AVR, MCU and release reservation jobs | Not run locally: no code they build changed | n/a | NOT RUN; CI runs them on the pull request | n/a |
| CI on this branch, first commit | Actions API: push run 49652792244 and pull-request run 49652833953 on `fb00ce3` (PR #44) | All five jobs pass | PASS: five of five jobs in each run; the logs show `cross_language`, `c1` to `c7` and `t7` running, and the foreign-manifest banner and error line matching | CI |
| Automated adversarial review | Two reviewers (fixtures and CI; RFC and notes) on `fb00ce3`, each followed by a refuting verifier | Findings verified before they are applied | Fixtures: 4 findings, all confirmed (3 minor, 1 nit). RFC and notes: 15 findings; 14 confirmed (1 major, 6 minor, 7 nit), 1 refuted (the codegen golden vectors encode with the standard library's `to_le_bytes`, not the codec under test; the RFC now also says they share the field order of `WireLayout`). All 18 confirmed findings applied (see Review follow-up). The Codex review of `fb00ce3` reported no findings. An automated check, not the Embedded review | Automated |
| Follow-up fixtures | `cargo test --locked -p neuradix-embedded-codegen --test cross_language --test wire_compatibility`; `-p neuradix-gateway --test conformance` | Pass | PASS: 4 and 5; 8, including `c8` | Self |
| Follow-up fixtures detect their faults | One change at a time, each run against the `fb00ce3` fixtures and then the follow-up ones: the gateway registration check without its wire-ID comparison, without its schema-ID comparison, and without both (each replaced by an always-false test, so the build stays warning-free); the Rust decoder quietening binary64 NaNs, then binary32 NaNs; the C++ decoder quietening both | Survives the old fixtures; fails the new ones | PASS: against the `fb00ce3` fixtures, all six changes passed every test (exit 0), as the review found. Against the follow-up fixtures, each gateway change failed only `c8` (7 of 8 passing); binary64 quietening failed `binary64_special_values_cross_both_languages_bit_exactly`; binary32 quietening failed `mixed_scalar_boundaries_and_invalid_input_match_across_languages`; the C++ change failed both | Self |
| Follow-up re-run | `cargo fmt --all --check`; clippy as above; the RFC's five regression commands; `cargo test --locked --workspace --no-fail-fast --exclude neuradix-python`; `cargo doc` with `RUSTDOCFLAGS="-D warnings"`; the claim inventory self-test; links, `git diff --check` and the privacy search on the 6 changed Markdown files | Pass | PASS: fmt and clippy clean; regression commands 7; 21 (7, 5, 4, 1 and 4); 7; 32; 10; workspace 605 tests passed, 0 failed, 5 ignored in 96 test binaries and doc-test suites, counted per test line, and the only difference from the `fb00ce3` run is `c8`; documentation without warnings; inventory 30 of 30 and 31 of 31; 0 broken links; the only name or URL match is this repository's own URL | Self |
| Not re-run for the follow-up | `neuradix-python` as `nobody`; `generate.sh --check` | n/a | NOT RUN: neither the Python crate nor the legacy fixture changed since the runs above | n/a |
| CI on this branch, follow-up commit | Actions API: push run 49657219566 and pull-request run 49657231548 on `9ad6f96` (PR #44) | All five jobs pass | PASS: five of five jobs in each run. Recorded in M02.04 | CI |
| `main` CI after PR #44 | Actions API: run 49658761398 on `8ad6f45` (push to `main`) | All five jobs pass | PASS: five of five jobs. Recorded in M02.04 | CI |
| Independent Embedded review | Not yet requested | n/a | NOT RUN | Embedded |
| RFC-0024 adoption | Design review led by the platform lead | n/a | NOT RUN: no role holder and no written procedure | Platform lead |

**Missing evidence:** the independent Embedded review of M02.03, and adoption of RFC-0024 through
design review. Board conformance (ACC-02) waits for M02.04 and WP-B04 and WP-B05. Link sessions,
manifest exchange and board-reported identity wait for WP-B06.

## M02.04 · WP-A03 · Build independent device conformance vectors

Recorded 15 December 2026 against `main` at `8ad6f45`, the PR #44 merge. Its `main` CI run
49658761398 passed all five jobs. No other pull request was open.

**Scope.** High risk: wire format and board evidence. Independent vectors for integer, `bool` and
binary32 boundaries, byte order and malformed input; binary64 refusal on AVR with its intended
cause; a small board result format for M04. Checks: the AVR compiler gate, the bare-metal builds,
`golden` and `conformance`, the workspace and an adversarial review.

**Delivered** ([WP-A03 device vectors](WP-A03-Device-Conformance-Vectors.md)):

- `crates/embedded-codegen/tests/fixtures/tiny-telemetry.vectors.json`: 15 vectors and 14 malformed
  cases written by hand for `tiny-telemetry`, format `neuradix.device-vectors.v1`. Values are
  decimal integers or float bit patterns; the expected bytes are hex, one group per field. Each
  malformed case isolates one cause. Scratch Python scripts (`struct`, `hashlib`) checked every
  vector and cause before any Neuradix code read the file. Their wire-ID hash took the schema ID
  from generator output, so the follow-up commits a checker that derives it from the contract.
- `crates/embedded-codegen/tests/fixtures/check_device_vectors.py` (review follow-up): a
  standard-library Python check that runs no Neuradix code. It reproduces the RFC-0024 worked
  example, derives the schema ID and the scalar v2 and v1 wire IDs from `tiny-telemetry.yaml`,
  re-derives every vector and malformed cause, and prints the set digest and the identities. Like
  the Rust parser, it refuses unknown or repeated keys, an empty vector list and bad or repeated
  case names, and it refuses non-ASCII contract text.
- `crates/embedded-codegen/src/device_vectors.rs`: a set parser that refuses a set whose values and
  bytes disagree, whose malformed cases show other causes (including a `bool` octet in a short or
  long payload), or that lacks a case for a cause its layout allows; C++ and `no_std` Rust harness
  emitters that build values from bit patterns, pass the producer's wire ID as data and report
  `NRXV1` transcript lines; and a host checker that fails closed, also on any `NRXV1` record before
  `BEGIN` or after `END`, and returns a `neuradix.device-vector-report.v1` report. The harness never
  decides pass or fail.
- `crates/embedded-codegen/tests/device_vectors.rs`, 10 tests: the pinned set digest and wire ID;
  the bytes rederived from the raw JSON; a coverage guard against removing boundaries or causes,
  which requires a positive and a negative byte-order vector; 17 parser refusals, each asserting
  the rule that refused it; a test that each applicable refusal cause is required; the checker's
  tolerance of boot noise, CRLF and trailing non-record lines; 29 failing transcripts (23
  deviations inside the run, 5 records outside `BEGIN` .. `END`, and the empty transcript); the
  generated C++ (portable and `avr-uno` headers, at `-O2` and under ASan and UBSan) and Rust
  projections matching all 44 records; and emitters refusing another contract.
- `crates/embedded-codegen/tests/avr.rs`: the same C++ harness built for ATmega328P with a stub
  sink, its measured static image, a stack estimate summed from `-fstack-usage`, a check that no
  soft-float routine is linked on a symbol listing shown not to be blind, and an evidence line. A
  test of the symbol-scan logic needs no AVR tool and runs with the ordinary suite. The binary64
  refusal now requires exactly one error, the binary64 assertion at its header line, also for a
  mixed contract.
- `crates/embedded-codegen/tests/mcu_nostd.rs`: the generated codec and Rust harness built for
  `thumbv6m-none-eabi`, `thumbv7em-none-eabihf` and `riscv32imc-unknown-none-elf`.
- CI: the MCU job runs `mcu_nostd`; the AVR job prints the three package versions; the build-test
  job runs the Python check and `device_vectors` with `--nocapture`, so the host reports reach the
  log.
- Notes: the WP-A03 note, the tool prerequisites (seven ignored tests), the Gate A note, the plan's
  A03 progress line and the README test commands. M02.03 is now integrated on `main` at `8ad6f45`
  (PR #44), and its follow-up and `main` CI runs are recorded above.

No generator output or CLI behaviour changed. The capability register and the merged-state
inventory are not updated before integration.

**Rule 2 overlap.** This step changes `crates/embedded-codegen/tests/avr.rs`, a fixture that
RFC-0024 section 13 lists, and `tests/common/mod.rs`. It adds a test and narrows an assertion; the
RFC text is unchanged. The Embedded role is proposed both as owner of this step and as the RFC's
reviewer, so that review declares this change.

**Checks traced:** WP-A03 acceptance. "Actual Uno-toolchain builds reject unsupported binary64
safely": PASS at compile time, with the cause pinned. "Board-generated supported payloads match
host golden vectors": not met; this step gives the vectors, harness and format, and host runs
match. "No eight-byte copy targets a four-byte double": the header's width assertions and the
binary64 refusal. ACC-02 is not met: host, compile and cross-build evidence only.

**Verification.** Checks ran on the working tree based on `8ad6f45`, on Linux with Rust 1.94.1,
`RUSTFLAGS="-D warnings"` as in CI, g++ 13.3.0, Python 3.13.18 and the Ubuntu 24.04 AVR packages
(`gcc-avr` 1:7.3.0+Atmel3.7.0-1, `avr-libc` 1:2.0.0+Atmel3.7.0-1, `binutils-avr`
2.26.20160125+Atmel3.7.0-2), the same as CI. Vector set SHA-256
`570465ff7af898b7a8b7875a64a9a62c715279dc8417ee51b23792bb01169057`.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #44 | Actions API, run 49658761398 on `8ad6f45` | All jobs pass | PASS, five of five | CI |
| Baseline, before any change | `cargo test --locked -p neuradix-embedded-codegen --test avr -- --ignored --nocapture`; `--test golden --test conformance` | Pass | PASS: 2; 2 and 4. The supported AVR harness measured text 2,778, data 322, bss 6 | Self |
| Vectors written by hand are self-consistent | Scratch Python 3.13.18 scripts with `struct` and `hashlib`, run with `-I`; the schema ID they hashed was copied from generator output | Every vector's bytes and every malformed cause match; the wire ID matches | PASS after correction: the first draft had three mistyped decimals (byte-order `uint64`, byte-order-negative `int64` and `uint64`); the check caught them and the corrected set passes 15 of 15 and 14 of 14 | Self |
| Brief's regression commands | `cargo test --locked -p neuradix-embedded-codegen --test avr -- --ignored --nocapture`; `cargo test --locked -p neuradix-embedded-codegen --test golden --test conformance` | Pass | PASS: 3 (the device-vector harness: text 7,334, data 354, bss 169; estimated stack 543 B, which counted each return address twice and is corrected in the follow-up; no soft-float routine; the binary64 refusal the only error for both contracts); 2 and 4 | Self |
| New tests | `cargo test --locked -p neuradix-embedded-codegen --test device_vectors -- --nocapture`; `--test mcu_nostd -- --ignored --nocapture` | Pass | PASS: 9, with 44 of 44 records matched in each of the four C++ runs and the Rust run; 1, three targets built | Self |
| Vectors detect codec faults | One generator change at a time, run against `device_vectors` and the existing `wire_compatibility`, `cross_language`, `conformance` and `rust_projection`, then reverted with `git checkout` of the generator; `git diff` empty afterwards | Each change fails the new host test for its intended records | PASS, 12 of 12: big-endian encode, any `bool` octet, prefix peer comparison, float decode through `+ 0.0`, lax length (each in C++ and in Rust); C++ output cleared before the checks; C++ 64-bit fields through 32 bits. Only the intended records failed (listed in the WP-A03 note). The existing suites also caught every change | Self |
| Format and lints | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings` | Clean | PASS | Self |
| Workspace tests | `cargo test --locked --workspace --no-fail-fast --exclude neuradix-python` | Pass | PASS: 565 distinct tests passed, 0 failed, 7 ignored, in 98 test binaries and doc-test suites. The review found that the first record gave 614: the log has 614 `ok` lines because six helper tests also run as child processes of their parent test, which adds 49 lines. M02.03's 605 was counted the same way. The differences from M02.03 are the 9 `device_vectors` tests and the two new ignored gates | Self |
| Ignored tests | `cargo test --locked --workspace -- --ignored --list` | Seven, each run by one CI job | PASS: the three `avr` tests, `mcu_nostd` and F6 to F8 | Self |
| Documentation build | `cargo doc --locked --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"` | No warning | PASS | Self |
| Links, whitespace and privacy | A scripted check of relative links and anchors, including `<a name>` anchors, in the 6 changed Markdown files; `git diff --check` and a trailing-whitespace search of the new files; a search of the added lines for emails, names, currency symbols and URLs other than this repository's | No broken link; no output; none | PASS: 0 broken among 356 relative links and anchors; whitespace clean; no match | Self |
| `neuradix-python`; claim inventory | Not run locally: neither the Python crate nor the inventory changed | n/a | NOT RUN; CI runs both | n/a |
| Automated adversarial review | Three reviewers on `bdc2c84` (code; fixture; evidence and notes), each followed by a verifier that tried to refute every finding | Findings verified before they are applied | PASS: the review ran and a verifier judged every finding. 20 findings (code 7, fixture 4, evidence 9), all confirmed, none refuted. One major: the WP-A03 note said CI logs keep the host reports, but CI ran `device_vectors` without `--nocapture`. Nine minor: the bool check skipped short and long payloads; a set with no malformed case parsed and passed; `NRXV1` records after `END` or before `BEGIN` were ignored; the `avr-nm` scan had no guard against an empty listing; the wire-ID derivation was not reproducible from the repository; the workspace count; and the report's list of plan section 6 fields. Ten nits on wording, counts and test precision. Four findings were duplicates across reviewers. All are applied in the follow-up below | Automated |
| CI on this branch | Actions API: push run 49665579018 and pull-request run 49665614845 on `bdc2c84` (PR #45) | All five jobs pass | PASS: five of five in each run. The AVR and MCU logs carry `NRXV_AVR_EVIDENCE` and `NRXV_NOSTD_EVIDENCE`; the host reports were not in the log, as the review found | CI |
| Follow-up `5615cdb`: changed and new tests | `cargo test --locked -p neuradix-embedded-codegen --test device_vectors -- --nocapture`; `--test avr -- --ignored --nocapture`; `--test mcu_nostd -- --ignored --nocapture`; `--test golden --test conformance` | Pass | PASS: 10, with 44 of 44 records matched in each of the four C++ runs and the Rust run; 3, with the stack estimate now 517 B (the sum of 13 frames, each including its return address; static SRAM plus estimate 1,040 B of 2,048 B) and the symbol listing naming `main`, `nrxv_run` and `nrxv_line`; 1; 2 and 4 | Self |
| Follow-up `5615cdb`: independent Python check | `python3 -I crates/embedded-codegen/tests/fixtures/check_device_vectors.py` with the set and `tiny-telemetry.yaml`, Python 3.13.18 | Every derived identity equals its pin | PASS: the RFC-0024 example reproduced; schema ID `f247e1c8…60f3`, wire IDs `886b1941…207a` (v2) and `e0900f47…99db` (v1), set digest `570465ff…169057`; 15 vectors; 3, 3 and 8 malformed cases by cause | Self |
| Follow-up `5615cdb`: the Python check detects faults | Nine edits to copies of the set or contract: a vector byte, the unit, the maximum age, an unknown YAML line, a bad `bool` in a short payload, a valid "peer" case, a negative `uint32`, short float bits, no peer cases | Each exits 1 | PASS: nine of nine exit 1 with the intended message | Self |
| Follow-up `5615cdb`: the review fixes are load-bearing | Each new rule reverted in turn, then the affected suite run: the `bool` check for short and long payloads, the per-cause requirement, the failure on records outside `BEGIN` .. `END` and the float-width rule; separately, the ELF stripped with the listing guard kept | Each revert fails a test | PASS for the four reverted rules, each failing the intended test, and for the stripped ELF, which fails the AVR test. First recorded as five of five reverts: the guard itself was not reverted, and the second check below found that removing it failed no test. The second follow-up adds a test for it | Self |
| Follow-up `5615cdb`: format, lints, workspace, docs, ignored list | The commands above on the follow-up tree; tests counted with `cargo test --locked --workspace --exclude neuradix-python -- --list` | Clean; pass | PASS: fmt and clippy clean; 566 distinct tests passed (573 listed, 7 ignored), 0 failed, in 98 test binaries and doc-test suites; the log's 613 `ok` lines include 47 child-process lines; `cargo doc` clean; seven ignored tests | Self |
| Follow-up `5615cdb`: CI on this branch | Actions API: push run 49670504125 and pull-request run 49670511475 on `5615cdb` (PR #45) | All five jobs pass, and the build-test log carries `NRXV_INDEPENDENT_CHECK` and the host reports | PASS: five of five in each run. The push run's build-test log has `NRXV_INDEPENDENT_CHECK` (the runner's Python 3.14.4 derived the same identities), four `NRXV_HOST_CPP_REPORT` lines and one `NRXV_HOST_RUST_REPORT`; the AVR job's evidence line gives the 517 B frame sum | CI |
| Automated check of the follow-up | Two agents on `5615cdb`: one for code and tests, one for evidence and notes, each asked to show a resolution incomplete or a new claim false | Every finding resolved; new findings verified before they are applied | PASS: all 20 findings resolved, each with evidence; the agents also derived the identities with Neuradix's own functions over 11 contract variants and matched the Python check every time. Five new nits: the Python check was laxer than the parser and printed a raw traceback for a non-object file; it hashed non-ASCII contract text, whose escaping RFC-0024 does not pin; the listing guard had no test (above); two count wordings; two unwrapped lines. All are applied in the second follow-up | Automated |
| Second follow-up: tests | `cargo test --locked -p neuradix-embedded-codegen --test device_vectors -- --nocapture`; `--test avr`, with and without `-- --ignored --nocapture`; `--test mcu_nostd -- --ignored --nocapture`; `--test golden --test conformance` | Pass | PASS: 10, with five host reports; the new `soft_float_scan_refuses_blind_listings`, and 3 ignored tests with the frame sum still 517 B; 1; 2 and 4 | Self |
| Second follow-up: the Python check refuses malformed input | Eleven inputs: no vectors, a repeated vector or malformed case, an extra top-level or vector key, a repeated `format` key, a bad case name, a top-level list, a non-ASCII unit, a file that is not JSON, a missing file; then the nine edits above again | Each exits 1 with the `NRXV_INDEPENDENT_CHECK failed` line and no traceback; the fixture still passes | PASS: eleven of eleven, and the nine earlier edits still exit 1; the committed set exits 0 | Self |
| Second follow-up: the listing guard is load-bearing | The guard loop made empty, then the suite run; separately, the ELF stripped with the guard kept | Each fails a test | PASS: removing the guard fails `soft_float_scan_refuses_blind_listings`; the stripped ELF fails the AVR test, whose message says that `avr-nm` does not list `main`; the source compares equal afterwards | Self |
| Second follow-up: format, lints, workspace, docs, ignored list | As above, on the second follow-up tree | Clean; pass | PASS: fmt and clippy clean; 567 distinct tests passed (574 listed, 7 ignored), 0 failed, in 98 test binaries and doc-test suites, every result line reporting 0 failed; `cargo doc` clean; seven ignored tests | Self |
| Second follow-up: CI on this branch | Actions API: push run 49673106776 and pull-request run 49673122882 on `eff8920` (PR #45) | All five jobs pass | PASS: five of five in each run; the build-test log carries `NRXV_INDEPENDENT_CHECK`, the five host reports and `soft_float_scan_refuses_blind_listings`. Recorded in M02.05 | CI |
| Automated pull-request review | The repository's code-review bot on `eff8920`, after the pull request was marked ready | Findings considered before merge | Completed with no findings. An automated review, not the independent Contracts/runtime review. Recorded in M02.05 | Automated |
| `main` CI after PR #45 | Actions API: run 49729672082 on `01ea453` (push to `main`) | All five jobs pass | PASS: five of five jobs. Recorded in M02.05 | CI |
| AVR run-time stack; AVR vectors in a simulator; physical Uno vectors | Need a simulator or an authorised board, operator and procedure | n/a | NOT RUN. A simulator run would be labelled simulated, never physical. The board run belongs to M04.07 | n/a |
| Independent Contracts/runtime review | Not yet requested | n/a | NOT RUN | Contracts/runtime |

**Missing evidence:** the independent Contracts/runtime review of M02.04; vectors run on a physical
Uno and the selected 32-bit board, with measured stack and timing (M04.05 to M04.07); the native MCU
profile (WP-B04).

## M02.05 · WP-A04 · Require reserved permissions at live startup

Recorded 16 December 2026 against `main` at `01ea453`, the PR #45 merge. Its `main` CI run
49729672082 passed all five jobs. No other pull request was open.

**Scope.** High risk: authority, persistent state, devices and recovery. Trace every public path
through the host and embedded actuator adapters and the reservation module; reproduce the legacy
grant before the first reserved grant; require a durable generation reservation from the first live
grant on both adapters; keep offline callers on an explicit, documented compatibility path. Checks:
the brief's scenarios and regression commands, the CI steps for these crates, source mutations, the
workspace and an adversarial review.

**Delivered** ([WP-A04 live reserved startup](WP-A04-Live-Reserved-Startup.md)):

- `ExecutionMode::requires_reserved_generations()` in `neuradix-command-core`: `Live` is strict;
  `Simulation` and `Replay` are the offline compatibility path. It is an exhaustive match, so a new
  mode must choose its rule.
- `ActuatorAdapter::new` on the host (`crates/safety`) and embedded (`crates/embedded-core`)
  adapters takes its rule from the binding's mode. A live adapter refuses an unreserved permission
  from its first grant with `ReservationRequired`, before the control-time and generation checks,
  with no state change and no driver call. `new_reserved` stays strict in every mode. No signature
  changes and no new error variant.
- The firmware harness in `examples/embedded-actuator-target` drops `setup` and `install`, its
  unreserved live path. `guarded_actuator` shows the live refusal first and runs its walkthrough on
  the offline path.
- Tests: H15 to H24 and E24 to E31 cover the brief's scenarios on live `new`; the existing actuator,
  allocation, latch and harness suites now run on reserved tokens in Live mode, and the offline
  latch tests run on Simulation adapters with live counterparts. The note maps each scenario to its
  tests.
- Notes: the new WP-A04 note with the public paths, rule, migration table and residuals; WP-A04.4,
  both WP-A08 notes, the plan's A04 progress line and the embedded profile plan. M02.04 is now
  integrated on `main` at `01ea453` (PR #45), and its follow-up, review and `main` CI runs are
  recorded above. The capability register marks M02.04 integrated; M02.05 is not added before
  integration. The merged-state inventory is unchanged.
- Review follow-up: the four statements in three notes that still called M02.04 in review (the
  WP-A03 note, the tool prerequisites note and, twice, the Gate A note) now say it is integrated; the WP-A04 note's
  squatting consequence, rule 2 declaration, fixture wording and mutation counts are corrected; the
  embedded profile plan no longer says the adapter checks store qualification; the embedded WP-A08
  installation rule lists the reservation requirement; H15, H17, E24 and E26 check that a refusal
  leaves the evaluation clock and the held output unchanged, before and after a lease is installed;
  the embedded tests name their M02.05 scenarios instead of using letters. The host reservation
  suite's harness serialises store handles with child spawns, which fixes a race that predates
  this step (below).

**Rule 2 overlap.** The Embedded role, the proposed reviewer, owns M02.04, which changed five files
that this step also changes (the plan, this record, and the WP-A03, Gate A and tool prerequisites
notes). In M02.04's text this step only changes its status to integrated, records its runs and
replaces the next-step paragraph; its other edits there add M02.05's own entries. M02.04 is
integrated, so no pending change of the reviewer's is altered, although M02.04's independent review
is still open. The reviewer declares the overlap and, on this reading, can still take the review;
the platform lead can assign another reviewer otherwise. The WP-A04 note names the files.

**Migration.** Live callers that used `DriverPermission::new` move to the reserved startup routing in
WP-A04.4. Storage-less or remote live receivers are unsupported in Live until they supply a store
meeting contract C1 to C8, or run in Simulation or Replay. Deployments with earlier unreserved live
history provision above the legacy maximum and open their first reserved boot with
`RollbackDefense::Witness`. The note's migration table lists each case.

**Checks traced:** WP-A04 acceptance "Tests cover reboot/lease epoch" and ACC-05 "old leases cannot be
resurrected", at software level only: the restart scenarios run over a file store in two processes
(host) and a fault-injecting store (embedded), not on a board or qualified store. WP-A04 stays
partial.

**Verification.** Checks ran on the working tree based on `01ea453`, on Linux with Rust 1.94.1,
`RUSTFLAGS="-D warnings"` as in CI, and Python 3.13.18. The note gives the commands and results for
the reproduction, the brief's commands, the CI steps, the MCU build, `no_std`, the release fault
sweeps and the source mutations; they are summarised here.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #45 | Actions API, run 49729672082 on `01ea453` | All jobs pass | PASS, five of five | CI |
| Reproduce the gap | Two scratch tests, not committed, on `01ea453` and then on the change | Accepted before; refused after | PASS: both adapters accepted an unreserved first live grant and drove the driver on `01ea453`; with the change both refuse it | Self |
| Before migration | The existing suites with the source change only | The unreserved live fixtures fail | As expected: the host and embedded actuator suites, the allocation test, four latch tests, `guarded_actuator` and the harness `target_shaped_sequence` failed | Self |
| Brief's regression commands | `cargo test --locked -p neuradix-safety --test actuator --test reservation --test freshness`; `cargo test --locked -p neuradix-embedded-core --test actuator --test actuator_alloc --test reservation`; `cargo run --locked -p neuradix-safety --example reserved_startup` | Pass | PASS: 10, 25 and 17; 14, 1 and 31; "reserved startup verified" | Self |
| CI steps, MCU build, `no_std`, release fault sweeps | As listed in the note | Pass | PASS. The MCU build is compile evidence only | Self |
| Source mutations | In the working tree, each restored and compared byte for byte; 24 more by the review agents in scratch copies | Each fails a suite | PASS: every mutation failed at least one suite. Three passed one suite and failed another; the gaps found in `guarded_actuator` and the harness are closed. First recorded as 6 in the working tree: there were 5, and the final review could not reproduce two of the counts in the note, which mixed child-process re-runs and doctests. The follow-up recounts the five on one tree and adds more, below | Self and automated |
| Format and lints | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings` | Clean | PASS: both clean | Self |
| Workspace tests | `cargo test --locked --workspace --no-fail-fast --exclude neuradix-python`; counted with `-- --list` | Pass | PASS: 586 distinct tests passed (593 listed, 7 ignored), 0 failed, in 98 test binaries and doc-test suites, every result line reporting 0 failed; the log's 636 passes include 50 from helper tests run again as child processes (first recorded as 634 and 48: two result lines garbled by interleaved child output were missed, as the final review found). The 19 more than M02.04's 567 are H15 to H24, E24 to E31 and the harness test `live_new_refuses_unreserved_first_grant`. The seven ignored tests are unchanged | Self |
| Documentation build | `cargo doc --locked --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"` | No warning | PASS | Self |
| `neuradix-python` | Its test binaries run as an unprivileged user, because the sandbox refuses the resource set-up as root | Pass | 73 passed; 1 failed, `privileged_launcher_rejected`, which needs passwordless `sudo` that this sandbox lacks and CI provides. The crate is unchanged. CI runs it | Self |
| Claim inventory | `python3 tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md --self-test` | Pass | PASS: 30 of 30 mutations refused, 31 of 31 detector cases. The inventory is unchanged | Self |
| Links, whitespace and privacy | A scripted check of relative links and anchors in the 8 changed Markdown files; `git diff --check`; a search of the added lines for emails, names, currency symbols and URLs other than this repository's | No broken link; no output; none | PASS: 0 broken among 391 relative links and anchors; `git diff --check` clean; no match in 2,709 added lines | Self |
| Automated adversarial review | Three reviewers on `6fe088b` (source and authority paths; tests; evidence and documents), each followed by a verifier that tried to refute every finding | Findings verified before they are applied | PASS: the review ran and a verifier judged every finding. 13 findings, 11 distinct after merging two pairs reported by two reviewers each, all confirmed, none refuted. No path to a live driver without a reservation was found. Six minor: a refusal that inhibits the gate or advances its clock passed every suite, contrary to the documented "no state change"; the note overstated the squatting consequence (only `u128::MAX` blocks every later reserved grant); the embedded profile plan said the adapter makes a board wait for a qualified store, which the adapter does not check; four statements in three notes still called M02.04 in review; the note said rule 2 does not apply, but two files overlapped with M02.04 (the follow-up's own status fixes bring the overlap to five); and the next step's WP-A04 closing conditions were incomplete. Five nits: the mutation counts, the child-process count, the fixture wording and contract, the embedded WP-A08 installation rule, and scenario letters in the embedded tests. All are applied in the follow-up | Automated |
| CI on this branch | Actions API: push run 49738296265 and pull-request run 49738355975 on `6fe088b` (PR #46) | All five jobs pass | PASS: five of five in each run. The build-test log shows H15 to H24, E24 to E31, the harness test `live_new_refuses_unreserved_first_grant` and the `guarded_actuator` live refusal; the MCU job reports no provisioning feature or symbol | CI |
| Follow-up: changed tests | `cargo test --locked -p neuradix-safety --test actuator --test reservation --test freshness`; `cargo test --locked -p neuradix-embedded-core --test actuator --test actuator_alloc --test reservation`; the harness; `reserved_startup` and `guarded_actuator` | Pass | PASS: 10, 25 and 17; 14, 1 and 31; the harness 4; "reserved startup verified"; `guarded_actuator` shows the live refusal with 0 driver writes | Self |
| Follow-up: source mutations | Eleven changes, each applied in the working tree, then `neuradix-command-core --lib`, the `neuradix-safety` and `neuradix-embedded-core` targets and doctests, the MCU harness and three examples run; each file restored and compared. Distinct tests counted, doctests included, child-process re-runs not | Each fails tests | PASS, eleven of eleven. Live `new` not strict on the host: 7 tests fail and `guarded_actuator` exits with an error. On the embedded adapter: 15 fail, 2 of them in the harness. Simulation and Replay strict: 10 fail, one a doctest, and `guarded_actuator` and `embedded-propulsion` exit with an error. The reservation check after the lease installation: 11 embedded tests fail, 2 in the harness; on the host 9 fail and `guarded_actuator` exits with an error. A refusal that inhibits the gate (which advances its clock) or, before a lease is installed, advances the embedded pending clock: H15, H17, E24 and E26 fail; on `6fe088b` it failed nothing. Five narrower variants, added after the follow-up check: the host clock advanced on every refusal fails H15 and H17, and only with a lease installed fails H17; the embedded installed gate's clock fails E26, the pending clock E24, and an inhibit of the installed gate E26. The sources compared equal afterwards | Self |
| Follow-up: format, lints, workspace, docs | As above, on the follow-up tree | Clean; pass | PASS: fmt and clippy clean; 586 distinct tests passed (593 listed, 7 ignored), 0 failed, in 98 test binaries and doc-test suites; the log's 636 passes include 50 child-process re-runs; `cargo doc` clean. The follow-up adds assertions, not tests | Self |
| Follow-up: links, whitespace and privacy | As above, over the 11 changed Markdown files and the whole diff from `01ea453` | No broken link; no output; none | PASS: 0 broken among 415 relative links and anchors; `git diff --check 01ea453` clean; no match in 2,862 added lines | Self |
| Automated check of the follow-up | Two agents on the follow-up before its commit, one for code and tests and one for evidence and documents, each asked to show a resolution incomplete or a new claim false; both re-ran mutations in scratch copies | Every finding resolved | PASS after correction: 12 of 13 findings resolved and 1 partly (the rule 2 declaration understated this step's edits in the shared files). 8 new findings, 6 distinct after merging two that both agents reported. Two minor: a refusal that advanced the clock of an installed gate still passed every suite, because H17 and E26 refused before their next tick; and the review row above miscounted its own findings. Four nits: the rule 2 wording; "four notes" for four statements in three notes; the description of the inhibit mutation and "recounts all six"; a broken comment wrap. All are applied before this commit: H17 and E26 now refuse at a time later than their idle tick, which the narrower mutations above confirm | Automated |
| Host reservation suite under load | The suite's test binary run 12 at a time on 4 cores, on `01ea453` and on the follow-up tree before and after a harness fix; separately, run one at a time | No failure | FAIL before the fix, PASS after. One at a time, 0 of 200 runs failed. Under load, 10 of 300 runs failed on `01ea453` and 9 of 300 on the follow-up tree, each because a child's store open was refused as `Locked` (H6, H10, H20). A child forked by one test kept another test's directory lock until it exec'd. The harness now holds a process-wide gate for each test with a scenario directory and takes it around every other spawn; with it, 0 of 600 loaded runs failed. The code agent first saw this in about 1 of 23 runs. The race predates this step: H6 and H10 come from WP-A04.4, and CI has not shown it | Self |
| Follow-up: CI on this branch | Actions API: push run 49744801157 and pull-request run 49744807916 on `0e1ffbb` (PR #46) | All five jobs pass | PASS: five of five in each run. Recorded in M02.06 | CI |
| Automated pull-request review | The repository's code-review bot on `0e1ffbb`, after the pull request was marked ready | Findings considered before merge | Completed with no findings. An automated review, not the independent Embedded review. Recorded in M02.06 | Automated |
| `main` CI after PR #46 | Actions API: run 49768808183 on `da84f66` (push to `main`) | All five jobs pass | PASS: five of five jobs. Recorded in M02.06 | CI |
| Independent Embedded review | Not yet requested | n/a | NOT RUN | Embedded |

**Missing evidence:** the independent Embedded review of M02.05; a store qualified against contract
C1 to C8 on a board, and restart and power-loss tests on hardware (WP-B04 and WP-B05); attestation
of the live descriptor, which this step treats as trusted.


## M02.06 · WP-A08 · Bind a validated graph to runtime authority

Recorded 16 December 2026 against `main` at `da84f66`, the PR #46 merge. Its `main` CI run
49768808183 passed all five jobs. No other pull request was open.

**Scope.** High risk: authority and devices. Use graph resolution and configuration identities to
build a narrow trusted binding path; bind target, port, direction, mode, hardware identity and
permitted driver to the reviewed deployment; reuse the A04 grants; give no access to a graph role or
a component called Safety; keep physical dispatch unreachable from simulated or replayed inputs.
Checks: the brief's scenarios and regression commands, the new CI step, source mutations, the
workspace and an adversarial review. Scheduler enforcement stays with WP-B07 and physical
confirmation with WP-B04 and WP-B05.

**Delivered** ([WP-A08 graph-bound authority](WP-A08-Graph-Bound-Authority.md)):

- `GraphReport::actuator_paths()` in `neuradix-graph`: the declared command edges into components
  with the role `actuator`, only for a report with a resolved identity, as `DeclaredActuatorPath`
  values that only validation can build. No identity preimage or CLI envelope changes. One
  validation fix: a component with an empty `node` name, which the unknown-node check skipped, is
  now `missing-field`.
- The new host crate `neuradix-actuator-binding`. A `ReviewedDeployment` pins a resolved identity
  and approves actuator edges, each with mode, driver endpoint, hardware identity, reservation
  receiver and output limits. `bind` refuses an unresolved report, a changed identity, an
  undeclared edge and an edge aliased by another version or spelling of the same contract; `take`
  hands out each reviewed binding once; `BoundActuator::new` admits only the reviewed driver and
  builds a strict reserved adapter; its only grant takes a lease and a token from the reviewed
  receiver and forms the A04 reserved permission for exactly the bound binding.
- Tests: nine binding scenarios, eight named after the brief's scenarios (including simulated and
  replayed inputs, and delayed edges and instantaneous cycles) and one for review validation and
  single use, and three graph scenarios for the declared paths and for delayed edges and cycles, each
  run in a child process, plus documentation examples (one runnable, six compile-fail). The
  architecture test gives the crate a rule, refuses any other package that depends on it by any
  dependency kind, and checks that the simulation, recording, runtime and studio crates cannot reach
  it or `safety`; a new CI step runs the binding tests and the architecture test.
- Notes: the new WP-A08 note with the design, refusal table, compatibility and residuals; a
  Proposed RFC-0019 amendment (not adopted; reviewer Runtime); the plan's WP-A08 progress line; the
  host and embedded WP-A08 notes. M02.05 is now integrated on `main` at `da84f66` (PR #46), and its
  follow-up CI, automated review and `main` CI runs are recorded above. The capability register
  marks M02.05 integrated; M02.06 is not added before integration. The merged-state inventory's
  counts marker now states 23 packages and 18 crates, with a note; its rows are unchanged.

**Rule 2.** The proposed reviewer, the Runtime role, has no M02 change of its own, so no pending
change of the reviewer's is altered.

**Migration.** One manifest change: a component placed on `node: ""`, which validation used to
accept, is now `missing-field` and must name a declared node; no fixture or example did this. The
binding path is opt-in, and `neuradix-safety`, `neuradix-command-core` and the embedded adapter are
unchanged. Trusted setup that wants the graph check builds a `ReviewedDeployment` from its reviewed
record and uses `BoundActuator` in place of a directly constructed adapter. The reviewed record's
stored format is not fixed (WP-B02).

**Checks traced:** WP-A08 acceptance "A component labelled Safety cannot acquire actuator access
from its label alone" on the host binding path, and "Changing a resolved schema changes deployment
identity" and "A legal delayed control loop validates; an unqualified instantaneous cycle fails"
as they apply to binding. WP-A08 stays partial.

**Verification.** Checks ran on the working tree based on `da84f66`, on Linux with Rust 1.94.1,
`RUSTFLAGS="-D warnings"` as in CI, and Python 3.13.18. The branch CI and final-check rows ran on the
first commit, `59e9f50`; the follow-up re-ran the checks its changes affect.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #46 | Actions API, run 49768808183 on `da84f66` | All jobs pass | PASS, five of five (also recorded under M02.05) | CI |
| Brief's regression commands | `cargo test --locked -p neuradix-graph --test resolved_identity --test delayed_feedback`; `cargo test --locked -p neuradix-cli --test graph` | Pass | PASS: 7 and 7; 6. The `v2` and `v3` identity pins are unchanged | Self |
| New tests and CI step | `cargo test --locked -p neuradix-graph --test actuator_paths`; the CI step `cargo test --locked -p neuradix-actuator-binding` and `cargo test --locked -p neuradix-testkit --test architecture`, each under the step's 60-second `timeout` | Pass | PASS: 4 (three scenarios and their child entry); 10 (nine scenarios and their child entry) and 5 documentation examples; 10, two of them new | Self |
| Compile-fail examples | Each of the six snippets compiled separately in a scratch crate against the tree, and the five that depend on visibility or a missing trait also against a copy with that restriction lifted | Each fails for its stated reason, and only for it | PASS: `DeploymentBinding` is not `Clone` (E0277) and cannot be built by struct update (E0451); `BoundActuator`'s adapter is private (E0616) and it has no two-argument grant (E0061); a `DeclaredActuatorPath` field cannot be assigned (E0616) and its constructor is private (E0624). With `Clone` derived, the fields made public or the constructor made public, each of those five compiles. Stable rustdoc does not check error codes in `compile_fail`, so the snippets carry none | Self |
| Format and lints | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings` | Clean | PASS: both clean | Self |
| Workspace tests | `cargo test --locked --workspace --no-fail-fast --exclude neuradix-python`; counted with `-- --list` | Pass | PASS: 609 distinct tests passed (616 listed, 7 ignored), 0 failed, in 102 test binaries and doc-test suites, every result line reporting 0 failed; the log's 670 passes include child-process re-runs. The 23 more than on `da84f66` (593 listed there, counted again on that tree) are the 4 graph path tests, 2 graph compile-fail examples, the 10 binding tests and 5 binding documentation examples, and 2 architecture tests; one graph documentation example moved by three lines. The seven ignored tests are unchanged | Self |
| Documentation build | `cargo doc --locked --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"` | No warning | PASS | Self |
| `neuradix-python` | Its test binaries run as an unprivileged user, because the sandbox refuses the resource set-up as root | Pass | 73 passed; 1 failed, `privileged_launcher_rejected`, which needs passwordless `sudo` that this sandbox lacks and CI provides. The crate is unchanged. CI runs it | Self |
| Claim inventory | `python3 tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md`, then with `--self-test` | Pass | PASS: 33 rows, workspace 23 packages, 18 crates, 4 runnable examples, 1 cross-build harness; 30 of 30 mutations refused, 31 of 31 detector cases. Before the marker was updated the check failed on the counts, as intended | Self |
| Source mutations | 36 changes in a copy of the tree, each applied, run against the binding and graph suites and documentation examples (two against the architecture test) with warnings allowed, then restored; the copy compared equal to the working tree afterwards | Each fails tests | PASS, 35 of 36; one equivalent. Killed: the identity comparison, each of the three path-match conditions, the resolved-identity check, the hardware and receiver checks, the three duplicate checks, the identity format, `take` matching any target, the unreviewed list, the actuator limit, the name and port grammar, the safe-output check, an unreserved grant, a fixed Live mode, the reviewed slew rate and lower bound, paths including non-actuators, unsorted or sorted without the reference, paths without a resolved identity, the node taken from the source, the alias check, the alias check without its source condition, and the alias check comparing the reference in place of the identifier, an empty node accepted, a role-blind identity, a source checked only in the unreviewed list, a swapped accessor, an example depending on the crate and the simulation crate allowed `safety`. Equivalent: `ActuatorAdapter::new` in place of `new_reserved`, because the only grant forms a reserved permission and the adapter is private; it stays as defence in depth. Six first survived and are killed by tests added in this step: the slew rate, found in the first mutation round, and the lower bound, the reference sort key, the role-blind identity, the source-only match and a swapped accessor, found by the test reviewer below. The scripted run of the example dependency reused a stale test binary, so it was re-run by hand: only the new dependency test fails | Self |
| Links, whitespace and privacy | A relative-link and anchor check over the ten changed or new Markdown files (heading slugs and `<a name>` anchors); `git diff --check`; a trailing-space, tab and final-newline scan of the new files; a scan of the 2,820 added lines for e-mail addresses, currency amounts, URLs outside the repository, personal names, credential assignments and customer terms | No broken link; no output; none | PASS: 429 links resolved, none broken; `git diff --check` printed nothing; the new files have no trailing space, tab or missing final newline; the privacy scan matched nothing | Self |
| Automated adversarial review | Two rounds on the working tree before commit. First, three reviewers (code and bound bypass; tests, flakiness and CI; documentation and evidence against the measurement data); then two on the fixes alone (code and tests; documentation). Each reviewer was followed by a verifier that tried to refute every finding | Findings verified before they are applied | PASS: 14 findings in the first round and 5 in the second (3 distinct), all confirmed, none refuted, all applied before commit: the `explain command` panic on out-of-range instants (present on `40e1a4f`) fixed where the report is built, so earlier errors keep exit 1; tests for the corrupt-lineage diagnostic and every boundary of the reportable range; the default record and manifest caps in all six commands; the manifest-cap refusal over an existing destination, with the directory listing; a per-file source guard; the manifest-over budget corrected and re-measured; the mutation count; this table; four comment and wording errors | Self |
| Branch CI | Actions API, push run 49780737552 and pull-request run 49780760173 on `59e9f50` | All jobs pass | PASS, five of five in each; the new step "Graph-bound actuator binding regressions" ran and passed | CI |
| Final automated check | Two reviewers on `59e9f50` (code follow-up; docs and evidence), each followed by a verifier that tried to refute every finding; reviewers ran probes and mutants in scratch copies and reproduced the stated counts | Findings verified before they are applied | PASS: no code defect. The earlier fixes held under probes: unversioned, padded and other-version aliases; the receiver check before any write; whitespace-only nodes, which are `unknown-node`; renamed, build and dev dependencies on the crate; transitive reach from the recording crate. Eight low findings, all confirmed and all about wording, applied in the follow-up: the notes named only the simulation example among the example packages that use `safety` (also `minimal-depth-stream` and `python-worker`); the design said `ReviewedDeployment::new` checks the name grammar (`ReviewedActuator::new` and `PermittedDriver::new` do); the migration paragraph left out the empty-node change; a WP-A08 note still called M02.05 built; the mutation row's alias wording named a condition mutant that was not run; the summary row left out the Proposed RFC-0019 amendment; the "safety label" refusal case named no component; the tests bullet overstated how the scenarios are named. For the seventh, a review naming a second component with the role `safety` and no edge into the thruster is now refused as `PathNotDeclared`; with the path match ignoring the source and the two older source cases removed, that case still fails on its own, as does `label_only_claim_confers_nothing`, whose `Safety` has an edge into the thruster | Automated |
| Follow-up verification | One verifier on the follow-up diff, checking each new claim against the code, `cargo metadata`, the mutation log, the Actions API and the notes' history; it re-ran the source-blind mutant in a scratch copy | Findings verified before they are applied | PASS after fixes: the eight fixes and the new rows held, and the new case's graph is valid and refused as stated. Four low wording problems, applied in a second follow-up: the mutant sentence did not say that `label_only_claim_confers_nothing` also kills that mutant; the WP-A04.4 edit took the Live follow-up out of a list of what remained at PR #24, which made the list wrong about the past (only its status annotation changes now); the test file header still said every scenario is named after the A08 review focus; and "record-and-replay example" named no package (now `auv-depth-sim`, `minimal-depth-stream` and `python-worker`) | Automated |
| Follow-up re-checks, after each follow-up | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings`; `cargo doc --locked --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"`; the binding, graph, CLI and architecture tests above; the link, whitespace, privacy and inventory checks | As above | PASS: clean, and the test counts are unchanged, since the new case is in an existing scenario. Links over the eleven Markdown files the branch now changes: 446 resolved, none broken. The privacy scan over the 2,873 lines added since `da84f66` matched only the word "customer" in this table's own descriptions of the scan. Inventory as above | Self |
| Follow-up: CI on this branch | Actions API: push run 49783202011 and pull-request run 49783211526 on `8dcfc32`; push run 49784535751 and pull-request run 49784541469 on `da1fc8f` (PR #47) | All five jobs pass | PASS: five of five in each of the four runs | CI |
| Automated pull-request review | The repository's code-review bot on `da1fc8f`, after the pull request was marked ready | Findings considered before merge | Completed with no findings. An automated review, not the independent Runtime review | Automated |
| `main` CI after PR #47 | Actions API: run 49785917447 on `5d616ce` (push to `main`) | All five jobs pass | PASS: five of five jobs. Recorded in M02.07 | CI |
| Independent Runtime review | Not yet requested | n/a | NOT RUN | Runtime |

**Missing evidence:** the independent Runtime review of M02.06 and design review of the RFC-0019
amendment; the reviewed-deployment format and its authentication (WP-B02); graph execution and
delay enforcement (WP-B07); a binding for the embedded adapter; driver and hardware identity on a
qualified board (WP-B04 and WP-B05).

## M02.07 · WP-A05 · Bound extension resource use as a group

Recorded 16 December 2026 against `main` at `5d616ce`, the PR #47 merge. Its `main` CI run
49785917447 passed all five jobs. No other pull request was open.

**Scope.** High risk: processes, resources and recovery. Inspect `crates/python` and
`python/neuradix_worker.py`; keep the existing launch, heartbeat, timeout, process cleanup and
restart accounting; choose a measurable Linux process-tree budget for a worker and its children,
with a clear unavailable mode; document aggregated CPU and memory measurements and the supported
host assumptions; keep supervision off the local control path. Checks: the brief's scenarios
(blocked input, flooded or closed output, hang, descendant load, termination and failed restart;
total wait including cleanup under an external timeout; a failed launch consuming its budget
before Python runs; control continuity, platform limits, no leftover test processes and the
Python SDK suite), the regression commands, a new CI job, source mutations, the workspace and an
adversarial review. GPU limits, escaped-session containment, other operating systems and
deployment supervision with B07 stay open, as the M01 record keeps them.

**Delivered** ([WP-A05 worker tree budget](WP-A05-Worker-Tree-Budget.md)):

- In `neuradix-python`, an opt-in `TreeBudget`: a lifetime CPU budget for the whole tree,
  1..=86,400 seconds, and an optional memory limit, 16 MiB..=1 TiB. Each configured launch gets a
  fresh cgroup v2 leaf under an absolute, operator-delegated parent, made after the existing
  admission slot is taken, never adopting an existing name, held by a locked directory descriptor
  and limited to no sub-cgroups. The supervisor moves the waiting launcher into the leaf after
  `limits-v1` and before the start acknowledgement and verifies that the leaf holds only it, so
  Python never runs outside the leaf. CPU is checked on the caller's supervision thread at every
  session check and at most every 10 ms in the wait loops, with no new thread; memory is enforced
  by the kernel with no swap and a group OOM kill, and only the leaf's own `oom` event is
  attributed to the budget. Cleanup keeps the existing deadline and reserve and adds `cgroup.kill`,
  a wait for an empty leaf and inode-checked removal; whatever is unfinished goes to the existing
  bounded reaper, which holds the admission slot until the child and the leaf are both gone.
  `TreeSetup { stage, errno }` refuses a budget the host cannot apply, and
  `TreeBudgetExceeded { resource, usage }` with `WorkerFailure::TreeBudget` reports an exceeded
  one. Without a budget nothing changes. The launcher, the protocol and the Python SDK are
  unchanged.
- Tests: in `tests/tree.rs`, 3 default scenarios and 17 delegated ones, ignored by default because
  they need a delegated cgroup v2 directory. Each runs in its own process under a 10-second
  external timeout and prints one `NRX_TREE_EVIDENCE` line. `tests/tree_memory.rs` has 4 ignored
  memory scenarios that need the memory controller. The library adds 3 ignored and 5 default
  tests, one of them for the heartbeat failure mapping. A new CI job, *Python worker tree
  budget (delegated cgroup v2)*, on `ubuntu-24.04`, builds the operator layout with root-owned
  ceilings, runs the 24 ignored tests as the runner user, requires one evidence line per listed
  test and then fails on any leftover process or leaf.
- Notes: the new WP-A05 tree note with the design, unavailable mode, host assumptions, operator
  layout, stale-leaf procedure, local measurements, compatibility and residuals; a Proposed RFC-0018
  amendment (not adopted; reviewer Runtime); the plan's WP-A05 progress line; the earlier A05 notes;
  the WP-A01 tool prerequisites (a delegated cgroup v2 row and the 22 new ignored tests, 29 in
  all); the README test command. M02.06 is now integrated on `main` at `5d616ce` (PR #47), and its
  follow-up CI, automated review and `main` CI runs are recorded above. The capability register
  marks M02.06 integrated; M02.07 is not added before integration. The merged-state inventory's
  counts are unchanged: no package was added.

**Rule 2.** The proposed reviewer, the Runtime role, has no M02 change of its own, so no pending
change of the reviewer's is altered.

**Migration.**

| Change | Who is affected | Migration |
|---|---|---|
| New `WorkerError::TreeSetup` and `WorkerError::TreeBudgetExceeded` | Exhaustive matches on `WorkerError` | Add arms or a wildcard |
| New `WorkerFailure::TreeBudget` | Exhaustive matches on `WorkerFailure` | Add an arm |
| New public field `CleanupReport::tree` | Struct literals and patterns without `..` | Add `tree: None` or `..` |
| `WorkerError::Cleanup` also wraps a tree cleanup that was not `Removed` or whose `cgroup.kill` failed | Tree-configured workers only | Match the cause through `Cleanup`, as before |
| New types and builders | None | Additive and opt-in |
| Workers without a tree budget | None | Unchanged behaviour |

An operator who wants the budget delegates a cgroup v2 subtree as the WP-A05 note describes and
calls `WorkerConfig::with_tree_budget(parent, budget)?`. No stored data, CLI or no_std crate changes.

**Checks traced:** WP-A05 acceptance "Workers that never read stdin, flood stdout, close stdout
while remaining alive, hang or spawn children cannot indefinitely block the supervisor or grow
queues without bound. Recovery obeys the restart budget", for a tree-budgeted worker on Linux, now
including the CPU and memory its children use together and descendants that leave the process
group. WP-A05 and ACC-09 stay partial.

**Verification.** Checks ran on the working tree based on `5d616ce`, on Linux 6.18.44 with 4 CPUs,
Rust 1.94.1, `RUSTFLAGS="-D warnings"` as in CI, and Python 3.13.18. The sandbox runs as root, which the
launcher refuses, so the `neuradix-python` binaries ran as `nobody`, built from a copy of the tree
that compared equal to the working tree. This host is hybrid: its cgroup v2 hierarchy has the
`cpu.stat` interface but not the memory controller. The delegated runs used a stand-in for the CI
layout, a root-made subtree on that hierarchy with a supervisor cgroup and a `workers` directory
delegated to `nobody`, removed after each run. The branch CI row ran on `4c4a534`, the first
commit of this step.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #47 | Actions API, run 49785917447 on `5d616ce` | All jobs pass | PASS, five of five (also recorded under M02.06) | CI |
| CI on this branch | Actions API: push run 49810007193 and pull-request run 49810100401 on `4c4a534` (PR #48) | All six jobs pass; the new job prints one evidence line per ignored test and leaves nothing behind | PASS: six of six jobs in each run. Each new *Python worker tree budget (delegated cgroup v2)* job ran the 17 `tree`, 4 `tree_memory` and 3 library scenarios as the runner user, not root, printed `ignored tree tests listed: 24, evidence lines: 24`, and its leftover step found the subtree unpopulated with no leaf. The runners were Linux 7.0.0-1018-aws and 7.0.0-1020-azure, 4 CPUs, HZ=1000, systemd 255, pure cgroup v2. In each *fmt • clippy • test • doc* job the 469 result lines summed to 1,778 passes and 0 failures (245 of them child re-runs of scenario tests); both ran the default `tree` suite (3 passed, 17 ignored), the `TreeBudget` compile-fail example and `privileged_launcher_rejected`, which needs the runner's `sudo`, and listed the 4 `tree_memory` scenarios as ignored. CI values beside the local ones in the WP-A05 note. Two automated checkers compared every CI value in this section and the note against the job logs and found one wrong total and three overstatements, all corrected before commit | CI |
| Brief's regression commands | `timeout --signal=TERM --kill-after=5s 120s cargo test --locked -p neuradix-python`, its binaries run as `nobody`; `timeout --signal=TERM --kill-after=5s 30s python3 -B -m unittest discover -s python/tests -v` as `nobody` | Pass | 110 listed: 85 passed, 1 failed, 24 ignored. Library 18 (3 ignored), `worker` 4, `bounded` 23, `heartbeat` 17, `resources` 16 with `privileged_launcher_rejected` failing, `tree` 3 (17 ignored), `tree_memory` 0 (4 ignored), `platform` 0, the launcher 0, and 4 documentation examples. The failure needs passwordless `sudo`, which this sandbox lacks and CI provides; it is unchanged from M02.06. Python SDK: PASS, 6 | Self |
| Delegated tree scenarios | The 17 ignored `tree` scenarios with `--ignored --nocapture`, as `nobody` inside the stand-in subtree, five times | Pass, one evidence line each | PASS: 17 of 17 in each of the five runs, 17 evidence lines each. Covered: descendant CPU aggregated within 7.0 to 8.8 ms of the processes' own `getrusage`; the CPU budget enforced during a request, during the handshake and at an idle poll, detected 1.7 to 26.4 ms past the budget; an exit, and a closed stdout, after an exceeded budget reported as the budget; setsid escapees, nested children and a fork churn killed at shutdown; blocked stdin, flood, closed stdout and hang bounded; shutdown and drop removing the leaf; failed restarts charged with Python started once; a missing memory controller, a cgroup file and an unwritable parent refused before Python; a failed spawn removing its leaf; a supervisor pulled into the leaf, or unable to read its own cgroup, never killed; a replaced leaf reported lost and left untouched; local control continuing at a 5 ms cadence, largest gap 5.2 to 6.6 ms. Values in the WP-A05 note | Self |
| Total wait including cleanup | Each delegated scenario under a 10-second external timeout and each binary under `timeout 120s`; the waits measured from the call to its return, cleanup included | Within the configured total | PASS: blocked stdin and hang 201.4 to 202.5 ms and flood and closed stdout 2.4 to 3.0 ms under a 300 ms total with a 100 ms reserve; CPU enforcement returned after 0.50 to 0.55 s; every scenario checks its own bound | Self |
| Ignored library tests | `cargo test -p neuradix-python --lib -- --ignored --nocapture` as `nobody` in the stand-in subtree, three times | Pass | PASS: 3 of 3 each time. A leaf name is never adopted and a replaced name is reported lost and left untouched; attachment refuses a zombie, a missing PID and a second member; a deferred leaf holds its admission slot until removed | Self |
| Memory scenarios | The 4 ignored `tree_memory` scenarios | Pass in CI | NOT RUN here: the host's memory controller is on cgroup v1. Run anyway, each fails at once naming WP-A01, as intended. PASS in CI, 4 of 4 in both runs above: a 64 MiB budget exceeded by two 40 MiB children was killed as a group and reported as the memory budget after 24.8 to 41.7 ms, peak exactly 64 MiB; an OOM caused by a 64 MiB limit on the parent was reported as a plain exit, with no limit event on the leaf; 32 MiB under 128 MiB measured a 42.0 MiB peak with Python included and no limit event; a tree holding 1.02 GiB was removed 19.1 to 25.2 ms after shutdown, within the 100 ms reserve. Values in the WP-A05 note | CI |
| No leftover test processes | After each delegated run, the subtree's leaves and `cgroup.procs`, and a process listing for the fixtures | None | PASS: no leaf, no process and no fixture process after any run; the teardown removed the subtree | Self |
| Compile-fail example | The `TreeBudget` snippet compiled in a scratch crate against the tree | Fails for its stated reason only | PASS: E0616, the private field | Self |
| Format and lints | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings` | Clean | PASS: both clean | Self |
| Workspace tests | `cargo test --locked --workspace --no-fail-fast --exclude neuradix-python`, run as root, with `neuradix-python` run as above; counted with `-- --list` | Pass | PASS: outside `neuradix-python`, 609 distinct tests passed (616 listed, 7 ignored), 0 failed, in 102 test binaries and documentation-test suites, every result line reporting 0 failed; the log's 667 passes include child-process re-runs. The 616 are those recorded for M02.06: no other package's tests changed. `neuradix-python` as in the regression row | Self |
| Ignored tests | `cargo test --locked --workspace -- --ignored --list` | 29, each run in one required job | PASS: 31, the 7 earlier ones and the 24 new `neuradix-python` tests, which only the new job runs with `--ignored` | Self |
| Documentation build | `cargo doc --locked --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"` | No warning | PASS | Self |
| Claim inventory | `python3 tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md`, then with `--self-test` | Pass | PASS: 33 rows, workspace 23 packages, 18 crates, 4 runnable examples, 1 cross-build harness; 30 of 30 mutations refused, 31 of 31 detector cases | Self |
| Source mutations | 22 changes in a copy of the tree, each applied, run against the delegated `tree` scenarios and the library tests including the ignored ones, then restored | Each fails tests | PASS, 22 of 22. Killed: no `cgroup.kill`; the self-guard always false; the reaper without the self-guard; no sample in the receive loop; a 1 s sample interval; no sample at session checks; no inode check on removal; a deferred leaf released while busy; a tree cleanup not wrapped as a failure; a failed spawn keeping its leaf; no attachment; an existing name adopted; no populated wait; sub-cgroups allowed; `0` written to `cgroup.kill`; CPU never enforced; no membership check; no attribution at exit; the guard failing open; no attribution of a closed stdout; rollback without the inode check; no identity check on open. Five first survived and are killed by tests added in this step: the membership check (a second member is now refused) and exit attribution (a worker that exits after its tree exceeded the budget), found in the first round, and three of the four mutants of the review fixes below (closed-stdout attribution, and the identity checks on rollback and open). The closed-stdout mutant depends on timing: it was killed in three of three runs, and the fixed code passes whichever event comes first | Self |
| Links, whitespace and privacy | A relative-link and anchor check over the 16 changed or new Markdown files (heading slugs and `<a name>` anchors); `git diff --check`; a trailing-space, tab and final-newline scan of the new files; a scan of the added lines for e-mail addresses, currency amounts, URLs outside the repository, personal names, credential assignments and customer terms | No broken link; no output; none | PASS: 487 links resolved, none broken, including both links to this section; `git diff --check` printed nothing; the new files have no trailing space, tab or missing final newline; the scan of 3,712 added lines matched only the word "customer" in this row's own description of the scan | Self |
| Automated adversarial review | Four reviewers on the working tree before commit (kernel interface; worker and supervision; tests, harness and CI; contract and documentation), each followed by a verifier that tried to refute every finding. Reviewers did not run tests | Findings verified before they are applied | PASS: 10 findings, 8 distinct, all confirmed, none refuted, all applied before commit. Medium: the documents linked to a Delivery-Status section that did not exist yet (this section); two tests demanded `WorkerExited` where the same exit can be read first as `StdoutClosed`, as the existing suites allow (now either is accepted, through one helper). Low: the self-guard failed open, so an unreadable `/proc/self/cgroup` would have let cleanup or the reaper kill a supervisor inside the leaf (now it counts as inside; new scenario with no free descriptor); a closed stdout or broken pipe after a group OOM kill was not attributed to the budget (now it is; new scenario closing stdout at the budget); the rollback after a failed leaf set-up removed the name without checking its inode (now the inode is recorded at creation, checked on open and before removal; new unit test); the scenario count in the WP note was wrong; the documents said every refused launch is charged, which holds only for a replacement under the supervisor; `tree_usage()` after cleanup was called final when the leaf was not removed. Reported twice: the self-guard and the rollback, by the kernel and contract reviewers | Automated |
| Follow-up: CI on this branch | Actions API: push run 49812533194 and pull-request run 49812547091 on `e62bf61` (PR #48) | All six jobs pass | PASS: six of six in each run | CI |
| Automated pull-request review | The repository's code-review bot on `e62bf61`, after the pull request was marked ready | Findings considered before merge | Completed with no findings. An automated review, not the independent Runtime review | Automated |
| `main` CI after PR #48 | Actions API: run 49825152407 on `40e1a4f` (push to `main`) | All six jobs pass | PASS: six of six jobs; the delegated cgroup v2 job printed 24 of 24 evidence lines. Recorded in M02.08 | CI |
| Independent Runtime review | Not yet requested | n/a | NOT RUN | Runtime |

**Missing evidence:** the independent Runtime review of M02.07 and design review of the RFC-0018
amendment; a deployment layout under systemd and its supervision with B07; GPU limits; containment
of processes that leave the leaf; other operating systems, and kernels before 5.14 or other than
those measured (CPU on 6.18 and 7.0, memory on 7.0 only).

## M02.08 · WP-A06 · Bound all native recording entry points

Recorded 16 December 2026 against `main` at `40e1a4f`, the PR #48 merge. Its `main` CI run
49825152407 passed all six jobs. No other pull request was open.

**Scope.** High risk: untrusted input, resources and stored data. Inspect
`crates/cli/src/app/record.rs` and the bounded current-format loader in
`crates/cli/src/app/migrate.rs`; replace the unbounded native read in the shared path; trace
`record inspect`, `replay run`, `record export`, `explain command`, `studio timeline` and
`studio series` and any new callers; preserve legacy migration, MCAP behaviour, output atomicity
and diagnostics. Checks: exact-limit and one-over cases, malformed lengths, truncation, short reads
and valid files in all six operations; bounded rejection before a large allocation; unchanged
digests; an intact existing output on failure; regressions under `crates/cli/tests` and
`crates/record/tests`; the brief's regression commands; memory against a declared budget for
success and refusal; source mutations, the workspace and an adversarial review. The independent
reader is M02.09's; broader interchange and scale stay open, as the M01 record keeps them.

**Delivered** ([WP-A06 bounded native reads](WP-A06-Bounded-Native-Read.md)):

- In `neuradix-record`, `NativeRecording::from_file(file, probe, limits)`: a regular file longer
  than the byte cap is refused from its metadata before anything past the probe is read; anything
  else is read under the existing streaming bounds. `NativeReadLimits` gains a manifest cap,
  16 MiB by default (`with_max_manifest_bytes`), checked after the manifest is known to be present
  and before it is decoded. A read buffer that cannot grow is now `Io(OutOfMemory)`, not the byte
  limit. `from_bytes` is unchanged.
- In `neuradix-cli`, the shared `load` and `record inspect` read native input only through
  `from_file`, opening the file once and no longer rewinding native input, so it may come from a
  pipe; MCAP and unrecognized input are rewound as before. `--max-input-bytes` and
  `--max-records`, lower-only and native-only, on the six commands; `record migrate` reads through
  `from_file` too. `record inspect` counts records per channel in one pass; `explain command` reads
  each lineage channel id once and keeps only the nearest record, and its distance no longer
  overflows; in `neuradix-studio`, `Inspection::timeline` indexes the manifest once and summarizes
  each id once. Output is unchanged for every recording within the caps. `explain command` no
  longer panics (exit 101) on an instant its JSON report cannot hold: where the report is built,
  `--at` outside the signed or unsigned 64-bit range is a usage error (exit 2) and a chosen lineage
  record outside it an error (exit 1); every earlier error is unchanged. The panic is present on
  `40e1a4f` and was found by the adversarial review.
- Tests: `neuradix-record:bounded_native` 6 new (10 in all); new `neuradix-cli:native_bounds`
  (14) and, on Linux, `neuradix-cli:native_memory` (1); 5 new in `neuradix-cli:explain`; 1 new in
  `neuradix-studio:inspection`. The CI step *Legacy scalar recording migration regressions and
  bounded CLI* runs the new targets and `explain`, `studio` and `inspection` with timeouts.
- Notes: the new WP-A06 native read note with the design, compatibility, declared memory budget,
  measurements before and after, tests and residuals; a Proposed RFC-0015 amendment (not adopted;
  reviewer Runtime/test); the CLI specification's compatibility policy; the plan's WP-A06 line; the
  earlier WP-A02 and WP-A06 notes and RFC-0021 and RFC-0022, which said native reads were unbounded;
  the WP-A01 tool prerequisites (platform-only cases; no new ignored test or tool). M02.07 is now
  integrated on `main` at `40e1a4f` (PR #48): its follow-up CI, automated review and `main` CI are
  recorded above, the plan, A05 notes, RFC-0018 and tool prerequisites say so, and the capability
  register and README mark it integrated. M02.08 is not added to the capability register or the
  README's current limits before integration. The merged-state inventory's counts are unchanged:
  no package was added.

**Rule 2.** The proposed reviewer, the Runtime/test role, owns A07, whose step M02.10 has not
started, so no pending change of the reviewer's is altered. A07's replay consumes the readers
changed here.

**Migration.**

| Change | Who is affected | Migration |
|---|---|---|
| The six commands refuse native recordings over 256 MiB, 1,048,576 records or a 16 MiB manifest (exit 1) | Users of larger native recordings, which were read whole | Split the recording, or read it through the library with larger limits |
| `record migrate` refuses a manifest over 16 MiB | As above | As above |
| A buffer that cannot grow is `Io(OutOfMemory)`, not `ReadLimit`, in the library and every command including `record migrate` | Code or scripts that matched the limit under memory exhaustion | Match the I/O error |
| `NativeReadLimits` applies a manifest cap in `from_reader` | Library callers with manifests over 16 MiB | `with_max_manifest_bytes` |
| Where `explain command` panicked (exit 101) on an instant outside the signed or unsigned 64-bit range, `--at` is exit 2 and a chosen lineage record exit 1 | None: only the panic changes | None |
| New flags, `from_file`, the manifest-cap API and pipe input | None | Additive |

No stored data or no_std crate changes. The compatibility policy is in the
[CLI specification](../Neuradix_CLI_Command_Specification_v0.2.md).

**Checks traced:** WP-A06 acceptance "Peak memory is measured against a declared budget" for
native reads in the CLI, and the M01 acceptance "All six native entry points are bounded" and
"Memory stays within budget for success and refusal". "An independent reader agrees" and "No
message is lost silently" are M02.09's. WP-A06 and ACC-08 stay partial.

**Verification.** Checks ran on the working tree based on `40e1a4f`, on Linux 6.18.44 with 4 CPUs
and 15 GiB, Rust 1.94.1 and `RUSTFLAGS="-D warnings"` as in CI.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #48 | Actions API, run 49825152407 on `40e1a4f` | All jobs pass | PASS, six of six (also recorded under M02.07) | CI |
| Baseline on `40e1a4f` | The brief's regression commands before any change | Pass | PASS: `bounded_native` 4; `record` 9, `explain` 4, `studio` 3, `migrate` 6 | Self |
| Brief's regression commands | `cargo test --locked -p neuradix-record --test bounded_native`; `cargo test --locked -p neuradix-cli --test record --test explain --test studio --test migrate` | Pass | PASS: `bounded_native` 10; `record` 9, `explain` 9, `studio` 3, `migrate` 6 | Self |
| New targets | `cargo test --locked -p neuradix-cli --test native_bounds --test native_memory`; `cargo test --locked -p neuradix-studio --test inspection` | Pass | PASS: 14, 1 and 13 | Self |
| Six operations | `native_bounds`: valid files at the defaults and exactly at their size and record count; one byte, one record and `1 1` under; `u32::MAX` manifest and payload lengths; every truncation for `replay run` and 12 for all six against the library; files of 0, 1 and 6 to 11 bytes, a directory and a missing path; out-of-range flags; short reads through `/dev/stdin` in 1 to 7-byte writes; at the default caps, exactly 1,048,576 records and a manifest of exactly 16 MiB accepted by five commands and stopped by the MCAP writer's limits in export, one record or manifest byte more refused by all six | Each refuses with the library's message or succeeds with the same data | PASS | Self |
| Bounded rejection before a large allocation | `bounded_native`: a sparse file one byte over the default cap is refused with the offset still at the probe and no allocation of 64 KiB or more; `native_memory`: the six commands and `record migrate` refuse it under 64 MiB peak (measured 7.9 MiB, debug); release measurements in the note | Refused before reading | PASS: release peak 3.7 to 4.0 MiB, against 259.4 to 259.6 MiB before | Self |
| Unchanged digests | The pinned c8aa467 fixture's `source_digest` from `inspect` and `replay run` at the defaults and exact limits; library digest parity for every prefix and the CLI fixture | Equal | PASS. Export refuses the fixture's negative timestamps, as on `40e1a4f` | Self |
| Intact existing output | Export over an existing destination for each refusal class (input bytes, records, manifest bytes), `u32::MAX` lengths and the MCAP writer's message and manifest limits; truncations, short files and the sparse file with a new destination | Existing destination byte-identical, directory unchanged, no temporary file; no new destination created | PASS | Self |
| MCAP behaviour | `native_bounds`: MCAP results identical with and without the native flags, MCAP from a pipe still `Illegal seek`; `record` MCAP tests | Unchanged | PASS | Self |
| Memory budget | Release builds of this tree and of `40e1a4f` under GNU `time` on five recordings within the caps, through a file and a pipe, and six refusals (table in the note) | Within the declared budget | PASS: every case within; largest read-bound peak 579.0 MiB (640 MiB budget); `studio series` 1,621.1 MiB (2 GiB budget), unchanged from 1,621.0. A manifest over its cap padded to 268,094,082 bytes: 259.4 to 259.6 MiB in all seven commands, so it shares the 640 MiB budget (the first draft's 32 MiB budget for it was wrong; found by the adversarial review). Before: `explain command` on a 16 MiB manifest killed by the kernel at 13,630.8 MiB | Self |
| Output preservation | The old `explain command` and `Inspection::timeline` code run against the final tests | Only the overflow and range tests fail | PASS: old explain fails only `extreme_instants_do_not_overflow_the_distance` and `instants_the_report_cannot_hold_are_refused_without_a_panic` (where it panicked) and passes `an_unreportable_at_keeps_every_earlier_error`; the old timeline passes the `studio` and `inspection` tests | Self |
| Source mutations | 30 changes applied one at a time and run against the relevant targets, then restored; the tree compared equal to its saved diff after each batch | Each fails tests | PASS, 30 of 30. Killed: no size check; the size check off by one; out-of-memory reported as a limit; no manifest cap; the cap before the truncation check; the cap off by one; the probe dropped; the CLI reading unbounded; the CLI always seeking; never rewinding non-native input; ignored flags; an uncapped byte flag; `record migrate` without the size check; inspect scanning per channel; inspect counting every record; the old explain algorithm; ties to the last record; a later channel first; the old timeline; names from the last listing; the subtracted distance; a corrupt lineage record skipped; the loader's native read moved to another file; `--at` unchecked; the chosen instant unchecked; the reportable range one looser and one stricter at each end; a partial export file leaked when the MCAP writer cannot start. Two first failed to compile and were rewritten; two first survived (inspect counting every record, a later channel first), and the adversarial reviews showed four more would (a corrupt record skipped, the read moved, a looser chosen-instant check, the leaked partial file); all six are killed by tests added in this step | Self |
| Format and lints | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings` | Clean | PASS: both clean | Self |
| Workspace tests | `cargo test --locked --workspace --no-fail-fast --exclude neuradix-python`, as root; counted with `-- --list` | Pass | PASS: exit 0 in 21.4 s; 643 listed (616 before and 27 new), 636 passed, 7 ignored, 0 failed, in 104 test binaries and documentation-test suites, every result line reporting 0 failed (one interleaved with a child's output); the new targets' tests appear in the log. The log's 698 passes include child re-runs | Self |
| `neuradix-python` | Its test binaries as `nobody` from a copy of the tree that compared equal (later fixes touched only `neuradix-cli` and documents), because the launcher refuses root; the Python SDK suite as `nobody`; doctests | Pass, apart from the test below | PASS: library 18 (3 ignored), `worker` 4, `bounded` 23, `heartbeat` 17, `resources` 16 of 17, `tree` 3 (17 ignored), `tree_memory` 0 (4 ignored), `platform` 0; SDK suite 6; doctests 4. `privileged_launcher_rejected` failed because `sudo` needs a password for `nobody`, as in M02.07; CI runs it with passwordless `sudo`. This step changes nothing in the crate | Self |
| Ignored tests | `cargo test --locked --workspace -- --ignored --list` | 31, unchanged | PASS: 31; this step adds none | Self |
| Documentation | `cargo doc --locked --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"` | Clean | PASS | Self |
| Claim inventory | `python3 tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md`, then with `--self-test` | Pass, counts unchanged | PASS: 33 rows, workspace 23 packages, 18 crates, 4 runnable examples, 1 cross-build harness; 30 of 30 mutations refused, 31 of 31 detector cases | Self |
| Links, whitespace and privacy | A relative-link and anchor check over the 18 changed or new Markdown files; `git diff --check`; a trailing-space, tab and final-newline scan of the new files; a scan of the added lines for e-mail addresses, currency amounts, URLs outside the repository, personal names, credential assignments and customer terms | No broken link, no whitespace error, nothing private | PASS: 447 links, 0 broken; no whitespace error; no finding | Self |
| Automated adversarial review | Three reviewers on the working tree before commit (code and bound bypass; tests, flakiness and CI; documentation and evidence against the measurement data), each followed by a verifier that tried to refute every finding | Findings verified before they are applied | PASS: 14 findings, all confirmed, none refuted (one confirmed in part), all applied before commit: the `explain command` panic on out-of-range instants (present on `40e1a4f`) fixed; a test for the corrupt-lineage diagnostic; the default record and manifest caps in all six commands; the manifest-cap refusal over an existing destination; a per-file source guard; the manifest-over budget corrected and re-measured; the mutation count; this table; four comment and wording errors | Self |
| Follow-up: CI on this branch | Actions API: push run 49846439462 and pull-request run 49846462036 on `c5b53bf` (PR #49) | All six jobs pass | PASS: six of six in each run | CI |
| Automated pull-request review | The repository's code-review bot on `c5b53bf`, after the pull request was marked ready | Findings considered before merge | Completed with no findings. An automated review, not the independent Runtime/test review | Automated |
| `main` CI after PR #49 | Actions API: run 49888961616 on `a9ee98e` (push to `main`) | All six jobs pass | PASS: six of six jobs. Recorded in M02.09 | CI |
| Independent Runtime/test review | Not yet requested | n/a | NOT RUN | Runtime/test |

**Missing evidence:** the independent Runtime/test review of M02.08 and design review of the
RFC-0015 amendment; M02.09's independent reader and its check that no message is lost silently;
a points cap or streamed report for `studio series`; scale and interchange qualification under
ACC-08; other operating systems (the memory measurements and the Linux-only tests ran on Linux).

## M02.09 · WP-A06 · Qualify independent MCAP exchange

Recorded 16 December 2026 against `main` at `a9ee98e`, the PR #49 merge. Its `main` CI run
49888961616 passed all six jobs. No other pull request was open.

**Integration.** [PR #50](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/50) was merged as `a252d9b` on 17 December 2026 with its head at `e43e946`,
before the late-abort fix below; its `main` CI run 50023736299 passed all six jobs. The fix, its
review's changes and the checks recorded for them (the *final tree* results, and the rows from
*Late-record fix* on) are in the follow-up [PR #51](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/51), in review. Below, items marked
*(PR #51)* are in that pull request, not on `main`: there `exchange_memory` has its first five tests,
`mcap_memory` has no bisection, `memory.py` tolerates an abort within 3 MiB of a start-up floor,
the importer has no probes and `record inspect` prints a null digest for a projection refused for
memory.

**Scope.** High risk: untrusted input, resources and an interchange claim; 40% of the effort was
reserved for verification. Extend the existing independent fixture and memory checks to
representative raw and compressed chunks, several channels and encodings, schemas, and separate log
and publish times; round-trip a supported export through a genuinely independent reader; keep
unsupported data opaquely where promised or refuse it explicitly; and document limits separately
for streaming, archive and UI queries. Checks: malformed lengths, corruption, an unsupported
encoding, constrained memory and failed finalisation; workload, peak resident memory and budget for
every success and refusal; no silent message loss. Customer scale stays pending until observed.

**Delivered** ([WP-A06 exchange qualification](WP-A06-MCAP-Exchange-Qualification.md)):

- Fixtures from the official Python `mcap` 1.3.1 writer: six representative files (unchunked; seven
  raw chunks; seven LZ4 chunks with a data CRC, with the writer's default of none, and streamed with
  no summary; Zstandard, which is refused), each with 5 schemas, 8 channels, 3 metadata records and
  60 messages covering edge times, sequences and payloads, and `representative.json`, the
  generator's own record of their contents. `generate.py --memory` adds representative 8 and
  128 MiB workloads (LZ4, raw, Zstandard), a 32 MiB incompressible LZ4 workload, 200,000 tiny
  messages, a file whose one message index fills the record cap, a file whose largest record (a
  1.8 MB raw chunk) comes last *(PR #51)*, and corrupt, truncated and bad-length copies, with each workload's
  count, per-channel counts and digest.
- `neuradix-record` tests: `exchange` (12 cases, each in a child with a deadline, and the child's
  entry point: contents field by field and by digest; exact limits checked against the test's own
  counts; every truncation; every byte flipped three ways with a data CRC, and without one no
  accepted flip changing a message; malformed lengths inside chunks, LZ4 advertised sizes and
  oversized record lengths; chunk removal; dense message indexes; unsupported compression; the
  round trip; a failed import; a failed sink at every byte), `exchange_memory` (15 with a budgeted
  global allocator: the five reservation and peak tests; *(PR #51)* eight late cases that sweep the
  room left before work with no fallible path, each run in a child, one header declaring the whole
  record cap, and the child's entry point) and
  a unit test of the liblz4 mapping. `neuradix-cli:mcap_memory` (Linux): six commands just under
  and just over the default retained cap against declared budgets, an address-space sweep and
  *(PR #51)* a bisection of `record inspect` that requires a refusal's exact message.
- Harnesses: `memory.py` rewritten (every representative-workload success checked against the
  generator's digest and every CLI success by its record and per-channel counts, named
  refusals, address-space sweeps of the importer and the CLI from their measured floors in which
  *(PR #51)* an abort at any cap fails and the CLI's floor is taken from `record inspect`, one
  evidence line); `verify_export.py` extended (the representative round trip, 440 sink limits
  (438 partial files, all rejected), a 128 MiB round trip with failures and an output cap, and `record export` of a natively
  written recording checked against the documented mapping). The two examples gained the modes
  they drive.
- Library (`neuradix-record`, `mcap_import`): message-index arrays are bounded by the record cap,
  not the entries cap; the preflight checks their structure and they are kept as wire bytes without
  being parsed, and no longer charged 128 bytes per entry. A record over the record cap is the
  `record bytes` import limit. The archive's payload and index copies and its message and auxiliary
  lists, a decoded LZ4 chunk, a new schema's data and the projection's record list are reserved
  fallibly, and liblz4's own allocation failure maps to the same `Io(OutOfMemory)`. *(PR #51)* The
  allocations with no fallible path are admitted first by a probe: the importer grows the vendor
  parser's read buffer itself, and probes before every record but a message (covering the vendor's
  parse and an LZ4 decoder), before a new schema's table entry and before the projection's
  manifest parse, whose unknown fields are refused first. Small allocations without a fallible
  path remain, among them a malformed message's error text, which no probe covers (messages are not
  probed); see the note's residuals. An LZ4
  chunk advertising more than its blocks can hold is refused before its output is reserved, and a
  short one is malformed. A repeated schema is compared in place.
- CLI *(PR #51)*: `record inspect` reports a legacy projection refused for memory as an error
  ("invalid MCAP: recording i/o error: out of memory", as when an import is refused for memory),
  where it printed a null digest and succeeded.
- CI: the *Legacy scalar recording migration regressions and bounded CLI* step runs `mcap_memory`;
  the fixture step runs `memory.py --cli` and the export step `verify_export.py --workloads --cli`,
  each under a timeout.
- Notes: the new qualification note (profiles, unsupported data, damage detection, limits by use,
  round trip, constrained memory, measurements, migration, residuals, customer scale); the import
  note's limits; the fixtures README; RFC-0021's evidence. M02.08 is now integrated on `main` at
  `a9ee98e` (PR #49): its follow-up CI, automated review and `main` CI are recorded above; the plan,
  the A06, A02 and A01 notes, RFC-0015, RFC-0021, RFC-0022 and the CLI specification say so; and the
  capability register and README mark it integrated. M02.09 is marked integrated at `a252d9b` in the
  capability register and the README's current limits, with the late-abort fix in review in PR #51;
  the plan, the import and native-read notes, the fixtures README and RFC-0021 say so, and the CLI
  specification records `record inspect`'s refusal as in review. The merged-state inventory's counts are unchanged: no
  package was added.

**Rule 2.** The proposed reviewer, the Runtime/test role, owns A07, whose step M02.10 has not
started, so no pending change of the reviewer's is altered.

**Migration.**

| Change | Who is affected | Migration |
|---|---|---|
| A chunk with more than 4,096 messages of one channel (65,536 at any setting) was refused; its message index is now bounded by the record cap only | None: files are accepted that were refused | None |
| A record over the record cap is `ImportLimit { kind: "record bytes" }`, not `Mcap("... length exceeds limit")`, also above the 64 MiB ceiling and on a DataEnd or Footer | Code or scripts that matched the old message | Match the limit |
| An LZ4 chunk advertising more than its blocks can hold, or decoding short, is malformed, not `Io(UnexpectedEof)` | Code that matched the I/O error | Match the malformed-input error |
| A message index is no longer charged 128 bytes per entry: `retained_bytes()`, `accounted_bytes` and `record inspect`'s `retainedBytes` are lower for files with message indexes (92,818 to 85,138 for `representative-lz4`), and the retained cap admits more of them | Scripts that compare those figures | Expect the lower figure |
| A refused allocation for a new schema's data, the archive's copies and lists, a decoded LZ4 chunk or the projection's record list is `Io(OutOfMemory)`, not an abort | Callers under memory limits | Handle the I/O error; small allocations can still abort |
| *(PR #51)* The read buffer's growth, every record but a message, a new schema's table entry and the manifest parse are admitted by a probe first: a shortage is `Io(OutOfMemory)` where it aborted, and a probe asks for more than the work may use (up to about twice the largest record for the buffer), so an import that fitted with little room can now be refused | Callers under memory limits | Handle the I/O error; allow that address space |
| *(PR #51)* `record inspect` on a Neuradix-profile file whose legacy projection is refused for memory fails (exit 1, "invalid MCAP: recording i/o error: out of memory", as when an import is refused for memory); it printed `"digest": null` and succeeded | Scripts that run `record inspect` under a memory limit | Treat it as a refusal |
| *(PR #51)* A manifest with an unknown field is refused before its value tree is built; the outcome, `UnsupportedMcap`, is unchanged | None | None |
| *(PR #51)* A record's declared length, up to the record cap, is made resident at its first read, before its bytes arrive (a 17-byte file declaring the 4 MiB default peaks at 4,276,274 live heap bytes); near a cap a truncated file can be `Io(OutOfMemory)` rather than truncated | Callers with memory budgets, or that match the truncation error | Budget the record cap per import; handle either error |
| *(PR #51)* Peak RSS can be higher: streamed by about 1.2 to 1.4 MiB, depending on glibc's mmap threshold, and the CLI's `index-at-cap` query by about 600 KiB | Memory budgets set from earlier measurements | Re-measure, or keep a margin |

No stored data or no_std crate changes; within the limits, the CLI's only changes are the lower
`retainedBytes` and, under a memory cap, `record inspect`'s refusal. Details are in the
[qualification note](WP-A06-MCAP-Exchange-Qualification.md#library-changes-and-migration).

**Checks traced:** the M01 acceptance "An independent reader agrees", "No message is lost silently"
(relative to what the file records) and "Memory stays within budget for success and refusal" for
MCAP; the native entry points were M02.08's. An abort under an address-space cap is not a budget
overrun but is not an explicit refusal either. The late-record check below found one far above the
start-up floor; after the fix no sampled cap aborts the import, and small allocations without a
fallible path remain. WP-A06 and ACC-08 stay partial: the independent review and customer-scale
evidence are missing.

**Verification.** Checks ran on the working tree based on `a9ee98e`, on Linux 6.18.44 with 4 CPUs,
Rust 1.94.1, Python 3.13 with the pinned packages, and `RUSTFLAGS="-D warnings"` as in CI.
Measurements are debug builds. The late-record fix and its review's changes were checked in the
same environment on the working tree based on `e43e946`, the pull request's head before them; a
row's *final tree* results are from that tree as committed.

| Check | Command or method | Expected | Result | Reviewer |
|---|---|---|---|---|
| `main` CI after PR #49 | Actions API, run 49888961616 on `a9ee98e` | All jobs pass | PASS, six of six (also recorded under M02.08) | CI |
| `main` CI after PR #50 | Actions API, run 50023736299 on `a252d9b` (push to `main`) | All jobs pass | PASS, six of six | CI |
| CI on PR #50's head | Actions API: push run 49915807754 and pull-request run 49915818057 on `e43e946` (PR #50) | All six jobs pass | PASS: six of six in each run | CI |
| Follow-up: CI on this branch | Actions API: push run 50030092914 and pull-request run 50030615490 on `028a9e9`, the late-abort fix (PR #51) | All six jobs pass | PASS: six of six in each run | CI |
| Baseline on `a9ee98e` | The brief's commands in a separate worktree of `a9ee98e` | Pass | PASS: `import` 13, `mcap` 11, `writer` 11; both examples build; 643 workspace tests listed outside `neuradix-python` | Self |
| Brief's commands | `cargo test --locked -p neuradix-record --test import --test mcap --test writer`; `cargo build --locked -p neuradix-record --example mcap_import_memory --example mcap_export` | Pass | PASS: `import` 13, `mcap` 11, `writer` 11, as on the baseline; both examples build | Self |
| Fixtures regenerate | `generate.py --check --memory` with the pinned packages | Byte for byte | PASS: the committed fixtures and provenance match; the workloads and `expected.json` are written | Self |
| Exchange cases | `cargo test --locked -p neuradix-record --test exchange` | 13 pass (12 cases and the child entry) | PASS: 13, in 14 s in the workspace run. Neuradix's record, chunk and decoded-byte counts equal the test's own for all five supported fixtures; accepted flips without a data CRC as in the note, none changing a message | Self |
| Allocation refusals | `cargo test --locked -p neuradix-record --test exchange_memory -- --nocapture` | 5 pass; 15 on the final tree, every room of every late case ending in `Io(OutOfMemory)` or the expected outcome (the full success, or `UnsupportedMcap` for the unknown manifest field) | PASS: each listed reservation is `Io(OutOfMemory)` under its ceiling; a 16 MiB message index peaks at the record plus 25 KB streamed and two copies plus 26 KB archived; a 4 MiB schema sent four times peaks at 8,393,412 bytes, once beside the reader's buffer. Final tree: 15 in 13.5 s; the message index peaks at 16,860,260 bytes streamed and 33,625,424 archived, with the read buffer's probe, and the schema at 8,459,424; no late case aborted (rooms refused, the largest refused and the smallest that fit, in bytes: streamed message 148, 598,016, 602,112; archived message 291, 1,183,744, 1,187,840; metadata 145, 589,824, 593,920; LZ4 chunk 97, 98,304, 99,328; schema 146, 327,680, 331,776; summary offset 66, 65,536, 66,560; manifest 183, 6,029,312, 737,280, the two manifests swept together; unknown field 24, 6,029,312, 6,291,456); a header declaring the whole record cap peaks at 4,276,274 bytes and fails as truncated, and one byte more is the record limit at 86,040 | Self |
| Import memory and sweeps | `memory.py` with `--cli` | Every representative-workload importer success reproduces the generator's digest (the three unchanged M02.08 runs: exit status and peak; CLI: counts per channel) within its budget; refusals named, without a RESULT line; at the sampled caps from floor + 3 MiB no abort (on the final tree, at every sampled cap) | PASS: streaming 4,316 to 5,636 KiB within 64 MiB; archive 7,356 KiB (64 MiB) and 138,028 KiB (192 MiB); refusals 3,284 to 11,536 KiB, and 137,768 KiB archived; CLI 7,948 to 17,568 KiB within 64 MiB (7,948 the Zstandard refusal) and 66,680 to 67,100 KiB for the retained-cap refusals within 96 MiB. Importer floor 5 MiB: aborts only at 5 and 6 MiB (raw chunks, `index-at-cap`, incompressible LZ4); CLI floor 11 MiB: aborts only at 11 and 12 MiB on `index-at-cap`; every other cap a full success or an explicit refusal. Final tree, exit 0 in 116 s: streaming 4,384 to 6,940 KiB within 64 MiB; archive 7,216 and 30,092 KiB (64 MiB) and 137,848 KiB (192 MiB); refusals 3,324 to 11,656 KiB, and 137,844 KiB archived; CLI successes 12,140 to 17,616 KiB (64 MiB) and 34,996 KiB on `late-large-record` (96 MiB), refusals 8,116 to 17,624 KiB (64 MiB) and 67,016 to 67,100 KiB for the retained cap (96 MiB). Importer floor 5 MiB; CLI floor 11 MiB for `record inspect` of an empty file, as for `--version`. No abort at any sampled cap: `late-large-record` archived is refused up to 30 MiB and succeeds from 31, and the CLI's `record inspect` of it is refused up to 36 MiB and succeeds from 38 MiB, the next cap sampled | Self |
| Independent reader of exports | `verify_export.py --workloads --cli` | The official reader agrees; no partial file accepted | PASS: the five supported variants agree (7,459-byte outputs), Zstandard is refused with no output; of 440 sink limits, the 438 below the export's length leave partial files the reader rejects (191 at end of file, 247 otherwise), the limit at its length reports the failed final flush, and the one beyond it succeeds; 128 MiB round trip 5,232 KiB; `record export` matches the mapping, and a sequence above `u32::MAX` or a negative time leaves the destination as it was. Final tree: the same outcomes in 11 s, the round trip 5,280 KiB | Self |
| CLI query memory | `cargo test --locked -p neuradix-cli --test mcap_memory -- --nocapture` | Within 96, 256 and 512 MiB; capped runs succeed with the same output or refuse with "out of memory", except that `studio series` may abort, writing nothing, at a cap where `studio timeline` succeeded (a documented residual) | PASS: refusals 36,868 to 36,936 KiB, successes 39,648 to 40,116 KiB, `studio series` 145,180 KiB; under 16 and 32 MiB every command is out of memory, from 64 MiB all succeed except `studio series`, which aborts at 64 and 128 MiB after `studio timeline` succeeded there, as documented. Run again after the documentation review added the check that an aborted `studio series` writes nothing: refusals 36,704 to 37,044 KiB, successes 39,724 to 39,908 KiB, `studio series` 145,168 KiB, the same sweep outcomes, and the new check held at 64 and 128 MiB. Final tree, with the bisection of `record inspect` added: refusals 36,716 to 37,052 KiB, successes 39,852 to 40,076 KiB, `studio series` 145,544 KiB, the same sweep outcomes, and `record inspect` refused with "out of memory" under 44 MiB and complete, with the uncapped output, under 45 MiB | Self |
| Source mutations | Changes applied one at a time and run against the relevant test, then restored, the tree compared with its saved copy | Each fails a test | PASS, 16 of 16. Before the review fixes (11): archive copy, message push, decoded chunk and projection list made infallible; the liblz4 mapping removed; the record cap reported as malformed; message-index entries capped again; a partial index entry accepted (survived until the test was tightened); empty messages dropped; the chunk CRC ignored; the writer's finish ignoring its sink. After them (5): the message index parsed again (peak test, and `memory.py` aborts at floor + 3 MiB); a schema copied infallibly (SIGABRT); every schema copied before the comparison (peak 12,587,716 bytes); the LZ4 bound check removed; the short-read mapping removed | Self |
| Harness mutations | The same library mutants run through the Python harnesses | Each fails | PASS, 4 of 4: empty messages dropped (digest), the writer's finish (sink accepted), the chunk CRC ignored (refusal text), the message index parsed (address-space sweep) | Self |
| Format and lints | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings` | Clean | PASS: both clean, after one clippy finding (a type alias in `exchange.rs`); clean on the final tree | Self |
| Workspace tests | `cargo test --locked --workspace --no-fail-fast --exclude neuradix-python`, as root; counted with `-- --list` | Pass | PASS: exit 0 in 106 s; 663 listed (643 on `a9ee98e` and 20 new: `exchange` 13, `exchange_memory` 5, `mcap_memory` 1 and the `chunk.rs` unit test), 656 passed, 7 ignored, 0 failed, in 107 test binaries and documentation-test suites, every result line reporting 0 failed. The log's 730 passes include child re-runs. Final tree: exit 0 in 90 s; 673 listed (10 more in `exchange_memory`), 740 passes with child re-runs, 7 ignored, 0 failed, in 188 result lines (two of them interleaved with a child's output) | Self |
| `neuradix-python` | Its test binaries as `nobody` from a `git archive` copy of `139f937`, because the launcher refuses root; the Python SDK suite as `nobody`; doctests | Pass, apart from the test below | PASS: library 18 (3 ignored), `worker` 4, `bounded` 23, `heartbeat` 17, `resources` 16 of 17, `tree` 3 (17 ignored), `tree_memory` 0 (4 ignored), `platform` 0; SDK suite 6; doctests 4. `privileged_launcher_rejected` failed because `sudo -n` needs a password for `nobody`, as in M02.07 and M02.08; CI runs it with passwordless `sudo`. This step changes nothing in the crate. The documentation review found no saved log for this row or the next two, so all three were run again on `139f937` with their output kept, with these results. Not run again for the late-record fix: the crate does not depend on `neuradix-record` | Self |
| Ignored tests | `cargo test --locked --workspace -- --ignored --list` | 31, unchanged | PASS: 31; this step adds none. The same on the final tree (run after the documents were written, output kept) | Self |
| Documentation | `cargo doc --locked --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"` | Clean | PASS: no warning; 24 pages generated. The same on the final tree | Self |
| Claim inventory | `python3 tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md`, then with `--self-test` | Pass, counts unchanged | PASS once row A06.1's *Not established* names the unit tests in `chunk.rs`, which the check required: 33 rows, workspace 23 packages, 18 crates, 4 runnable examples, 1 cross-build harness; 30 of 30 mutations refused, 31 of 31 detector cases. The same on the final tree (run after the documents were written, output kept) | Self |
| Links, whitespace and privacy | A relative-link and anchor check over the 16 changed or new Markdown files; `git diff --check`; a trailing-space, tab and final-newline scan of the new files; a scan of the added lines for e-mail addresses, currency amounts, URLs outside the repository, personal names, credential assignments and customer terms | No broken link, no whitespace error, nothing private | PASS: 483 links, none broken; no whitespace error. Run again after the documentation review's fixes, over all 4,519 lines added since `a9ee98e`: the scan matched only the repository's own URLs, `$1` in a shell command, and the words "customer scale", "customer-scale", "customer system", "customer interview" and "customer terms". Final tree: 342 links in the five changed Markdown files, none broken; no whitespace error; the 1,149 lines added since `e43e946`, scanned after the last edit, matched only "customer scale", "customer-scale", "a password for `nobody`" and this row's own quotations of the earlier matches | Self |
| Design critique | Two automated reviewers of the plan (completeness; feasibility) before implementation | Findings considered | PASS: applied before implementation: the detection claims split by CRC coverage, a streamed variant, the message-index cap, UI refusal evidence and its 96 MiB budget, a CLI sweep, liblz4 failures mapped, the Python reader in file order, the round-trip envelope, and harness robustness (`python -I`, last line of `time`) | Automated |
| Automated adversarial review | Two reviewers on the working tree (library; tests, harnesses and CI), each followed by a verifier that tried to refute every finding | Every finding verified; only confirmed ones kept | PASS: 16 findings. Library: 4 confirmed and applied (high: the vendor parser expanded each message index into an uncharged vector, aborting under a cap; medium: schemas were copied infallibly before their charge; low: the abort exemption matched any allocation; an LZ4 size was reserved before it was checked), 1 confirmed in part (stale limits text, applied), and 1 refuted (impossible record lengths as malformed: MCAP lengths are u64 and records may be extended). The change for that one had been applied before its verifier ran, against the order intended, and was reverted. Tests: 9 confirmed and applied (CLI sweeps on a layout-dependent floor; `mcap_memory` accepting any error and any series abort; the window hiding a decoded-chunk regression, answered by the in-process test and documented; liblz4 coverage by layout, claim narrowed; child peaks floored at the parent's; the finish window checked against nothing; exact limits derived from Neuradix; CLI counts not per channel; the compressibility claim, with an incompressible workload added), 1 refuted (stale bad-length evidence, consistent after the revert) | Automated |
| A late large record under a cap | An official-writer file of 600 messages of 60,000 bytes in raw chunks of about 120 KB (two messages each; the writer's chunk size set to 64 KiB), then 30 more in one 1.8 MB chunk (37.9 MB), through `mcap_import_memory archive` under `RLIMIT_AS` from 34 to 46 MiB; found by the documentation review and run again here | Success or an explicit refusal at every cap | FAIL: `OutOfMemory` at 34 to 38 MiB, abort at 39 MiB ("memory allocation of 262348 bytes failed") and 40 MiB (2,098,784 bytes), `OutOfMemory` at 41 and 42 MiB, success from 43 MiB. The vendor read buffer grows, infallibly, when a record is larger than any before it. Recorded as a residual with a proposed fix; fixed after integration in the follow-up PR #51 (in review): see *Late-record fix* and the rows after it | Self |
| Automated documentation-claims review | Two reviewers of the changed documents, docstrings and comments against the code and the evidence logs, each followed by a verifier that tried to refute every finding | Every finding verified before its fix | PASS: 25 findings. Progress record (10): 8 confirmed and applied (constrained memory called an explicit refusal; a new cargo test's tools missing from the tool note; a stale WP-A02 sentence; 438, not 440, rejected partial files; the CLI peak range; the next step's closing conditions; this table's review row; an exchange time with no log and a privacy scan made before the last edits), 1 in part (detection and memory wording in the plan and the steps table, applied), 1 refuted (the three rows without logs, which were run again with the same results). Qualification (15): 13 confirmed and applied (high: Statistics do not detect a changed message, and the official writer's default unchunked file has no CRC over its messages; medium: the 3 MiB window presented as a bound, reproduced above; the every-offset sink check uses Neuradix's own importer; the lower `retainedBytes` missing from the migration; an abort workload left out; infallible maps inside this crate; low: identical chunked round-trip outputs; the README's workload list; 142, not 145, MiB; the harness docstring; Zstandard refusal at its first chunk; the shared liblz4 codec; 440 sampled partial files in the README and the note, really 438), 2 refuted (the import note's over-cap sentence, a known leftover of the reverted change, fixed while the review ran; the `studio series` stdout check, refuted only because its fix was already in the tree). Against the order intended, two fixes were made before their verifiers ran: the stdout check (kept, since it only adds an assertion) and the WP-A02 sentence (confirmed) | Automated |
| Check of the review's fixes | One reviewer of the fixes against the verdicts and the evidence, then a verifier | Every finding verified before its fix | PASS: 13 findings, 10 confirmed and 3 in part, none refuted, all applied after verification. Medium: the late-record file's chunks are about 120 KB (the 64 KiB was the writer's setting); missed occurrences of the digest and reject-mode corrections. Low: three M02.08 runs not digest-checked; tested versus untested fallible reservations; the review row's count; this row's order of fixes; the read buffer grows by doubling and can exceed the record cap; summary records have their own CRC; which workloads are swept; a stale docstring in `verify_export.py`; the sweep docstring and a test name (`an_archive_over_budget_is_refused_while_streaming_completes`); the PR description; a doubled word in the plan | Automated |
| Late-record fix | `mcap_import_memory archive` under `RLIMIT_AS` at every MiB on the 37.9 MB file above and on `late-large-record`, and `neuradix -o json record inspect` on `late-large-record`, on `e43e946`, on the fix before its review and on the final tree | Success or an explicit refusal at every cap | PASS: on the final tree, the 37.9 MB file is refused at every cap from 8 to 42 MiB and succeeds from 43 MiB (on `e43e946` it aborted at 39 and 40 MiB). `late-large-record`: the importer is refused from its floor, 5 MiB, to 30 MiB and succeeds from 31 MiB (it aborted at 28 MiB, 1,050,144 bytes, and 29 MiB, 2,100,288 bytes); the CLI is refused from 11 to 36 MiB and succeeds from 37 MiB (it aborted at 34 and 35 MiB). The fix before its review gave the same outcomes | Self |
| Low caps | `lowcaps.py`, a scratch script: the importer from its floor for 8 MiB on seven workloads, streamed and archived, and `record inspect` from the CLI's floor for 8 MiB on four | No abort | PASS: on the fix before its review and on the final tree, floors 5 and 11 MiB, no abort and no unexpected exit status | Self |
| Release build | `cargo test --locked --release -p neuradix-record --test exchange_memory`; the release importer archiving `late-large-record` under `RLIMIT_AS` | Pass; no abort | PASS: on the fix before its review, 11 of 11, and the importer refused from 4 to 29 MiB and succeeding from 30 MiB. Final tree: 15 of 15 with the same rooms as the debug run, and the importer again refused from 4 to 29 MiB and succeeding from 30 MiB, each success with the generator's digest; at 3 MiB the C library itself cannot load. Only these were run in release | Self |
| Peak RSS after the fix | GNU `time`: three runs each of three streamed workloads (incompressible LZ4, `dense-lz4`, `rep-lz4-128mib`) on `e43e946` and the final tree, with glibc's dynamic mmap threshold and with `MALLOC_MMAP_THRESHOLD_=131072`; two sessions of five runs each of `record inspect` on `index-at-cap` and of `--version`, on matching builds of `e43e946` and the final tree (the first session's figures were not saved) | The rise explained | PASS for streaming: with the threshold fixed the final tree peaked no higher (25 to 139 KiB lower on average), so the rise (about 1.2 MiB in these runs; 1,304 and 1,468 KiB between the final `memory.py` run and two runs before the fix) depends on the threshold; which freed allocation raises it was not traced. NOT ESTABLISHED for the CLI's `index-at-cap` query: it rose by about 600 KiB with the default threshold and about 300 KiB with it fixed, in both sessions; `--version` differed by about 30 to 330 KiB (in one session, with the threshold fixed, by more than `index-at-cap` rose), and the importer's archive of the file did not rise. Every peak stays within its budget | Self |
| Fix mutations | Scratch scripts applying each change to the fix and running `exchange_memory` (the final one builds with `-D warnings`, and a build failure counts as neither); the CLI change run against `mcap_memory` | Each fails a test | 14 of 15 caught on the final tree, one survivor explained, and the CLI mutant caught. Before the review: 6 of 6 caught (read-buffer admission removed, parse admission removed, chunk parse admission removed, manifest admission removed, metadata estimate zero, every probe empty). Final: 14 of 15 library mutants caught: read-buffer admission, parse admission and manifest admission removed; the metadata estimate zero; the schema entry probe removed; the probe only for records with a parse estimate; the manifest key check removed; the estimate without its text and map terms; the manifest factor 1, 32 and 48; the read-buffer probe empty or halved; the parse estimate halved. The LZ4 decoder dropped from the estimate survived, as expected: the 64 KiB slack covers its 32 KiB, which the review's verifier confirmed. An earlier run of the final script on the review's fixes, before the late cases were revised, left four mutants alive (parse admission removed, manifest admission removed, the estimate without its map terms, the manifest factor 32); the late cases were then revised and the mutants extended (the estimate mutant now also drops the text terms, after two forms that did not compile; the factor 48 added). `record inspect` returning a null digest on a refusal again fails `mcap_memory` at 42 MiB (run again with its output kept) | Self |
| Model of the read buffer | A scratch model of the pinned `RwBuf`, `LinearReader` and `Vec` growth driven by the importer's `ReadBuffer`: three seeds of 4,000 random files and 2,400 targeted cases each | No reallocation beyond what was admitted | PASS: none; at most about 8 KiB (8,207 bytes) touched beyond the largest record; a 17-byte prefix declaring 64 MiB touches 67,112,994 bytes, the documented residual (run again with its output kept). A mutant inserting more than it admitted was caught. Growing in doubling steps, as the review proposed, was modelled too: a variant that held with a lower bound of 9 bytes since the last record raised the 16 MiB message index's streamed peak from 16.86 to 27.9 MB, failing that test, so it was not adopted. The mutant and the doubling variant's results are from the session's transcript, with no saved log | Self |
| Automated review of the fix | Four reviewers (the read-buffer bound; parse paths; tests; harnesses and records), each followed by a verifier that tried to refute every finding | Every finding verified before its fix | PASS: 11 findings, 7 confirmed and 4 in part, none refuted. Confirmed and applied: an unknown manifest field's value tree exceeded the manifest probe; a new schema's table entry followed its copy unprobed; summary records with no parse estimate were not probed; the test module's claim that the probes' slack covers what remains infallible and the note's that a successful probe guarantees the work fits (both false; an abort was reproduced at a new schema's table entry after its copy); rooms within the probes' slack could not detect a small estimate (the late cases now sweep the room); the CLI's sweep floor taken from `--version`; the stale missing evidence here. In part: the read buffer is made resident at a record's declared length (documented, with the rejected alternative); `record inspect` reported a refused projection as a null digest (now an error); its rendering has no fallible path (pre-existing, a residual); a `__pycache__` left in the fixtures directory (deleted, never staged). The fixes were drafted in a separate worktree while the verifiers ran and applied after their verdicts | Automated |
| Automated documentation review of the fix | Two reviewers of the changed records, notes and comments against the evidence logs and the code (progress record; notes and comments), each followed by a verifier that tried to refute every finding | Every finding verified before its fix | PASS: 28 findings, 17 confirmed, 9 in part and 2 refuted; all but the refuted applied after verification. Among them: 740, not 738, passes in the workspace log (two result lines interleaved); a malformed message's error text called covered by the slack; the CLI's `index-at-cap` remainder and the streamed mechanism stated beyond the evidence; the probe formula and the single step's advantage stated too broadly; a missing migration row for the read buffer made resident at the declared length; the mutation survivor left out of the note; and results without a saved log, answered by running again with output kept: the CLI mutant, the model, the ignored-test list, the claim inventory, the release sweep with each success's digest checked, and the late-record sweeps on the final tree. Refuted: the CLI mutant's 42 MiB, by its new log, and the late-record citations, which hold on the final tree | Automated |
| One refusal message | After PR #50 merged: `record inspect`'s projection refusal now prints the `RecordError` itself, and the bisection asserts the whole message. `cargo test --locked -p neuradix-cli --test mcap_memory -- --nocapture` with `RUSTFLAGS="-D warnings"`, then again with the projection's earlier message restored | Pass; the restored message fails | PASS: refused under 44 MiB and complete under 45 MiB, 1 passed in 27.7 s; with the earlier message, failed at 42 MiB ("invalid MCAP: out of memory"). The whole `neuradix-cli` suite, clippy and fmt also passed before the assertion was added | Self |
| Automated review of the integration record | Two reviewers of the records written after PR #50 merged (status against git and the Actions API; claims against the code and logs), each followed by a verifier that tried to refute every finding | Every finding verified before its fix | PASS: 12 findings, 8 distinct (four reported by both), 8 confirmed and 4 in part, none refuted; all applied after verification. Among them: the late-record row said the abort was fixed before integration (it was fixed after, in PR #51); the import note and fixtures README credited the fix to M02.09 as integrated; the Delivered list and migration rows did not mark what is only in PR #51; the README understated `main`'s near-floor aborts; the plan still listed M02.09's reader as remaining; the register's heading said *qualified* | Automated |
| Independent Runtime/test review | Not yet requested | n/a | NOT RUN | Runtime/test |
| Customer-scale workloads | Not observed | n/a | NOT RUN: pending, see below | Product owner |

**Missing evidence:** the independent Runtime/test review of M02.09 (and of M02.08 with its RFC-0015
amendment); customer-scale workloads, which the M01 product owner is to supply from the reference
system or a customer interview, rerun as the [qualification note](WP-A06-MCAP-Exchange-Qualification.md#customer-scale-pending)
says; release builds and other operating systems; a points cap or streamed report for
`studio series`, which can still abort under a cap its loader fits in; a fallible path for the
allocations that can still abort: a malformed message's error text (small), and `record inspect`'s
copy and rendering of channel and metadata maps (about six times the metadata's size under
`--output json` for control characters); the cause of about 300 KiB of the CLI's higher peak on `index-at-cap`; Zstandard and
other compression.

## Next step

M02.02 is built with all its follow-ups. It closes when the independent Platform-lead review of
M02.01 and M02.02 is complete; then reconcile the notes that still call the optional-tool audit
open or partial (listed under M02.02). M02.03 is integrated, and RFC-0024 is Proposed. WP-A02 stays
open until the independent Embedded review and adoption through design review; M02.11 and the M02
decision record its status. M02.04 is integrated; WP-A03 stays open until physical Uno vectors,
measured stack and timing, and an independent review. M02.05 is integrated; WP-A04 stays partial
until the independent Embedded review, a qualified board generation store and board integration,
the rig's physical safe response, and timing and resource evidence. M02.06 is integrated,
and its RFC-0019 amendment is Proposed; WP-A08 stays partial until the independent Runtime review,
adoption of the amendment through design review, the reviewed-deployment format in the WP-B02 lock
manifest, scheduler enforcement in WP-B07, a binding for the embedded adapter, and board driver
qualification in WP-B04 and WP-B05. M02.07 is integrated, and its RFC-0018 amendment is
Proposed; WP-A05 stays partial until the independent Runtime review, adoption of the amendment
through design review, GPU limits, containment of processes that leave the leaf, other operating
systems and deployment supervision with WP-B07. M02.08 is integrated, and its RFC-0015
amendment is Proposed. M02.09 is integrated (PR #50, `a252d9b`), and its late-abort fix is in
review (PR #51); WP-A06 and ACC-08 stay partial until the
independent Runtime/test review of M02.08, M02.09 and that fix, adoption of the amendment through design
review, customer-scale workloads from the M01 product owner, a points cap or streamed report for
`studio series`, release builds and other operating systems, and the broader interchange and scale qualification that the M01 record leaves to ACC-08
with WP-C06. Once PR #51 merges, record
its `main` CI and mark the fix in the capability register, the README's current limits and the CLI
specification. The next step
is **M02.10 · WP-A07 · Distinguish verification and execution**: inspect
`crates/runtime/src/replay.rs` and `crates/cli/src/app/record.rs`; preserve replay run digest
semantics; document the three operations clearly; expose one pinned program regression through
shared services, with a reviewed CLI migration if the contract permits; and capture program,
configuration, input, seed, clock and tolerance identity.
