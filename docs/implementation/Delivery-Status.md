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
| Links and anchors in changed files | Scripted check of relative targets and heading anchors | PASS, 0 broken | Self |
| Privacy | Search for currency symbols, organisation and person names, emails and URLs | PASS | Self |
| Worked example | Recomputed every figure from the formulas in a script | PASS | Self |
| One-page brief | pandoc to HTML, then Chromium print at A4 with 11 pt body and 15 mm margins; pages counted with `pdfinfo` | PASS, 1 page. pandoc's default 12 pt DOCX style gives 2 pages | Self |
| Content against the M01.01 instructions | Two independent Claude reviewers with separate lenses: compliance and economics, technical claims | 1 blocker, 10 major and 10 minor findings, all applied | Automated, not the product lead |
| Product-lead review | Not yet requested | NOT RUN | Product lead |
| Rust workspace checks | Not applicable: no Rust source changed | NOT RUN locally | CI |

**CI.** The `fmt • clippy • test • doc` job fails on `main` from `2624b59` onwards, for a reason
unrelated to M01. The runner now uses Python 3.14, and the pinned `lz4==4.4.4` cannot be imported
there, so the A06 fixture step fails. This branch fixes it, as the user requested. The fixture venv
alone now uses Python 3.13 through `actions/setup-python` with `update-environment: false`, and the
other steps keep the runner's `python3`. Locally on 3.13 the following pass:

- `generate.py --check`, byte for byte.
- `neuradix-record`, 80 tests.
- `memory.py`.
- `verify_export.py`.

**Missing evidence:**

- Customer interest and a baseline from real records: the product owner supplies these.
- Access to the named rig and boards: the product owner supplies this.

To rerun:

1. Screen candidates and hold interviews using the guide.
2. Fill the baseline privately, with an evidence reference and confidence for each figure.
3. Run M01.03 to reconcile the brief and record the decision.

The brief stays provisional until then.

## M01 decision: open inputs

The [M01 decision](../../Neuradix_Claude_Code.md#m01-decision) needs an accountable product owner
to confirm each of the following. Record only a private evidence reference here.

| Input | Status |
|---|---|
| Buyer role | Not confirmed |
| Recurring fault | Not confirmed |
| Current cost or time baseline | Not confirmed |
| Access to the named rig and boards | Not confirmed; rig not yet specified (M01.02) |
| Operator: the person who runs the named rig or machine during trials, as distinct from the brief's evidence-supplying engineer | Not confirmed |
| Budget holder | Not confirmed |

M01 stays open. M02.01 can proceed independently, because it reproduces repository state and needs
no customer confirmation.

## Next step

**M01.02 · Specify one measurable reference system.** Start from the
[cause-separation notes](../product/M01-Cause-Separation-Notes.md). M02.01 is independently
actionable in parallel. `main` CI stays red until this branch's interpreter pin merges.
