# Delivery status

Compact progress record for the milestone steps in
[Neuradix_Claude_Code.md](../../Neuradix_Claude_Code.md). It tracks only steps that have been
worked on. Implementation claims and their evidence stay in
[Capability Status](../Neuradix_Capability_Status.md); this record does not repeat them.

Reconcile this record with Git, open pull requests and CI at the start of each session. The review
baseline is `af4e59f4027bdc11377be18265046ff1946a86f8` (14 December 2026).

**States.** *Implementation:* not started, PARTIAL or built. *Integration:* in review on a branch or
pull request, or integrated on `main`. *Acceptance:* evidence pending or independently accepted.
Step counts measure how work is organised, not percentage complete.

## Steps

| ID | Step | Implementation | Integration | Acceptance | Owner | Next |
|---|---|---|---|---|---|---|
| M01.01 | Draft an offer someone can evaluate | Built | In review, branch `claude/modest-clarke-leqhcd` | Evidence pending: no interview held | Product lead, to be named | M01.02 |
| M01 | Milestone decision | Open | n/a | Evidence pending, see below | Product owner, to be named | n/a |

## M01.01 · Draft an offer someone can evaluate

Recorded 14 December 2026 against `main` at `8699d14`. No pull request was open at the start.

**Delivered** (documentation only; runtime behaviour unchanged):

- [Design-partner brief](../product/M01-Design-Partner-Brief.md): fixed-scope evidence review for
  a machine builder or automation integrator. It covers scope, exclusions, evidence requested, buyer,
  operator, deliverable and purchase decisions, and separates a delayed report from belt slip and
  part slip.
- [Interview guide](../product/M01-Interview-Guide.md): screening, questions, private record and
  commitment signals.
- [Baseline measurement sheet](../product/M01-Baseline-Measurement-Sheet.md): blank baseline for
  incident frequency, diagnosis time, repeat visits, labour and production loss; rules against double
  counting; a hypothetical worked example with units; findings that make the work uneconomic.

**Decisions searched.** No owner-selected reference application was found in the specification,
plan, decision records or the [Manufacturing note](../integrations/Neuradix-Manufacturing.md). The
plan default is an instrumented motor/sensor rig, so the guarded benchtop conveyor remains a
proposal for M01.02.

**Checks traced.** ACC-05: the brief separates detection time from receipt time. ACC-06: the
delayed-report and slip pair is the fault case for later simulation and HIL work. ACC-16: the offer
does not market development features as supported. ACC-01, ACC-02 and ACC-10 are not affected by
this step; M01.02 names the boards and project.

**Verification.**

| Check | Result |
|---|---|
| `git diff --check` on the change | PASS |
| Relative links and anchors in changed files | PASS |
| Privacy scan: no customer names, real prices or evidence | PASS |
| Worked example recomputed independently | PASS |
| Independent content review against the M01.01 instructions | NOT RUN: in progress |
| Rust workspace checks | NOT RUN: no Rust source changed; CI runs them on push |

**Missing evidence.** Customer interest, a baseline from real records and access to the named rig
and boards. The product owner must supply each through the private register. The brief stays
provisional until then.

## M01 decision: open inputs

The [M01 decision](../../Neuradix_Claude_Code.md#m01-decision) needs an accountable product owner
to confirm each of the following. Record only a private evidence reference here.

| Input | Status |
|---|---|
| Buyer role | Not confirmed |
| Recurring fault | Not confirmed |
| Current cost or time baseline | Not confirmed |
| Access to the named rig and boards | Not confirmed; rig not yet specified (M01.02) |
| Operator | Not confirmed |
| Budget holder | Not confirmed |

M01 stays open. M02.01 can proceed independently, because it reproduces repository state and needs
no customer confirmation.

## Next step

**M01.02 · Specify one measurable reference system.** M02.01 is independently actionable in parallel.
