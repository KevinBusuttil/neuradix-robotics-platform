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
| M02.02 | WP-A01 · Make unavailable checks visible | PARTIAL: follow-ups M02.02b and M02.02c open | Integrated on `main` at `96e9e79` (PR #40) | Evidence pending: independent Platform-lead review | Platform lead, to be named | M02.02a |
| M02.02a | WP-A01 · Inventory self-test mutation dropped | Built | In review on branch `claude/modest-clarke-leqhcd` | Evidence pending: independent Platform-lead review | Platform lead, to be named | M02.02b |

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
- **M02.02c · Recording-tool checks under optimisation:** replace the bare `assert` checks in
  the three recording scripts with checks that exit non-zero under `python -O`.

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
| CI on this branch | Run by the pull request's CI | Pass, with 30 of 30 in the inventory job | See the pull request | CI |
| Automated review | Two automated Claude reviewers. One covered the code, the controls and any remaining silent-loss path. The other checked every changed documentation statement against the code, Git and CI. | No blocker or major | Met: 1 distinct finding, minor, reported by both. The new code comment said only the merge's position could reject the mutation, but row `BASE.CODEC` also names PR #7, so the check reports a second problem; the self-test still requires the position problem. The comment was corrected, and one sentence of the inventory method text made exact. They reproduced every result in this table, found no remaining path where a mutation is dropped silently, and confirmed that every inventory job since PR #37 merged printed 29 of 29. Not re-reviewed after the fix. | Automated, not the Platform lead |
| Independent Platform-lead review | Not yet requested | n/a | NOT RUN | Platform lead |

**Missing evidence:** an independent Platform-lead review of the change. To rerun, check out the
branch with its full history and run the commands above.

## Next step

**M02.02b · WP-A01 · MCU allocator scan**: capture the `llvm-nm -u` output before the allocator
check in `tools/ci/mcu_actuator.sh`, so that a failing `llvm-nm` aborts instead of reading as a
pass. Then M02.02c. M02.02 closes when both are done and its independent review is complete.
Then **M02.03 · WP-A02 · Finish the wire decision**.
