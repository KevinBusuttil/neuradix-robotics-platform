# Late-part diagnosis review: design-partner brief

**Status:** Draft offer for discussion (M01.01), not yet tested with a customer. No buyer, baseline,
rig access or budget holder has been confirmed, so the [M01 decision](../../Neuradix_Claude_Code.md#m01-decision)
stays open. Fees are quoted privately and are not recorded in this public repository.

## The problem

On a conveyor-fed machine, a part that is reported late at a second, downstream sensor can trigger
a fault, a mis-sort or a stop. Two different causes produce the same symptom:

- **Delayed report.** The part reached the sensor on time, but the detection reached the controller
  late. Typical causes are input filtering, scan or poll periods, fieldbus or network queueing, a
  busy controller or a clock error. The motion was normal.
- **Physical slip.** The part really arrived late, because the belt slipped on its drive roller or
  the part slipped on, or was held back on, the belt.

If a delayed report is treated as slip, a mechanic re-tensions a belt that is fine. If slip is
treated as a reporting fault, a controls engineer lengthens a timeout and the wear continues.
Intermittent cases lead to repeat visits and "no fault found" reports.

## What separates the two causes

| Observation | Delayed report | Belt slips on roller | Part slips on belt |
|---|---|---|---|
| Transit between the two detections, from sensor-side timestamps on one clock | Nominal | Longer | Longer |
| Delay from detection to controller receipt, for the late report | Above its normal range | Normal | Normal |
| Belt speed from an independent belt-contact encoder, against drive speed | Nominal | Belt slower than drive | Nominal |
| Belt travel between the two detections, against sensor spacing | Equal | Equal | Greater |

Receipt times alone cannot separate these cases, because every case makes the report arrive late.
Sensor-side timestamps on one clock need no synchronisation for the transit row. The receipt-delay
row needs a known clock relation, or the difference of two receipt delays over the short transit.
The drive motor's own encoder is not an independent reference, because belt slip happens after it.

## The offer: a fixed-scope evidence review

- **Buyer:** the head of service or the engineering manager at a machine builder or automation
  integrator who holds the budget for service visits on the affected machine type.
- **Operator:** the buyer's controls or field-service engineer who knows the machine, supplies the
  evidence and joins the working sessions. Nobody operates the buyer's machine for this review.
- **Scope:** one machine type, one recurring late-part fault class and evidence the buyer already
  holds for an agreed period, typically the last 6 to 12 months. The review is remote, with up to
  two working sessions.
- **Evidence requested,** shared privately under agreement and never stored in this repository:
  service tickets and visit reports for the fault class; controller alarm and event logs with
  timestamps around incidents; sensor and encoder types, input filter and scan or poll settings and
  the fieldbus layout; sensor spacing, nominal belt speed and drive arrangement; belt and roller
  maintenance records; and the labour, visit and downtime figures for the
  [baseline sheet](M01-Baseline-Measurement-Sheet.md).
- **Deliverable:** a written finding with four parts.
  1. The filled baseline, with a source and confidence for each figure.
  2. For each examined incident: delayed report, belt slip, part slip, another cause, or cannot tell.
  3. Where the evidence cannot separate the causes, the specific missing measurement.
  4. Either a bounded instrumented pilot with go and no-go criteria, or a recommendation to stop.
- **Exclusions:** no connection to, or change of, live machine control. No software is installed on
  production equipment and there is no on-site instrumentation in this phase. This is not a safety
  assessment, risk assessment or certification. There is no guarantee of a root cause and no repair.
  The review needs no Neuradix software, cloud service or AI. The Neuradix platform is in
  development and is not offered here as a supported product.
- **Purchase decisions:** first, whether to buy the review, because the fault class recurs and
  costs the buyer time. Second, at delivery, whether to fund a pilot. Fund it only if the addressable
  annual saving exceeds the pilot's total first-year cost within the buyer's payback horizon and the
  finding names a measurement gap that can be closed. Otherwise stop. The
  [baseline sheet](M01-Baseline-Measurement-Sheet.md#findings-that-make-the-work-uneconomic) lists
  the findings that end the offer.

A proposed guarded benchtop conveyor (M01.02) would reproduce both faults under instrumentation for
a pilot. It is a proposal, not an available rig. The [interview guide](M01-Interview-Guide.md) is
used to qualify design partners before an offer is made.
