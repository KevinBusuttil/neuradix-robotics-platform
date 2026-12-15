# Late-part incident baseline: measurement sheet

**Status:** Blank template and hypothetical example for the
[design-partner brief](M01-Design-Partner-Brief.md) (M01.01). No real measurement is recorded here.

Copy the blank sheet to private storage before filling it in. Filled sheets, customer names, prices,
rates and evidence must never be committed to this public repository. Refer to evidence by a private
reference, such as `EV-007`, that only the private register resolves.

## Definitions

- **Incident:** one occurrence of the agreed late-part fault class that needed service action. Other
  faults on the same machine are excluded unless the evidence links them to this class.
- **Scope:** the machine type and the installed machines named in the private engagement record.
- **Period:** the calendar interval the figures cover. Use the same period for every row.
- **CU:** a currency unit. A filled sheet uses the buyer's currency. This file uses hypothetical CU.
- **Confidence:** *measured* from records, *estimated* by a named person, or *assumed*.

## Blank baseline

| # | Field | Unit | Value | Period | Evidence ref. | Confidence | Cost borne by |
|---|---|---|---|---|---|---|---|
| 1 | Installed machines in scope | machines | | | | | n/a |
| 2 | Incident frequency across scope | incidents/month | | | | | n/a |
| 3 | Remote diagnosis time | engineer-h/incident | | | | | |
| 4 | First visits | visits/incident, 0 to 1 | | | | | n/a |
| 5 | Repeat visits | visits/incident | | | | | n/a |
| 6 | On-site diagnosis time | engineer-h/visit | | | | | |
| 7 | On-site repair time | engineer-h/visit | | | | | |
| 8 | Travel time | engineer-h/visit | | | | | |
| 9 | Loaded labour rate | CU/engineer-h | | | | | n/a |
| 10 | Non-labour visit cost, excluding time | CU/visit | | | | | |
| 11 | Share of visits billed to the end user | fraction, 0 to 1 | | | | | n/a |
| 12 | Price billed per billed visit | CU/visit | | | | | End user |
| 13 | Downtime | h/incident | | | | | |
| 14 | Lost contribution margin while down | CU/h | | | | | |
| 15 | Cost of recovering lost output later, or "not recovered" | CU/incident | | | | | |
| 16 | Scrap and rework while running, at variable cost | CU/incident | | | | | |
| 17 | Penalty or warranty cost passed to the buyer | CU/incident | | | | | Buyer |
| 18 | Buyer's own effort for the review | engineer-h | | | | | Buyer |
| 19 | Buyer's own effort for a pilot | engineer-h | | | | | Buyer |
| 20 | Instrumentation per machine, one-off | CU/machine | | | | | |
| 21 | Recurring instrumentation and data cost | CU/year | | | | | |

Record "unknown" rather than leaving a needed field blank. Record who supplied each estimate in the
private record. Rows 9, 10, 12 and 14 to 21 usually come from records or quotations after the
interview.

## Calculation

Let *R* be row 3. Let *V* be row 4 plus row 5, the visits per incident. Let *S* be row 6 plus row 7,
the on-site hours per visit. Let *T* be row 8, *W* row 9, *X* row 10 and *N* the incidents per year,
which is row 2 × 12.

| Quantity | Formula |
|---|---|
| Labour per incident | (*R* + *V* × (*S* + *T*)) × *W* |
| Non-labour per incident | *V* × *X* |
| Service revenue per incident | *V* × row 11 × row 12 |
| Buyer net cost per incident | labour + non-labour + row 17 − service revenue |
| End-user loss per incident | row 15 if output was recovered, otherwise row 13 × row 14; plus row 16 and the service revenue paid |
| Annual figure | per-incident figure × *N* |

The buyer's decision uses the buyer net cost. The end-user loss is a separate total and is never
added to the buyer's. It reaches the buyer only through row 17, or through a service contract that
the buyer can price.

## Two purchase tests

Let *s* be the saving per incident: the buyer net cost now, less the cost with better evidence. Let
*H* be the buyer's payback horizon in years. The saving over the horizon is *s* × *N* × *H*. This
assumes the saving applies at once on every machine. If instrumentation is complete only after *m*
months, multiply the first year's saving by (12 − *m*)/12.

1. **Buying the review.** The saving over the horizon must cover the review fee, the pilot, fleet
   instrumentation (row 1 × row 20), row 21 × *H* and the buyer's own effort for both phases
   ((row 18 + row 19) × *W*).
2. **Funding the pilot at delivery.** The review fee and the review effort are already spent. The
   saving over the horizon must cover the pilot, fleet instrumentation, row 21 × *H* and the pilot
   effort (row 19 × *W*).

For private external costs *C*, which cover the fees, instrumentation and recurring cost, and own
effort *E* in CU, the break-even frequency is (*C* + *E*) / (*s* × *H*) incidents per year.

## Rules against double counting

1. Count each engineer-hour once. Rows 3, 6, 7 and 8 must not overlap. Row 10 covers expenses such
   as mileage, never paid time.
2. Count repeat visits only in row 5. Do not add them again as a separate cost.
3. Value downtime at lost contribution margin, which is price less variable cost. Do not use
   revenue. Do not add operator wages paid regardless of output. If lost output was recovered later,
   use the recovery cost in row 15, such as overtime pay, instead of the lost margin.
4. Row 16 counts only scrap and rework produced while the machine was still running. Value it at the
   variable cost of material and rework labour, not at selling price. Output not produced during
   downtime is already in rows 13 and 14. Running at reduced speed without scrap is excluded unless
   its lost output is entered as equivalent downtime hours in row 13.
5. An engineer's on-site hours and the end user's downtime may overlap in time. They are costs to
   different parties, so each is counted once, in its own total.
6. Count a saving only for work that better diagnosis would remove. Repair hours in row 7, and parts
   such as a replacement belt, are not savings.

## Worked example (hypothetical)

All figures below are invented to show the method. They describe no real machine, customer, rate
or price, and they are not a quotation.

| # | Field | Hypothetical value |
|---|---|---|
| 1 | Installed machines | 25 machines |
| 2 | Incident frequency | 3 incidents/month, so *N* = 36 incidents/year |
| 3 | Remote diagnosis | 2 engineer-h/incident |
| 4–5 | Visits | 1 first visit and 0.5 repeat visits per incident, so *V* = 1.5 |
| 6–7 | On-site time | 3 h diagnosis and 2 h repair per visit, so *S* = 5 engineer-h/visit |
| 8 | Travel time | 3 engineer-h/visit |
| 9 | Labour rate | 60 CU/engineer-h |
| 10 | Non-labour visit cost | 40 CU/visit |
| 11–12 | Billed visits | 0, all under warranty, so no service revenue |
| 13–15 | Downtime | 2 h/incident at 150 CU/h lost contribution margin, not recovered |
| 16 | Scrap before the stop | 50 CU/incident at variable cost |
| 17 | Passed to the buyer | 0 CU/incident |
| 18–19 | Buyer's own effort | 8 engineer-h for the review and 8 for a pilot |
| 20–21 | Instrumentation | Private; part of *C* |

**Current cost to the buyer.** Labour is (2 + 1.5 × (5 + 3)) h = 14 h per incident, so
14 h × 60 CU/h = 840 CU. Non-labour cost is 1.5 × 40 CU = 60 CU. The buyer's net cost is
900 CU per incident and 36 × 900 CU = 32,400 CU per year.

**End-user loss, reported separately.** 2 h × 150 CU/h + 50 CU = 350 CU per incident, and
36 × 350 CU = 12,600 CU per year. Operator wages during the stop are not added (rule 3). Parts not
produced during the stop are not counted again as scrap (rule 4). This loss is not added to the
buyer's 32,400 CU, because row 17 is zero.

**Addressable saving, as a hypothesis for a pilot to test.** Assume that evidence able to separate
the causes changes three figures. Remote review takes 1 h longer (*R* = 3 h). Repeat visits fall
from 0.5 to 0.1 per incident (*V* = 1.1). On-site diagnosis falls from 3 h to 2 h because the right
person attends (*S* = 4 h). Repair stays at 2 h (rule 6). Labour becomes
(3 + 1.1 × (4 + 3)) h = 10.7 h, or 642 CU. Non-labour cost becomes 1.1 × 40 CU = 44 CU. The new cost
is 686 CU per incident. The saving is *s* = 900 − 686 = 214 CU per incident, and
36 × 214 CU = 7,704 CU per year.

**Applying the tests with *H* = 1 year.** The upper bound assumes the saving starts at once.

- **Test 1:** the external costs must not exceed 7,704 − (8 + 8) × 60 = 6,744 CU. Even if the review
  and pilot cost nothing, fleet instrumentation above about 270 CU per machine
  (6,744 CU ÷ 25 machines) fails it.
- **Test 2:** at delivery, the remaining external costs must not exceed 7,704 − 8 × 60 = 7,224 CU.
- **Late start:** if instrumentation is complete only after 6 months, the first year's saving halves
  to 3,852 CU.
- **Break-even:** for test 1, (*C* + 960) / 214 incidents per year.

These are ceilings derived from invented inputs, not prices.

**Cash value of freed time.** Of the 214 CU saving, 198 CU is engineer time at the loaded rate and
16 CU is expenses. This matters for a finance reviewer. Freed hours have value only if they are
redeployed to billable work, or if they avoid overtime or contractor cost; record which applies.
Otherwise, the cash saving is 16 × 36 = 576 CU per year. That is less than the buyer's own effort of
960 CU, so the work fails both tests (finding 7).

**Sensitivity.** At 1 incident per month, the annual saving is 12 × 214 CU = 2,568 CU. After the
buyer's own effort, at most 1,608 CU is left for every external cost in test 1.

## Findings that make the work uneconomic

Any one of these findings, supported by evidence, ends the offer for that buyer. The finding is
recorded and no pilot is proposed.

1. **Too little cost.** The saving over the payback horizon fails test 1 before the review, or
   test 2 at delivery.
2. **No diagnostic gap.** The existing evidence already separates delayed reports from slip, for
   example with sensor-side timestamps and a latched belt-contact encoder. The cost is in the
   repair, not the diagnosis.
3. **Diagnosis is a small share.** Most incident hours are repair (row 7) or travel that better
   evidence would not remove, so rule 6 leaves little saving.
4. **The buyer does not bear the cost.** Visits are billed to the end user at a margin, and there is
   no warranty or penalty exposure. Fewer visits then reduce the buyer's service revenue. The end
   user may be the right buyer instead.
5. **Another cause dominates.** Most incidents come from a cause outside the brief's three cases,
   such as late detection at the sensor, a drive that ran slow, jams or upstream feed spacing. The
   [cause-separation notes](M01-Cause-Separation-Notes.md) list the first two.
6. **The measurement cannot be added.** The conditions in the cause-separation notes cannot be met
   on machines in service at an acceptable cost, or meeting them would affect certification or
   warranty.
7. **Freed time has no value.** The freed engineer hours would not be redeployed and would avoid no
   overtime or contractor cost, so the cash saving fails the tests.
