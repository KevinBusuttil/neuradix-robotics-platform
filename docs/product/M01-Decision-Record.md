# M01 decision record and evidence register

**Status:** Decision pending (M01.03, 15 December 2026). The
[design-partner brief](M01-Design-Partner-Brief.md) stays provisional and the
[M01 decision](../../Neuradix_Claude_Code.md#m01-decision) stays open. An automated session prepared
this record. Neither the product lead nor the product owner has reviewed it.

## 1. Decision

**Question.** Should the company pursue the fixed-scope late-part evidence review, and later a
pilot, with the guarded benchtop conveyor as its reference system?

**Outcome on 15 December 2026: not decided.** No attributable evidence exists for customer interest,
a baseline or equipment access. The offer therefore stays provisional and M01 stays open. This
record gives no authority to contact customers, quote, buy equipment or start trials.

**Rule for later runs.** Reconsider this decision only when evidence arrives for at least one input
in section 3. Then update sections 1 and 3 once and add the evidence to section 4. A run without new
evidence cites this record and changes nothing here.

## 2. Reconciliation with what actually exists

The repository, its issues and pull requests, and the inputs supplied to these sessions were
searched on 15 December 2026.

| Item | M01.01 and M01.02 assume | Actually available | Effect |
|---|---|---|---|
| Discovery notes | Screening and interviews use the [interview guide](M01-Interview-Guide.md) | None recorded, supplied or referenced | The problem statement is a hypothesis |
| Customer interest | Commitment signals from the guide | None | Offer provisional |
| Baseline | A [baseline sheet](M01-Baseline-Measurement-Sheet.md) filled from the buyer's records | Only the blank sheet and a hypothetical example | Neither purchase test can be computed |
| Offer scope | A remote review of the buyer's existing records. It needs no rig and no Neuradix software. | Unchanged | Customer discovery does not wait for the rig |
| Reference rig | The [specification](M01-Reference-System-Specification.md) proposes the conveyor, an Uno R3, a Raspberry Pi Pico, Linux Edge, an encoder, a recorder and a stop chain | None selected, bought or accessible. No machine is attached to these sessions. | The rig affects demonstration and later trials only |
| Build equipment | Compilers for the boards | GitHub-hosted CI builds the Uno codec ABI and cross-compiles the actuator core for `thumbv6m-none-eabi` (the RP2040's core), `thumbv7em-none-eabihf` and `riscv32imc-unknown-none-elf` | Builds only, never hardware evidence |

The brief and the specification agree. The brief's three causes are a subset of the five cases in
the [cause-separation notes](M01-Cause-Separation-Notes.md), and the specification measures all
five.
The offer and the rig are two separate tracks. The offer needs customer evidence. The rig needs a
selection, parts, a custodian, an operator and a safety approver.

## 3. Missing inputs

Each input needs an accountable product owner to confirm it, with private evidence behind it. Git
records only the evidence reference, never the evidence itself.

| ID | Input | Evidence that counts | Supplied by | Status |
|---|---|---|---|---|
| MI-1 | Accountable product owner | Company management names a person for the role, privately | Company management | Not confirmed |
| MI-2 | Buyer role | An interview record in which the screening criteria are met and the buyer role is confirmed, not assumed | Product owner, from interviews | Not confirmed |
| MI-3 | Customer interest | At least one commitment signal from the interview guide. Compliments and requests for material do not count. | Product owner | None |
| MI-4 | Recurring fault | An interview record plus a reference to real incident records of one fault class over the agreed period | Candidate's engineer, through the product owner | Not confirmed |
| MI-5 | Current cost or time baseline | A filled baseline sheet with an evidence reference and confidence for each row, enough to compute purchase test 1 | Candidate's engineer, through the product owner | None |
| MI-6 | Budget holder | The candidate confirms who holds the budget for the review | Product owner | Not confirmed |
| MI-7 | Operator | For the review, the candidate's engineer who supplies evidence. For trials, the responsible operator of the rig. | Candidate; company management | Not confirmed |
| MI-8 | Access to the named rig and boards | The owners select the application. A private inventory then records each board and part with its revision and identity, its custodian and the access arrangement. | Product owner, platform lead and test/control owner | Not confirmed |

## 4. Evidence register

Repository evidence (`R-nn`) is public. Private evidence (`EV-nnn`, interviews `INT-nnn`) appears
here only as an opaque reference. The private register held by the product owner resolves it.

| ID | Supports | Reference | Attributable to | Date | Limits |
|---|---|---|---|---|---|
| R-01 | The offer under review | [Design-partner brief](M01-Design-Partner-Brief.md) | Automated session (M01.01), PR #36 | 14 Dec 2026 | Not reviewed by the product lead; untested with customers |
| R-02 | The discovery method | [Interview guide](M01-Interview-Guide.md), [baseline sheet](M01-Baseline-Measurement-Sheet.md), [cause-separation notes](M01-Cause-Separation-Notes.md) | Automated session (M01.01), PR #36 | 14 Dec 2026 | Templates and a hypothetical example only |
| R-03 | The reference system proposal | [Reference system specification](M01-Reference-System-Specification.md) | Automated session (M01.02), PR #36 | 15 Dec 2026 | Four automated review rounds; no owner review or approval |
| R-04 | Repository state at the M01.02 revision | [CI run 49503337437](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49503337437) and [CI run 49503346751](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49503346751) on `6739e15`: all four jobs passed | GitHub Actions | 15 Dec 2026 | No M01 input |
| R-05 | Which hardware evidence is still missing | [Capability Status](../Neuradix_Capability_Status.md) | Repository | Current | Physical device vectors, a board generation store and the physical safe response are open |

No private evidence has been received. Add one row per item when it arrives: `EV-nnn`, the input it
supports (MI-n), the class (*measured*, *estimated* or *assumed*), the date and the holder's role.
Add nothing else.

## 5. Actual capacity

This table records only actual capacity. The
[implementation plan](../Neuradix_Implementation_Plan_v0.4.md#3-gates-dependencies-and-effort)
assumes two engineers at 70%, which is a scenario and not capacity.

| Resource | Actual on 15 December 2026 | Gap |
|---|---|---|
| People and allocation | Not supplied | Names held privately, and an allocation for each role |
| Role holders | None named: product owner, product lead, platform lead, test/control owner, rig custodian, responsible operator, safety approver, or the six other package roles in section 7 | Every role |
| Independent reviewers | None named. Automated review sessions exist and were used for M01.01 and M01.02. They count as checks, not as independent review or approval. | One human reviewer for each package |
| Implementation sessions | Claude Code sessions run by the repository owner. Usage is tracked privately, outside Git. | None for documentation work |
| CI | GitHub-hosted runners, four jobs on each push | `main` fails until PR #36's interpreter pin merges |
| Bench | None | The whole rig (MI-8) |

Re-estimate the plan from actual capacity once MI-1 and the role holders are known.

## 6. External dependencies

These depend on parties outside the team. None has been engaged, and this record has no authority
to engage them.

| Dependency | Needed for | Supplied by | Status |
|---|---|---|---|
| Candidates to screen and interview | MI-2 to MI-7 | Machine builders or automation integrators | None contacted |
| Incident records and baseline data | MI-4, MI-5 | The candidate's engineer, under consent | None |
| Rig parts: conveyor, boards, encoder, recorder, stop-chain parts | MI-8, M04 bring-up, later trials | Vendors, after an approved purchase | Not ordered |
| Safety approval of the rig | Any motion; specification section 10 | A safety approver, possibly external | Not named |
| RI-01 machine, robot or cell, and adapter costs | Specification [section 12](M01-Reference-System-Specification.md#12-ri-01-questions-for-the-manufacturing-integration) | The Manufacturing integration owner | Open |
| Toolchains and runner images | Every CI job | GitHub runner images, Ubuntu packages, `actions/setup-python`, PyPI pins | In use. A runner Python change broke CI once; see PR #36. |

## 7. Proposed owners and independent reviews for the A packages

This is a proposal for the owners to accept or change. Owner roles come from the
[implementation plan](../Neuradix_Implementation_Plan_v0.4.md#5-work-package-execution-contract).
Each reviewer holds a different role, chosen where possible as the main consumer of the package, so
that the reviewer checks an interface they depend on.

| Package | Owner role | M02 steps | Independent reviewer | Review focus | Kept open after the review |
|---|---|---|---|---|---|
| A01 Baseline and evidence | Platform lead | M02.01, M02.02 | Runtime/SDK | Every active claim maps to a commit, example and test. Python, C++ and board checks cannot pass silently when a tool is missing. | None |
| A02 Semantic and wire identities | Contracts/runtime | M02.03 | Data/recording | Existing recordings stay readable or are rejected. RFC-0024 is adopted through design review, not by its author. | Board-reported identity in B06 |
| A03 Target-aware numeric projections | Embedded | M02.04 | Contracts/runtime | Vectors are independent of the codec under test, and binary64 is refused for the intended cause | Physical Uno vectors, with B04/B05 |
| A04 Trusted command evaluation | Safety/runtime | M02.05 | Embedded | Reserved grants from the first live grant; stale or reused generations, failed persistence, restart and rollover; no unauthorised driver call | Physical safe response, approved by the safety approver, with B03–B06 and C05 |
| A05 Bounded extension processes | Runtime/SDK | M02.07 | Safety/runtime | Supervision stays off the local control path; the process-tree budget and its unavailable mode | Deployment supervision, with B07 |
| A06 MCAP and bounded recording | Data/recording | M02.08, M02.09 | Runtime/test | Every native entry point is bounded; an independent reader agrees; memory stays within budget | Actual customer scale |
| A07 Program replay | Runtime/test | M02.10 | Data/recording | Verification is distinct from execution; executions are counted; a missing executable never passes | Closed-loop comparison, with C06 |
| A08 Resolved graphs and feedback | Contracts/runtime | M02.06 | Safety/runtime | A label or role confers no access; changed configuration, a substituted destination, the wrong mode and a revoked grant are refused | Runtime and driver tests, with B02, B07 and the boards |

Rules for the reviews:

1. Nobody reviews a change they wrote or directed. For an automated change, the person who
   directed it counts as its author. If one person holds both roles, another person or an external
   reviewer takes the review.
2. Each reviewer records PASS, FAIL or NOT RUN against the package acceptance in the plan and the
   checks of the M02 step.
3. The platform lead leads the Gate A review in M02.11. A01's reviewer signs off A01, because the
   platform lead owns it.
4. Data/recording and Runtime/test review each other's packages (A06 and A07). Accept that pairing
   only if a third reviewer is not available.

## 8. Open decisions

- Who is the accountable product owner (MI-1), and which people hold each role. Git records roles
  only.
- Whether to accept or change the owners and reviewers proposed in section 7.
- The application selection and the 20
  [unresolved decisions](M01-Reference-System-Specification.md#11-unresolved-decisions) in the
  specification.
- The target segment: machine builder, integrator or end user (see
  [uneconomic finding 4](M01-Baseline-Measurement-Sheet.md#findings-that-make-the-work-uneconomic)).
- The payback horizon and fee basis, both kept private.
- Whether to buy rig parts before any customer evidence exists. This is a spending decision.

## 9. Next experiment

**Discovery round 1.** The product owner runs it, because this record gives no authority to contact
customers.

- **Hypothesis:** at least one machine builder or integrator has a recurring late-part fault class,
  and the cost of diagnosing it passes purchase test 1.
- **Method:** screen candidates against the guide's three criteria. Interview each one that passes.
  Fill one baseline sheet from real records. Write each record privately within one working day.
- **Size:** proposed as up to five screened candidates and three interviews. The product owner sets
  the final numbers.
- **Continue** to a paid review proposal if one candidate shows a commitment signal and its
  baseline passes test 1 with no uneconomic finding.
- **Stop or change segment** if every candidate hits an uneconomic finding. Record which finding.
- **Output:** `EV-nnn` and `INT-nnn` rows in section 4, then one revision of sections 1 and 3.

## 10. Independent work

**M02.01 · WP-A01 · Reconcile what actually merged** is independently actionable. It needs only
the repository, its pull requests and CI, and no customer input. It also covers the nine
documents that still describe the merged WP-A02.5 gateway as not merged; the
[delivery status](../implementation/Delivery-Status.md) lists them. Its CI depends on PR #36. Until
the interpreter pin merges, `main` fails, so M02.01 starts after the merge or from this branch.

The traced M01 checks are unchanged by this record. Under ACC-16, it claims no supported product,
rig or customer.
