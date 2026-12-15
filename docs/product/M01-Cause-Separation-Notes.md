# Late-part cause separation: measurement notes

**Status:** Draft technical notes (M01.01) supporting the
[design-partner brief](M01-Design-Partner-Brief.md). This page describes a method, not an executed
test. M01.02 turns it into the reference-system specification.

## Setting

A part passes sensor S1 and then sensor S2, which is a distance *D* downstream along the belt. The
second detection arrives later than the controller expects. The review decides which of the
following cases explains it.

| Case | What physically happened |
|---|---|
| Delayed report | The part reached S2 on time. The report was delayed after it was timestamped. |
| Belt slips on roller | The roller turned normally, but the belt moved slower than the roller surface. |
| Part slips on belt | The belt moved normally, but the part fell behind its place on the belt. |
| Late detection at S2 | The part reached S2 on time. The detection fired late, before the timestamp. |
| Drive ran slow | The roller itself turned slower, for example during a ramp or at current limit. |

A clock fault mislabels when events happened. It is a timestamp fault, not a separate cause, and the
conditions below exclude it.

## Expected signatures

| Observation | Delayed report | Belt slips on roller | Part slips on belt | Late detection at S2 | Drive ran slow |
|---|---|---|---|---|---|
| S1 to S2 transit, from sensor-side timestamps | Nominal | Longer | Longer | Longer | Longer |
| S2 detection-to-receipt delay | Above normal | Normal | Normal | Normal | Normal |
| Belt speed against measured roller surface speed | Normal ratio | Below normal ratio | Normal ratio | Normal ratio | Normal ratio |
| Roller surface speed against commanded speed | Normal | Normal | Normal | Normal | Below |
| Belt travel between the two detections | *D* | *D* | More than *D* | More than *D* | *D* |
| Arrival at a later point, such as S3 or the next station | On time | Late | Late | On time | Late |

Part slip and late detection share their first five rows. Only a later detection point separates
them, because a part that really fell behind stays behind, while a late detection does not.

An early or false trigger at S1 also lengthens the measured transit. Compare the detection margins
of both sensors before attributing a long transit to S2.

## Conditions the evidence must meet

Where the buyer's evidence fails a condition, the finding names that condition as the missing
measurement.

1. **Timestamp point.** Timestamp each detection at the sensor edge, before any configurable input
   filter or debounce. Otherwise, the filter delay of each input must be known and constant. Any
   delay before the timestamp looks like late detection or part slip, not a delayed report.
2. **One clock.** Timestamp S1 and S2 on the same monotonic clock, with no step or synchronisation
   correction between the two detections. The resolution must be well below the late-part margin.
   Alarm logs that record to 1 s or 10 ms are often too coarse.
3. **Receipt delay.** The detection-to-receipt row needs the relation between the sensor-side and
   controller clocks, with offset and drift valid at the time of the incident. Without that
   relation, compare the receipt delays of S1 and S2 for the same part.
4. **Encoder capture.** Latch the belt-encoder count at each sensor edge with a hardware latch or
   touch probe, or sample it on the sensor-timestamp clock. A count read in a later controller scan
   includes the report delay, so a delayed report would look like part slip.
5. **Independent belt reference.** Measure the belt with a belt-contact encoder, such as an idler or
   a measuring wheel. Check that wheel against belt marks, because it can slip too. The motor's
   encoder is needed for the drive reference, but it cannot replace a belt-contact measurement.
6. **Drive reference.** Use the measured roller surface speed: roller or motor encoder, times the
   gear ratio, times the effective roller radius. Compare it with belt speed over the late part's own
   transit interval, against a normal ratio measured when there is no slip. Commanded speed or drive
   frequency alone is not enough, because motor slip, ramps, current limiting and transmission slip
   would then look like belt slip.
7. **Later detection point.** Record arrival at a third sensor or at the next station. It is the
   only way to separate part slip from late detection.

Receipt times alone satisfy none of these conditions. They show that a report was late, but not why.
