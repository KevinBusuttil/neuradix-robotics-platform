# Late-part diagnosis review: design-partner brief

**Status:** Provisional draft offer (M01.01), untested with customers; the
[M01 decision](../../Neuradix_Claude_Code.md#m01-decision) stays open. The
[decision record](M01-Decision-Record.md) lists the missing inputs. Fees are quoted privately,
never recorded here.

## The problem

On a conveyor-fed machine, a part reported late at a second sensor can trigger a fault, a mis-sort
or a stop. Two common causes look the same to the controller:

- **Delayed report.** The part reached the sensor on time, but its report reached the controller
  late, for example through scan or poll periods, network queueing or a busy controller.
- **Belt slip.** The part really arrived late because the belt slipped on its drive roller. A part
  slipping on the belt is a third case.

Mistaking one for the other sends the wrong engineer. Intermittent cases then end in repeat visits
and "no fault found" reports.

## What separates them

| Observation | Delayed report | Belt slips on roller | Part slips on belt |
|------------------|------|------|------|
| Transit time, from sensor-side timestamps | Nominal | Longer | Longer |
| Delay from detection to receipt | Above normal | Normal | Normal |
| Belt encoder speed against roller speed | Normal ratio | Belt slower | Normal ratio |
| Belt travel between detections | Sensor spacing | Sensor spacing | More |

Receipt times alone cannot separate these cases. The table assumes sensor-edge timestamps taken
before any input filter, with encoder counts latched at the same instants. See the
[cause-separation notes](M01-Cause-Separation-Notes.md) for these conditions and look-alike cases.

## The offer: a fixed-scope evidence review

- **Buyer:** the head of service or the engineering manager at a machine builder or automation
  integrator who holds the service budget for the affected machine type.
- **Operator:** the buyer's controls or field-service engineer who runs and maintains the machine
  and supplies the evidence. Nobody operates the buyer's machine for this review.
- **Scope:** one machine type and one recurring late-part fault class, using records from an agreed
  period of typically 6 to 12 months. The review is remote, with up to two working sessions.
- **Evidence requested:** tickets, visit reports, timestamped logs, sensor, encoder, filter and scan
  settings, geometry, drive details, maintenance records and the
  [baseline figures](M01-Baseline-Measurement-Sheet.md). Shared privately, never stored here.
- **Deliverable:** a written finding. It gives the filled baseline and a cause, or "cannot tell",
  for each examined incident. It names any missing measurement. It ends with either a bounded pilot
  with go and no-go criteria, or a recommendation to stop.
- **Exclusions:** no change to machine control. No software on production equipment and no on-site
  instrumentation in this phase. No safety assessment, certification, root-cause guarantee or
  repair. No Neuradix software, cloud service or AI is needed. The platform is in development and is
  not offered as a supported product.
- **Purchase decisions:** buy the review if the expected saving over the payback horizon covers
  every cost. At delivery, treat the review fee as spent. Fund a pilot only if the saving covers the
  remaining costs and the finding names a gap that can be closed. Otherwise stop: see the
  [two tests](M01-Baseline-Measurement-Sheet.md#two-purchase-tests).

A benchtop conveyor (proposed in M01.02) would demonstrate the method. A funded pilot would
instrument the buyer's machine under their authorised procedure, without changing its control.
