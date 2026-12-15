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
| M01.01 | Draft an offer someone can evaluate | Built | In review, branch `claude/modest-clarke-leqhcd` | Evidence pending: product-lead review and customer interviews | Product lead, to be named | M01.02 |
| M01.02 | Specify one measurable reference system | Built | In review, branch `claude/modest-clarke-leqhcd` | Evidence pending: owner selection and approvals | Platform lead and test/control owner, to be named; product owner confirms | M01.03 |
| M01 | Milestone decision | n/a | n/a | Open, see below | Product owner, to be named | n/a |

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
| Links and anchors | Scripted check of relative targets and heading anchors | PASS, 0 broken | Self |
| Privacy | Search for currency symbols, organisation and person names, emails and URLs | PASS | Self |
| Scenario trace arithmetic | Recomputed, in a script, the 27 numeric cells of the section 7 trace, the 2 absolute delays, the timer wrap and the drift example | PASS, 31 values | Self |
| Recorder channel count | Counted the inputs listed in section 2 | PASS, 19 | Self |
| Review round 1 of `4b0b141` | Two lenses: compliance and measurement; safety, authority and claims | 39 findings: 1 blocker, 24 major, 14 minor. Applied in `2c34312`. The blocker was an unexpected restart after a stop-chain reset. | Automated, not the owner |
| Review round 2 of `2c34312` | Fix confirmation of round 1, and a fresh regression pass checked against the integrated gate code | Round 1: 31 resolved, 8 partial. New: 1 blocker, 11 major, 17 minor, some overlapping. All checked against the code and documents and applied in this revision. The blocker was a restart after an RP2040 reboot, because a RAM latch does not survive it. | Automated, not the owner |
| Review round 3 of this revision | Fix confirmation of round 2 | NOT RUN: in progress | Automated, not the owner |
| Product-lead review | Not yet requested | NOT RUN | Product lead |
| Owner approval of the specification | Not yet requested | NOT RUN | Product owner, platform lead, test/control owner and safety approver |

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
  - Restart after any latch needs a local start input, never an Edge message.
- The trusted boundary and a separate flashing mode.
- Ownership, access and 19 unresolved decisions.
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
  flashing mode they will use.
- **ACC-16:** no claim of support for any board, rig or adapter.

**Verification.** The final checks ran on the working tree based on `2c34312`.

| Check | Method | Result | Reviewer |
|---|---|---|---|
| Whitespace | `git diff --check` | PASS | Self |
| Links and anchors | Scripted check of relative targets and heading anchors | PASS, 0 broken | Self |
| Scenario trace arithmetic | Recomputed, in a script, the 27 numeric cells of the section 7 trace, the 2 absolute delays, the timer wrap and the drift example | PASS, 31 values | Self |
| Recorder channel count | Counted the inputs listed in section 2 | PASS, 16 | Self |
| Independent review of `4b0b141` | Two lenses: compliance and measurement; safety, authority and claims | 39 findings: 1 blocker, 24 major, 14 minor. All verified and applied. The blocker was an unexpected restart after a stop-chain reset. | Automated, not the owner |
| Re-review of the revision | Fix confirmation and a fresh regression pass | NOT RUN: in progress | Automated, not the owner |
| Owner approval of the specification | Not yet requested | NOT RUN | Product owner, platform lead, test/control owner and safety approver |

**Missing evidence:**

- The owners' selection of the reference application.
- Named owners for each role in section 10.
- Approved limits, envelope, calibration, repeat counts and maximum report wait.
- An approved hardware stop chain, local start input and restart prevention, with the safe state,
  stopping time, watchdog timeout and procedure.
- Board revisions and component identities from section 3, recorded at bring-up.
- Rig and board access.

To rerun, the owners answer the unresolved decisions in section 11. M01.02 is then revised once,
and the answers are recorded in M01.03.

**Follow-up outside this step:** the capability register and the docs index still list the WP-A02.5
reference gateway as proposed and not merged, although PR #34 merged it. Reconcile them separately.

## M01 decision: open inputs

The [M01 decision](../../Neuradix_Claude_Code.md#m01-decision) needs an accountable product owner
to confirm each of the following. Record only a private evidence reference here.

| Input | Status |
|---|---|
| Buyer role | Not confirmed |
| Recurring fault | Not confirmed |
| Current cost or time baseline | Not confirmed |
| Access to the named rig and boards | Not confirmed. The rig is proposed in M01.02 but not selected. |
| Operator: the person who runs the named rig or machine during trials, as distinct from the brief's evidence-supplying engineer | Not confirmed |
| Budget holder | Not confirmed |

M01 stays open. M02.01 can proceed independently, because it reproduces repository state and needs
no customer confirmation.

## Next step

**M01.03 · Review the opportunity and start the evidence register.** No attributable discovery
evidence exists yet. M01.03 therefore records the decision with its missing inputs and keeps the
offer provisional. It should not keep rewriting a pending decision. M02.01 is independently
actionable in parallel. `main` CI stays red until this branch's interpreter pin merges.
