# M01 decision record and evidence register

**Status:** Decision pending (M01.03, 15 December 2026). The
[design-partner brief](M01-Design-Partner-Brief.md) stays provisional and the
[M01 decision](../../Neuradix_Claude_Code.md#m01-decision) stays open. An automated session prepared
this record. Neither the product lead nor the product owner has reviewed it.

## 1. Decision

**Question.** Has an accountable product owner confirmed every input in section 3, as the M01
decision requires? There are three possible outcomes:

- **Pending:** some inputs are not yet confirmed.
- **Proceed:** all inputs are confirmed. M01 can then close at the product lead's milestone review.
- **Stop or change segment:** every candidate in a discovery round hits an uneconomic finding
  (section 9), or the product owner decides to stop or change segment, with a dated reference.

The review offer does not wait for M01 to close. It follows section 9 and needs neither the trials
operator (MI-7b) nor the rig (MI-8). Making an offer still needs the product owner's authority.

**Outcome on 15 December 2026: pending.** No attributable evidence exists for customer interest, a
baseline or equipment access. The offer therefore stays provisional and M01 stays open. This record
gives no authority to contact customers, quote, buy equipment or start trials.

**Rule for later runs.** A run that brings no new evidence or owner decision cites this record and
changes nothing. For each batch of new input:

- **Evidence:** add its rows to section 4 and update the status column of section 3. One
  candidate's uneconomic finding is recorded this way. It ends the offer for that candidate only.
- **Owner decisions:** record each one with a dated reference. Named role holders go in section 5,
  acceptance of the proposal in section 7, and answered decisions in section 8. Where a decision
  confirms an input, also update the status column of section 3.

Revise this section only for the Proceed or Stop outcome.

## 2. Reconciliation with what actually exists

The repository, its issues and pull requests, and the inputs supplied to these sessions were
searched on 15 December 2026.

| Item | M01.01 and M01.02 assume | Actually available | Effect |
|---|---|---|---|
| Discovery notes | Screening and interviews use the [interview guide](M01-Interview-Guide.md) | None recorded, supplied or referenced | The problem statement is a hypothesis |
| Customer interest | Commitment signals from the guide | None | Offer provisional |
| Baseline | A [baseline sheet](M01-Baseline-Measurement-Sheet.md) filled from the buyer's records | Only the blank sheet and a hypothetical example | Neither purchase test can be computed |
| Offer scope | A remote review of the buyer's existing records. It needs no rig and no Neuradix software. | Unchanged | Customer discovery does not wait for the rig |
| Owner | An accountable product owner | The [Manufacturing note](../integrations/Neuradix-Manufacturing.md) records a product and architecture owner. No M01 role is confirmed. | See MI-1 |
| Reference rig | The [specification](M01-Reference-System-Specification.md#3-components-and-identities-to-record) proposes the conveyor, an Uno R3, a Raspberry Pi Pico, Linux Edge, two encoders, sensors S1 to S3, a motor and driver, a recorder, a stop chain and the other items in its section 3 | None selected, bought or accessible. No machine is attached to these sessions. | The rig affects demonstration and later trials only |
| Build equipment | Compilers for the boards | GitHub-hosted CI builds the Uno codec ABI and cross-compiles the actuator core for `thumbv6m-none-eabi` (the RP2040's core), `thumbv7em-none-eabihf` and `riscv32imc-unknown-none-elf` | Builds only, never hardware evidence |

The brief and the specification agree. The brief's three causes are a subset of the five cases in
the [cause-separation notes](M01-Cause-Separation-Notes.md), and the specification measures all
five. The offer and the rig are two separate tracks. The offer needs customer evidence. The rig
needs a selection, parts, a custodian, an operator and a safety approver.

## 3. Missing inputs

MI-1 comes first. Company management names the accountable product owner, who then confirms
MI-2 to MI-8, each with private evidence behind it. Git records only the evidence reference, never
the evidence itself. An input is confirmed only by evidence that section 4 allows to confirm it, or
by a dated owner decision recorded as an `EV-nnn` reference: naming the role holder for MI-1 and
MI-7b, and the application selection in MI-8.

| ID | Input | Evidence that counts | Supplied by | Status |
|---|---|---|---|---|
| MI-1 | Accountable product owner | Company management names a person for the role, privately. Whether the product and architecture owner in the Manufacturing note takes the role is not recorded. | Company management | Not confirmed |
| MI-2 | Buyer role | An `INT-nnn` record in which the screening criteria are met and the buyer role is confirmed, not assumed | Product owner, from interviews | Not confirmed |
| MI-3 | Customer interest | At least one commitment signal from the interview guide. Compliments and requests for material do not count. | Product owner | None |
| MI-4 | Recurring fault | An `INT-nnn` record plus an `EV-nnn` reference to real incident records of one fault class over the agreed period | Candidate's engineer, through the product owner | Not confirmed |
| MI-5 | Current cost or time baseline | A filled baseline sheet with an evidence reference and confidence for each row. It includes the buyer's payback horizon and an estimate of the cost with better evidence, so that the most the buyer could spend on external costs under test 1 can be computed. | Candidate's engineer, through the product owner | None |
| MI-6 | Budget holder | An `INT-nnn` or `EV-nnn` reference in which the candidate names the role that holds the review budget | Product owner | Not confirmed |
| MI-7a | Operator for the review | An `INT-nnn` record naming the role of the candidate's engineer who runs the machine and supplies evidence (the brief's operator), with consent to share evidence | Candidate, through the product owner | Not confirmed |
| MI-7b | Operator for trials | Company management names the responsible operator of the named rig privately, under specification section 10 | Company management | Not confirmed |
| MI-8 | Access to the named rig and boards | The owners select the application. A private inventory then records each board and part with its revision and identity, its custodian and the access arrangement. | Product owner, platform lead, test/control owner and rig custodian | Not confirmed |

## 4. Evidence register

Repository evidence (`R-nn`) is public. Private evidence (`EV-nnn`, interviews `INT-nnn`) appears
here only as an opaque reference. The private register held by the product owner resolves it.

| ID | Supports | Reference | Attributable to | Date | Limits |
|---|---|---|---|---|---|
| R-01 | The offer under review | [Design-partner brief](M01-Design-Partner-Brief.md) | Automated session (M01.01), PR #36 | 14 Dec 2026 | Not reviewed by the product lead; untested with customers |
| R-02 | The discovery method | [Interview guide](M01-Interview-Guide.md), [baseline sheet](M01-Baseline-Measurement-Sheet.md), [cause-separation notes](M01-Cause-Separation-Notes.md) | Automated session (M01.01), PR #36 | 14 Dec 2026 | Templates and a hypothetical example only |
| R-03 | The reference system proposal | [Reference system specification](M01-Reference-System-Specification.md) | Automated session (M01.02), PR #36 | 15 Dec 2026 | Four automated review rounds; no owner review or approval |
| R-04 | Repository state at the M01.02 revision | [CI run 49503337437](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49503337437) (push) and [CI run 49503346751](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49503346751) (pull request) on `6739e15`: all four jobs passed in each | GitHub Actions | 15 Dec 2026 | No M01 input |
| R-05 | Which hardware evidence is still missing | [Capability Status](../Neuradix_Capability_Status.md) at `6739e15` | Repository | 15 Dec 2026 | Physical device vectors, a board generation store and the physical safe response are open. It still calls WP-A02.5 not merged, which M02.01 reconciles. |

No private evidence has been received. When it arrives, add one row for each item:

- **ID:** `EV-nnn` or `INT-nnn`.
- **Supports:** the MI row.
- **Reference:** "private register".
- **Attributable to:** the role of the source who produced or supplied it, such as the candidate's
  service engineer or the interviewer.
- **Date:** when it was received.
- **Limits:** for a figure, its class (*measured*, *estimated* or *assumed*); for a role, whether it
  is *confirmed* or *assumed*; and any consent limit.

Add nothing else. For the figures behind MI-4 and MI-5, a *measured* item, or an *estimated* item
attributed to a named source, can confirm the input. An *assumed* item cannot. An `INT-nnn` record
confirms MI-2, MI-6 or MI-7a when the interview record marks the role as confirmed, and MI-3 when it
records a commitment signal. An owner decision confirms MI-1, MI-7b and the selection in MI-8.

## 5. Actual capacity

This table records only actual capacity. The
[implementation plan](../Neuradix_Implementation_Plan_v0.4.md#3-gates-dependencies-and-effort)
assumes two engineers at 70%, which is a scenario and not capacity.

| Resource | Actual on 15 December 2026 | Gap |
|---|---|---|
| People and allocation | Not supplied | Names held privately, and an allocation for each role |
| Role holders | None confirmed for M01: product owner, product lead, platform lead, test/control owner, rig custodian, responsible operator, safety approver, or the other package roles in section 7. The Manufacturing note records a product and architecture owner (see MI-1). | Every role |
| Independent reviewers | None named. Automated review sessions exist and were used for M01.01 to M01.03. They count as checks, not as independent review or approval. | One human reviewer for each package |
| Implementation sessions | Claude Code sessions. Usage is tracked privately, outside Git. | Unknown: no usage meter is visible to these sessions. They are not engineer capacity and are left out of any re-estimate. |
| CI | GitHub-hosted runners. Each workflow run has four jobs, and each push to the PR branch starts a push run and a pull request run. | `main` has failed since `2624b59`. PR #36 carries the fix. |
| Bench | None | The whole rig (MI-8) |

Re-estimate the plan from actual engineer capacity once MI-1 and the role holders are known.

## 6. External dependencies

These depend on parties outside the team. None has been engaged, and this record has no authority
to engage them.

| Dependency | Needed for | Supplied by | Status |
|---|---|---|---|
| Candidates to screen and interview | MI-2 to MI-7a | Machine builders or automation integrators | None contacted |
| Incident records and baseline data | MI-4, MI-5 | The candidate's engineer, under consent | None |
| Rig parts: the items in [specification section 3](M01-Reference-System-Specification.md#3-components-and-identities-to-record) | MI-8, M04 bring-up, later trials | Vendors, after an approved purchase | Not ordered |
| Safety approval of the rig | Any motion; specification section 10 | A safety approver, possibly external | Not named |
| RI-01 machine, robot or cell, and adapter costs | Specification [section 12](M01-Reference-System-Specification.md#12-ri-01-questions-for-the-manufacturing-integration) | The Manufacturing integration owner named in the Manufacturing note | Open |
| Rust toolchain from `rust-toolchain.toml`, and crates.io | All four CI jobs | The Rust project and crates.io | In use |
| Bare-metal targets and `llvm-tools` | The MCU cross-compilation job | The Rust project | In use |
| Ubuntu AVR packages | The Uno codec ABI job | Ubuntu archives | In use |
| `actions/setup-python` and the PyPI pins for the fixture venv | The `fmt • clippy • test • doc` job | GitHub and PyPI | In use |
| GitHub runner images | All four CI jobs | GitHub | In use. A runner Python change made `main` fail from `2624b59`; PR #36 pins the fixture interpreter. |

## 7. Proposed owners and independent reviews for the A packages

This is a proposal for the owners to accept or change. Owner roles come from the
[implementation plan](../Neuradix_Implementation_Plan_v0.4.md#5-work-package-execution-contract).
Each reviewer holds a different role from the owner and sits next to the package:

- **Consumer:** the reviewer owns a package that depends on this one.
- **Supplier:** the reviewer owns an input that this package depends on.

The Relation column says which. It cites the plan's dependencies, except for A06 and A07, which
are linked through step M02.10, where replay verifies recordings. Runtime, the owner role of
WP-B07, reviews A05 and A08 because B07 depends on both.

| Package | Owner role | M02 steps | Independent reviewer | Relation | Review focus | Kept open after the review, with its owner until accepted |
|---|---|---|---|---|---|---|
| A01 Baseline and evidence | Platform lead | M02.01, M02.02 | Runtime/SDK | Consumer: every other A package depends on A01, including A05, which Runtime/SDK owns | Every active claim maps to a commit, example and test. Rust, Python, C++, AVR, MCU cross-build and independent recording checks cannot pass silently when a tool is missing. | Nothing beyond M02.01 and M02.02 |
| A02 Semantic and wire identities | Contracts/runtime | M02.03 | Embedded | Consumer: A03, which Embedded owns, and B06 depend on A02 | Equal-width reordering, a forged digest and table pair, the wrong codec, a compact-ID collision, a foreign route and the legacy fixture. RFC-0024 is adopted through design review, not by its author. | RFC-0024, if M02.03 does not adopt it (platform lead, through design review). Link sessions, manifest exchange and board-reported identity, with B06 (Contracts/runtime). |
| A03 Target-aware numeric projections | Embedded | M02.04 | Contracts/runtime | Supplier: A03 depends on A02 | Vectors are independent of the codec under test. binary64 is refused for the intended cause. Static size, measured stack and physical results are kept apart. | Physical vectors on the Uno (B05) and the selected native MCU (B04), with measured stack and timing (Embedded) |
| A04 Trusted command evaluation | Safety/runtime | M02.05 | Embedded | Consumer: B04 and B05 depend on A04 | Reserved grants from the first live grant; a later downgrade; stale or reused generations; failed persistence; restart; rollover; non-finite commands; the offline compatibility path and its migration; no unauthorised driver call | Board generation store and board integration, with B04 and B05; timing and resource evidence; the physical safe response, with B03 to B06 and C05, approved by the safety approver (Safety/runtime) |
| A05 Bounded extension processes | Runtime/SDK | M02.07 | Runtime | Consumer: B07 depends on A05 | Supervision stays off the local control path. The process-tree budget and its unavailable mode. Total wait including cleanup. | GPU limits, escaped-session containment, other operating systems, and deployment supervision with B07 (Runtime/SDK) |
| A06 MCAP and bounded recording | Data/recording | M02.08, M02.09 | Runtime/test | Consumer: A07's replay verifies recordings (M02.10) | All six native entry points are bounded. An independent reader agrees. Memory stays within budget for success and refusal. No message is lost silently. | Broader interchange and scale qualification under ACC-08, with C06; customer scale once observed (Data/recording) |
| A07 Program replay | Runtime/test | M02.10 | Data/recording | Supplier: record-integrity verification, which A07 keeps distinct from execution | Verification is distinct from execution. Executions are counted. A missing executable never passes. | Closed-loop and incident comparison under ACC-07, with C06 (Runtime/test) |
| A08 Resolved graphs and feedback | Contracts/runtime | M02.06 | Runtime | Consumer: B07, which Runtime owns, and B01 depend on A08 | A label or role confers no access. Simulated and replayed inputs cannot reach physical dispatch. A changed configuration, a substituted destination, the wrong mode and a revoked grant are refused. Delayed-edge validation is kept and instantaneous cycles are rejected. | Scheduler enforcement with B07; graph-to-binding through trusted setup, with B02 and B07; board driver qualification, with B04 and B05 (Contracts/runtime) |

Rules for the reviews:

1. Nobody reviews a change they wrote or directed. For an automated change, the person who
   directed it counts as its author. If one person holds both roles, another person or an external
   reviewer takes the review. An automated review is recorded as a check, never as this review.
2. A reviewer whose own M02 change touches the same files declares it. If the reviewed change alters
   the reviewer's own pending change, another reviewer takes it.
3. Each reviewer records PASS, FAIL or NOT RUN against the package acceptance in the plan and the
   checks of the M02 step.
4. The platform lead leads the Gate A review in M02.11. A01's reviewer signs off A01, because the
   platform lead owns it.
5. Two pairs of roles review each other: Contracts/runtime and Embedded (A02 and A03), and
   Data/recording and Runtime/test (A06 and A07). Neither reviewer in a pair wrote the change they
   review, so the pairing is allowed. Where a third reviewer is available, prefer them.

## 8. Open decisions

- Who is the accountable product owner (MI-1), and which people hold each role. Git records roles
  only.
- Whether to accept or change the owners and reviewers proposed in section 7.
- The 20 [unresolved decisions](M01-Reference-System-Specification.md#11-unresolved-decisions) in
  the specification, starting with the application selection (decision 1).
- The target segment: machine builder, integrator or end user (see
  [uneconomic finding 4](M01-Baseline-Measurement-Sheet.md#findings-that-make-the-work-uneconomic)).
- The company's fee basis, set privately by the product owner. The Continue criterion in section 9
  needs it. The payback horizon is the buyer's input, under MI-5.
- Whether to buy rig parts before any customer evidence exists. This is a spending decision.

## 9. Next experiment

**Discovery round 1.** The product owner runs it, because this record gives no authority to contact
customers.

- **Prerequisite:** MI-1. The Continue criterion also needs the company's fee basis, which the
  product owner sets privately (section 8).
- **Hypothesis:** at least one machine builder or integrator has a recurring late-part fault class,
  and the cost of diagnosing it passes purchase test 1.
- **Method:** screen candidates against the guide's three criteria. Interview each one that passes.
  Fill one baseline sheet from real records. Write each record privately within one working day.
- **Size and review point:** proposed as up to five screened candidates and three interviews. The
  product owner sets the final numbers, and a review date, when the round starts.
- **Continue** to a paid review proposal if one candidate shows a commitment signal and its
  baseline passes test 1 with no uneconomic finding.
- **Stop or change segment** if every candidate hits an uneconomic finding. Record which finding.
- **Inconclusive** in every other case: a signal without a passing baseline, a passing baseline
  without a signal, or no candidate passing screening. Record why, then extend the round or revise
  the screening criteria.
- **Output:** `EV-nnn` and `INT-nnn` rows in section 4 and status changes in section 3, as section
  1 sets out.

## 10. Independent work

**M02.01 · WP-A01 · Reconcile what actually merged** is independently actionable. It needs only
the repository, its pull requests and CI, and no customer input. It also covered the nine
documents that described the merged WP-A02.5 gateway as not merged; the
[delivery status](../implementation/Delivery-Status.md) lists them, and M02.01 reconciled them.

When this record was written, `main` CI failed until PR #36's interpreter pin merged. PR #36 merged
as `41bc653` on 15 December 2026, main CI 49534770143 passed on it, and M02.01 started from that
revision.

The traced M01 checks are unchanged by this record. Under ACC-16, it claims no supported product,
rig or customer.
