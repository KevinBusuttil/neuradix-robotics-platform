# Guarded benchtop conveyor: reference system and trial specification

**Status:** Draft proposal (M01.02). Nothing in this document is approved. The owner has not yet
selected the reference application. The plan default remains an "instrumented motor/sensor rig or
small mobile robot", and this conveyor is a motor/sensor rig variant offered for that choice.
Response limits, repeat counts, calibration and the operating envelope stay unapproved until the
responsible owner supplies them. No numeric value here is a pass criterion, and illustrative values
are marked as such. Runtime behaviour is unchanged, and no Manufacturing driver is started.

Related documents: [design-partner brief](M01-Design-Partner-Brief.md),
[cause-separation notes](M01-Cause-Separation-Notes.md) and the
[Gazebo-independent simulation contract](../implementation/Gazebo-Independent-Simulation-Acceptance.md).

## 1. Purpose

The rig reproduces late-part cases under instrumentation and shows how they are told apart. It
covers a delayed report, belt slip, part slip, late detection and a drive that ran slow. It is also
a candidate rig for Gate B, which needs an actual Uno R3, one 32-bit MCU and Linux Edge. For
Gate C, it is a candidate physical counterpart for the Gazebo-independent simulator.

## 2. System overview

```text
 S1          S2          S3            through-beam part sensors on the conveyor
  |           |           |
  +-----------+-----------+---> Uno R3: timestamps passages ---- USB serial ----+
  |           |           |                                                     |
  +-----------+-----------+---> reference recorder <--- belt encoder,           v
                                 (ground truth)    <--- roller encoder,    Linux Edge:
                                                   <--- driver enable/PWM, receipt, decision,
                                                   <--- sync line          recording
                                                                                |
 RP2040 board <------------------ USB serial: commands with validity -----------+
   | driver enable and PWM, forward only
   v
 motor driver --> motor --> drive roller --> belt
   ^
   hardware stop chain: emergency stop and guard interlock remove motor power,
   independently of every software component
```

## 3. Components and identities to record

| Item | Proposal | Record at bring-up | Status |
|---|---|---|---|
| Tiny board | Arduino Uno R3 (ATmega328P at 16 MHz) | Board revision, genuine or clone, USB-serial chip, bootloader, fuses, asset tag, toolchain | Planning default (NRX-PLAT-020) |
| MCU board | Raspberry Pi Pico (RP2040, non-wireless) | Board revision, RP2040 silicon revision, flash part, bootloader, asset tag, toolchain | Planning default in the Embedded Plan; a change needs a recorded decision |
| Edge host | A Linux computer with USB ports | Model, CPU, distribution, kernel, clock source, USB topology | Unresolved |
| Reference recorder | A logic analyser with at least 10 inputs on one sample clock, at 1 MS/s or faster: three sensors, two quadrature encoders, enable, PWM and sync | Model, firmware, sample rate, channel map, input thresholds, capture software version | Unresolved |
| Part sensors S1, S2, S3 | Through-beam optical sensors with digital outputs | Model, rated and measured response time, position, supply, output type, level matching | Unresolved |
| Belt-contact encoder | Incremental encoder on an idler or measuring wheel that rides on the belt | Counts per revolution, measured wheel circumference, mounting | Unresolved |
| Roller encoder | Incremental encoder on the motor shaft or the drive roller | Counts per revolution, gear ratio, measured effective roller radius | Unresolved |
| Motor and driver | Low-voltage DC gear motor and a driver with hardware enable and PWM inputs | Models, supply voltage, current rating, fault output, braking behaviour when disabled | Unresolved |
| Hardware stop chain | Emergency stop and guard interlock in series in the motor power path, with manual reset | Circuit drawing, components, approval record, functional test result | Design and approval required before any motion |
| Conveyor | Benchtop belt conveyor with a fixed guard | Belt type, guard design, tensioner, drag device if used | Unresolved |

## 4. Geometry and calibration quantities

Measure every quantity below and record it with its method and uncertainty. None has an approved
value.

| Symbol | Quantity | Unit |
|---|---|---|
| *x*1, *x*2, *x*3 | Positions of S1, S2 and S3 along the belt | mm |
| *D*12, *D*23 | Sensor spacings *x*2 − *x*1 and *x*3 − *x*2 | mm |
| *r*d | Effective drive-roller radius under load | mm |
| *r*m | Measuring-wheel radius | mm |
| *G* | Gear ratio from motor to drive roller | ratio |
| *k*n | Normal belt-to-roller speed ratio, measured with no slip | ratio |
| *t*s1, *t*s2, *t*s3 | Sensor response times, measured against the recorder | µs |
| *v* | Belt speed range for trials | mm/s |
| Part | Dimensions, mass, base material | mm, g |
| Tension | Belt tension setting and method | as recorded |

## 5. Roles and permitted outputs

| Node | Inputs | Permitted outputs | Forbidden |
|---|---|---|---|
| Uno R3: passage observer | S1, S2, S3 and the sync line | Passage reports over serial. One indicator LED driven under a lease, so that B05 can show a local lease-expiry response without motion. | Any motor, driver or motion output |
| RP2040: conveyor controller | Roller encoder, driver fault, sync line and commands from Edge | Driver enable and PWM duty, forward only, up to an owner-set maximum duty. Status reports. | Reverse drive. Any output without valid authority. Any path around the hardware stop chain. |
| Linux Edge: coordinator | Uno passage reports and RP2040 status | Commands to the RP2040 only, validated under the integrated A04 rules | Direct hardware outputs. Any dependency on a cloud service or AI. |
| Reference recorder | Sensor lines, both encoders, driver enable and PWM, and the sync line | None | Connection to the control software path |
| Hardware stop chain | Emergency stop and guard interlock | Removes motor power | n/a |

**Safe state of the RP2040:** zero output with the driver disabled. It applies when authority
expires, the link fails, the watchdog trips or a command is invalid. The owner approves this safe
state and its required response time before any motion. The hardware stop chain does not depend on
it.

**Command validity:** commands follow the integrated A04 rules. Each carries holder and capability
identity, the current generation, a strictly increasing sequence, and a source time and deadline on
a provisioned shared timeline. The RP2040 evaluates them on its own trusted local time. The A04.4
board generation store and the shared timeline between Edge and the RP2040 remain B04 and B03 work.

## 6. The five time points

Every trial record keeps these five points distinct. No time point may be inferred from another
without a recorded clock relation.

| Point | Definition | System under test | Ground truth |
|---|---|---|---|
| Event time | The part edge crosses a sensor beam, and the sensor output changes | Uno timestamp in the input interrupt, from `micros()` with 4 µs resolution. The 32-bit counter wraps after about 71.6 minutes. | Recorder edge on the sensor line |
| Receipt time | Edge decodes the report frame | Edge monotonic clock at frame decode | Edge clock only. A recorder marker needs an Edge output line, which is unresolved. |
| Command decision | Edge decides a command and records its identity, linked to the triggering reports | Edge monotonic clock | Edge clock only |
| Driver response | The RP2040 changes the driver enable or PWM output for an accepted command | RP2040 64-bit microsecond timer, logged with the command identity | Recorder edge on the enable or PWM line |
| Actual motion | Roller and belt speed change in response | RP2040 roller-encoder counts | Recorder roller and belt encoder counts |

**Clock relations.** Each board timestamps on its own clock. The reference recorder is the common
timebase for ground truth. A sync line, pulsed at a fixed period by the recorder or a separate pulse
source, is timestamped by the Uno, the RP2040 and the recorder. That gives offset and drift between
those clocks. Relating the Edge clock to the Uno clock needs a B03 mapping with rollover, reboot
epoch and uncertainty. Until that mapping exists, the report delay is measured differentially: the
receipt-time transit minus the event-time transit.

**Sensor response.** The sensor's own response time lies before both the Uno timestamp and the
recorder edge. Calibration measures it against a reference trigger, because a change in it is the
late-detection case.

## 7. Scenario traces

The values below are **illustrative only**. They show how the measurements separate the cases and
are not a proposed envelope. They use *D*12 = *D*23 = 300 mm, a belt speed of 100 mm/s, a normal
report delay of 5 ms and *k*n = 1.00. The delayed report adds 200 ms to the S2 report only. In the
slip case, the belt moves at 90% of the roller surface speed from before S1 until after S3.

| Measurement | Normal transit | Delayed report | Belt slip |
|---|---|---|---|
| S1 to S2 transit from Uno event times | 3.000 s | 3.000 s | 3.333 s |
| S1 to S2 transit from Edge receipt times | 3.000 s | 3.200 s | 3.333 s |
| S2 report delay, receipt minus event | 5 ms | 205 ms | 5 ms |
| Roller surface speed, from the roller encoder | 100 mm/s | 100 mm/s | 100 mm/s |
| Belt speed, from the belt-contact encoder | 100 mm/s | 100 mm/s | 90 mm/s |
| Belt-to-roller ratio against *k*n | 1.00 | 1.00 | 0.90 |
| Belt travel between event times | 300 mm | 300 mm | 300 mm |
| Belt travel between receipt times | 300 mm | 320 mm | 300 mm |
| S2 to S3 transit from Uno event times | 3.000 s | 3.000 s | 3.333 s |
| Uno S2 timestamp against recorder S2 edge, after clock mapping | Agree | Agree | Agree |

**How the cases separate:**

- **Delayed report against slip:** event-time transit and report delay differ, so each needs only
  the Uno timestamps and the Edge receipt times. Receipt times alone show a late part in both cases.
  Belt travel between receipt times would also misread the delayed report as part slip.
- **Belt slip against part slip:** belt slip lowers the belt-to-roller ratio while belt travel
  equals *D*12. Part slip keeps the ratio and gives more than *D*12.
- **Part slip against late detection:** part slip stays late at S3; late detection does not.
- **Drive ran slow:** the roller surface speed falls below the commanded speed while the ratio stays
  normal.

**Decision consequence.** If the Edge late-part detector used receipt times, the delayed report
would raise a false alarm. Any resulting stop command could then be measured through command
decision, driver response and actual motion. The trials compare detectors that use event times and
receipt times, so the rig measures the cost of a wrong decision.

**Missing measurement, by configuration:**

| Configuration | Cases that cannot be separated | Missing measurement |
|---|---|---|
| Edge receipt times only | Delayed report and every physical case | Sensor-side event timestamps |
| No belt-contact encoder | Belt slip and part slip | Belt-contact encoder |
| No S3 | Part slip and late detection | A later detection point |
| No roller encoder | Belt slip and drive ran slow | Measured roller speed |
| No reference recorder | Uno timestamp errors, such as interrupt latency, against true event times | Independent ground truth |

With all five measurements present, the five cases in the
[cause-separation notes](M01-Cause-Separation-Notes.md) have distinct signatures.

## 8. Trial structure

Each trial lists preconditions, procedure, measurements and expected signature. The pass criterion
and repeat count are left for the owner: no trial passes against an unfilled threshold.

| ID | Trial | Fault creation | Expected signature | Pass criterion and repeats |
|---|---|---|---|---|
| T0 | Calibration | None | Values for section 4 and clock relations | Owner to set |
| T1 | Normal transit | None | Nominal on every row | Owner to set |
| T2 | Delayed report | Delay inserted in the S2 report path after the Uno timestamp; method unresolved | Delayed-report column | Owner to set |
| T3 | Belt slip | Reduced tension or a controlled drag; method unresolved | Belt-slip column | Owner to set |
| T4 | Part slip | Method unresolved | Part slip in the notes | Owner to set |
| T5 | Late detection | Changed sensor response or trigger point; method unresolved | Late detection in the notes | Owner to set |
| T6 | Drive ran slow | Commanded ramp or current limit | Drive ran slow in the notes | Owner to set |
| T7 | Authority and link faults | Expired, stale and duplicate commands, link loss, RP2040 reboot, Uno timer wrap | Safe state within the approved response time; no expired command revived | Owner to set |
| T8 | Hardware stop | Emergency stop and guard opening during motion | Motor power removed without software | Owner to set |

**Before any motion:**

- An authorised target, a responsible operator and an approved procedure.
- Agreed limits, protections and independent observation.
- Stop criteria.

Stop the affected trial on unexplained motion, a missed limit or loss of observation. Flashing
either board also needs a specifically authorised target. Simulation runs of these trials belong to
M05 and do not replace physical results.

## 9. Project specification

The project language is decided in M03.01 (WP-B01), so this section lists content rather than
syntax. Units are explicit. No channel uses binary64, which the Uno rejects.

| Component | Target | Role | Existing foundation and status |
|---|---|---|---|
| `passage_observer` | Uno R3, generated static C++ | Timestamps S1 to S3 and sync pulses, and publishes passages | Generated C++ and AVR ABI checks exist. Firmware and physical execution remain B05. |
| `conveyor_drive` | RP2040, `no_std` Rust | Owns the driver behind the A08 permission boundary, applies validated commands and reports status | The embedded actuator adapter and command validity exist. The board package, generation store and physical response remain B04. |
| `coordinator` | Linux Edge | Detects late parts from event times, decides commands and records all channels | The reference gateway and bounded MCAP recording exist. Sessions and the executable Edge graph remain B06 and B07. |

| Channel | Producer | Fields and units |
|---|---|---|
| `passage` | Uno | Sensor ID (u8); sequence (u32); event time in µs on the Uno clock (u32, wrapping); boot epoch (u16) |
| `sync` | Uno and RP2040 | Node ID (u8); pulse count (u32); local timestamp in µs |
| `drive_command` | Edge | Belt speed setpoint in mm/s (f32), with the A04 validity fields from section 5 |
| `drive_status` | RP2040 | Applied duty (f32, 0 to 1); roller counts (i32); timestamp in µs on the RP2040 clock (u64); state (u8); last accepted command sequence |

The reference recorder is not part of the control graph. Its captures are imported as evidence with
their own identities.

## 10. Ownership and access

| Role | Responsibility | Status |
|---|---|---|
| Product owner | Selects the reference application and approves this specification | To be named |
| Platform lead | Gate A and B scope, and RFC decisions | To be named |
| Test/control owner | Envelope, calibration, thresholds, repeat counts and the simulation contract | To be named |
| Rig custodian | Holds the rig, boards and instruments, and controls access | To be named |
| Responsible operator | Runs physical trials under the approved procedure | To be named |
| Safety approver | Approves the guard, the hardware stop chain, the safe state and the procedure | To be named |

The rig location, storage, access scheduling and any remote access are unresolved. Remote access to
a powered rig is excluded unless the procedure approves it.

## 11. Unresolved decisions

1. Reference application: this conveyor, the default motor/sensor rig or a small mobile robot.
2. Edge host model, reference recorder model and sample rate.
3. Motor, driver, supply voltage, braking behaviour and maximum duty.
4. Sensor model, response time, and level matching to the 5 V Uno and the recorder.
5. Encoder resolutions and the measuring-wheel design.
6. Geometry, operating envelope and part set.
7. Safe-state response time, stop criteria and the T7 fault limits.
8. Methods for creating a delayed report, belt slip, part slip and late detection.
9. The shared timeline between Edge and the RP2040, and the Edge-to-Uno clock mapping (B03).
10. Whether Edge has an output line for receipt markers on the recorder.
11. Calibration methods, repeat counts and numerical thresholds for each trial.
12. Hardware stop chain design and approval, and guard design.
13. Rig location, custody and access.

## 12. RI-01 questions for the Manufacturing integration

This conveyor is a platform reference rig. It is not the RI-01 machine, and its selection does not
satisfy RI-01. The [Manufacturing note](../integrations/Neuradix-Manufacturing.md) needs separate
answers for each of the following:

- **Machine selection:** which named physical machine, its controller make, model and firmware, its
  interface, the commissioned protective systems, and access.
- **Robot or cell selection:** which robot or robot-cell workflow, its controller and firmware, its
  interface, its existing authority and safety functions, and access.
- **Owners:** an accountable owner for each selection, for the task and event contract, and for
  commissioning.
- **Adapter cost:**
  - Interface protocol and licensing; vendor SDK or option fees.
  - Gateway hardware.
  - Commissioning and test hours.
  - Production downtime for access.
  - Maintaining the controller and firmware matrix.
  - Safety review.
  - Who funds each item, and whether F03 capacity is pulled forward under a recorded decision.

No Manufacturing driver or adapter is started by this step.

## 13. Traceability

This specification supplies inputs only. It provides no acceptance evidence.

| Check | What this specification supplies |
|---|---|
| ACC-01 | A project with no cloud, AI or Gazebo dependency |
| ACC-02 | Named Uno and RP2040 boards, identities to record and binary64-free channels |
| ACC-05 | Command validity, safe state and the T7 fault trials |
| ACC-06 | The physical behaviour the virtual counterpart must model: slip, sensor response and report delay |
| ACC-10 | The configuration that Studio and the CLI will later edit and inspect |
| ACC-12 | Link loss and reboot trials in T7 |
| ACC-16 | No claim of support for any board, rig or adapter |
