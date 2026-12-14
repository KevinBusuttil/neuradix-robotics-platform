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
| 4 | Visits, first and repeat | visits/incident | | | | | n/a |
| 5 | On-site time, diagnosis and repair | engineer-h/visit | | | | | |
| 6 | Travel time | engineer-h/visit | | | | | |
| 7 | Loaded labour rate | CU/engineer-h | | | | | n/a |
| 8 | Non-labour visit cost, excluding time | CU/visit | | | | | |
| 9 | Visits billed to the end user | % of visits | | | | | n/a |
| 10 | Price billed per billed visit | CU/visit | | | | | End user |
| 11 | Downtime | h/incident | | | | | |
| 12 | Lost contribution margin while down | CU/h | | | | | |
| 13 | Scrap and rework outside downtime | CU/incident | | | | | |
| 14 | Penalty or warranty cost passed to the buyer | CU/incident | | | | | Buyer |
| 15 | Buyer's own effort for review and pilot | engineer-h | | | | | Buyer |

Record "unknown" rather than leaving a needed field blank. Record who supplied each estimate in the
private record.

## Calculation

Let *R* be remote hours (row 3), *V* visits (row 4), *S* on-site hours (row 5), *T* travel hours
(row 6), *W* the labour rate (row 7) and *X* the non-labour visit cost (row 8).

| Quantity | Formula |
|---|---|
| Labour per incident | (*R* + *V* × (*S* + *T*)) × *W* |
| Non-labour per incident | *V* × *X* |
| Service revenue per incident | *V* × row 9 × row 10 |
| Buyer net cost per incident | labour + non-labour + row 14 − service revenue |
| End-user loss per incident | row 11 × row 12 + row 13 |
| Annual figure | per-incident figure × row 2 × 12 |

The buyer's decision uses the buyer net cost. The end-user loss is reported beside it, not added to
it. It reaches the buyer only through row 14, or through a service contract the buyer can price.

## Rules against double counting

1. Count each engineer-hour once. Remote, on-site and travel hours are separate rows and must not
   overlap. Row 8 covers expenses such as mileage, never paid time.
2. Average repeat visits into row 4. Do not add them again as a separate cost.
3. Value downtime at lost contribution margin, which is price less variable cost. Do not use
   revenue. Do not add operator wages paid regardless of output. If lost output was recovered later,
   count the extra cost of recovering it, such as overtime pay, instead of the lost margin.
4. Row 13 counts only scrap and rework produced while the machine was still running. Output not
   produced during downtime is already in rows 11 and 12.
5. An engineer's on-site hours and the end user's downtime may overlap in time. They are different
   costs to different parties, so both are counted, each in its own column.
6. Count a saving only for work that better diagnosis would remove. Repair work that remains
   necessary, such as replacing a worn belt, is not a saving.

## Worked example (hypothetical)

All figures below are invented to show the method. They describe no real machine, customer, rate
or price, and they are not a quotation.

| # | Field | Hypothetical value |
|---|---|---|
| 1 | Installed machines | 25 machines |
| 2 | Incident frequency | 3 incidents/month, so 36 incidents/year |
| 3 | Remote diagnosis | 2 engineer-h/incident |
| 4 | Visits | 1.5 visits/incident: every incident needs one visit and half need a repeat |
| 5 | On-site time | 5 engineer-h/visit |
| 6 | Travel time | 3 engineer-h/visit |
| 7 | Labour rate | 60 CU/engineer-h |
| 8 | Non-labour visit cost | 40 CU/visit |
| 9–10 | Billed visits | 0%, all under warranty, so no service revenue |
| 11–12 | Downtime | 2 h/incident at 150 CU/h lost contribution margin |
| 13 | Scrap before the stop | 50 CU/incident |
| 14 | Passed to the buyer | 0 CU/incident |
| 15 | Buyer's own effort | 16 engineer-h |

**Current cost to the buyer.** Labour is (2 + 1.5 × (5 + 3)) h = 14 h per incident, so
14 h × 60 CU/h = 840 CU. Non-labour cost is 1.5 × 40 CU = 60 CU. The buyer's net cost is
900 CU per incident and 36 × 900 CU = 32,400 CU per year.

**End-user loss, reported separately.** 2 h × 150 CU/h + 50 CU = 350 CU per incident, and
36 × 350 CU = 12,600 CU per year. Operator wages during the stop are not added (rule 3). The parts not
produced during the stop are not counted again as scrap (rule 4). This loss is not added to the
buyer's 32,400 CU, because row 14 is zero.

**Addressable saving, as a hypothesis for a pilot to test.** Assume evidence that separates the
causes adds 1 h of remote review (*R* = 3 h), cuts repeat visits from 0.5 to 0.1 per incident
(*V* = 1.1) and shortens each visit from 5 h to 4 h on site because the right person attends.
Labour becomes (3 + 1.1 × (4 + 3)) h = 10.7 h, or 642 CU. Non-labour cost becomes
1.1 × 40 CU = 44 CU. The new cost is 686 CU per incident. The saving is 900 − 686 = 214 CU per
incident and 36 × 214 CU = 7,704 CU per year. Belt replacements and other repairs still happen and
are not counted (rule 6).

**What the buyer could rationally spend.** At a 12-month payback, the buyer should spend at most
7,704 CU in the first year, including their own effort of 16 h × 60 CU/h = 960 CU. This leaves at
most 6,744 CU for the review fee, pilot and instrumentation together. This is a ceiling derived from
invented inputs, not a price.

**Sensitivity.** At 1 incident per month the annual saving is 12 × 214 CU = 2,568 CU. After the
buyer's own effort, at most 1,608 CU is left for every external cost. For a private first-year
external cost *C*, the hypothetical break-even is (*C* + 960) / 214 incidents per year.

## Findings that make the work uneconomic

Any one of these findings, supported by evidence, ends the offer for that buyer. The finding is
recorded and no pilot is proposed.

1. **Too little cost.** The addressable annual saving within the buyer's payback horizon is below
   the review, pilot, instrumentation and the buyer's own effort combined. In the example this
   happens below (*C* + 960) / 214 incidents per year.
2. **No diagnostic gap.** The existing evidence already separates delayed reports from slip, for
   example with sensor-side timestamps and a belt-contact encoder. The cost is in the repair, not
   the diagnosis.
3. **Diagnosis is a small share.** Most incident hours are repair work that better evidence would
   not shorten, so rule 6 leaves little saving.
4. **The buyer does not bear the cost.** Visits are billed to the end user at a margin, and there is
   no warranty or penalty exposure. Fewer visits then reduce the buyer's service revenue. The end
   user may be the right buyer instead.
5. **Another cause dominates.** Most incidents come from sensor misdetection, jams, upstream feed
   spacing or another cause the two-cause model does not cover.
6. **The measurement cannot be added.** Sensor-side timestamping or a belt-contact encoder cannot be
   fitted to machines in service at an acceptable cost, or fitting it would affect certification or
   warranty.
