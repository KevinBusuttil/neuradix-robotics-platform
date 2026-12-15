# Guarded benchtop conveyor: reference system and trial specification

**Status:** Draft proposal (M01.02), revised after four rounds of automated review. Nothing in this
document is approved. The owners have not yet selected the reference application. The plan default
remains an "instrumented motor/sensor rig or small mobile robot", and this conveyor is a
motor/sensor rig variant offered for that choice. Response limits, repeat counts, calibration and
the operating envelope stay unapproved until the responsible owners supply them. No numeric value
here is a pass criterion, and illustrative values are marked as such. Runtime behaviour is
unchanged, and no Manufacturing driver is started.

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
 S1          S2          S3        through-beam part sensors
  |           |           |
  +-----------+-----------+--> Uno R3: timestamps passages; <== USB serial ==> Linux Edge:
                               gated indicator LED             passages up,    receipt, decision,
                                                               LED commands    clock mapping,
 sync pulse source (numbered markers) --> Uno, RP2040, recorder   down         recording
                                                                                    |
 RP2040 board <================ USB serial: drive commands with validity ===========+
   ^ roller and belt encoders, stop-chain status, motor supply present, driver fault, start input
   | one gated duty: driver enable and PWM, forward only; enable pulled to disabled
   v
 motor driver --> motor --> drive roller --> belt <-- measuring wheel (belt encoder)
   ^
 hardware stop chain: emergency stop and guard interlock remove motor power independently
 of every software component; restart needs the local start input (section 5)

 reference recorder, inputs only: S1-S3, both encoders, enable, PWM, motor terminal voltage,
 motor supply after the stop chain, motor current (comparator), stop-chain status, driver
 fault, start input, Uno LED, sync, belt-mark sensor, calibration trigger, fault-injection
 marker and an optional Edge marker line
```

## 3. Components and identities to record

| Item | Proposal | Record at bring-up | Status |
|---|---|---|---|
| Tiny board | Arduino Uno R3 (ATmega328P at 16 MHz) | Board revision, genuine or clone, USB-serial chip, bootloader, fuses, clock source, auto-reset behaviour, pin and interrupt allocation, asset tag, toolchain | Planning default (NRX-PLAT-020) |
| MCU board | Raspberry Pi Pico (RP2040, non-wireless) | Board revision, RP2040 silicon revision, flash part, bootloader, power source, asset tag, toolchain | RP2040 is the Embedded Plan's planning default. The Pico board is this proposal's choice, pending selection. |
| Edge host | A Linux computer with USB ports | Model, CPU, distribution, kernel, clock source, time-synchronisation service, USB topology | Unresolved |
| Sync pulse source | A separate pulse generator that sends a numbered marker at a fixed interval, for example with the marker number in a pulse-width code | Model, period, marker code, output level per destination | Unresolved |
| Reference recorder | A logic analyser with at least 21 digital inputs on one sample clock, listed in section 2, one of them optional. Motor current enters through a comparator, or an analog channel replaces that input. | Model, firmware, sample rate, channel map, input thresholds, isolation, capture software version | Unresolved |
| Part sensors S1, S2, S3 | Through-beam optical sensors with digital outputs | Model, rated and measured response time, position, supply, output type, level matching | Unresolved |
| Calibration reference | A trigger with a known, fast response at each beam position, read by the recorder | Method, response time and its uncertainty | Unresolved |
| Belt-contact encoder | Incremental encoder on a measuring wheel that rides on the belt, read by the RP2040 and the recorder | Counts per revolution, measured wheel circumference, mounting | Unresolved |
| Belt marks | Marks on the belt, read by a mark sensor on the recorder, to check the measuring wheel for slip | Mark spacing, belt length, sensor model | Unresolved |
| Roller encoder | Incremental encoder on the motor shaft or the drive roller | Counts per revolution, gear ratio, measured effective roller radius | Unresolved |
| Motor and driver | Low-voltage DC gear motor and a driver with hardware enable and PWM inputs. An external pull holds enable at disabled. A direction input, if present, is wired to forward. | Models, supply voltage, current rating, fault output, enable polarity and pull, direction wiring, braking behaviour when disabled | Unresolved |
| Hardware stop chain | Emergency stop and guard interlock in series in the motor power path, with manual reset. An auxiliary status contact is read by the RP2040, on an edge-latching input, and by the recorder. A motor-supply-present signal, taken after the chain, is read the same way. It detects loss at a threshold above the driver's undervoltage lockout, with a load or decay that back-EMF and bus capacitance cannot hold up. | Circuit drawing, components, restart-prevention method, delay between auxiliary and main contacts, approval record, functional test result | Design and approval required before any motion |
| Local start input | A momentary start button at the rig, operated by the responsible operator and read by the RP2040 and the recorder | Model, wiring, position | Design and approval required before any motion |
| Conveyor | Benchtop belt conveyor with an interlocked movable guard, or a fixed guard with an interlocked access door. The part infeed is outside the guard. | Belt type, guard and door design, infeed, tensioner, drag device if used | Unresolved |

**Electrical interface.** RP2040 inputs are 3.3 V and are not 5 V tolerant. The Uno uses 5 V logic,
and a 3.3 V signal sits close to its input-high threshold. Each shared signal needs a recorded
level-matching or buffering design. That covers sync, the sensors, both encoders, driver fault,
stop-chain status, motor supply present, the start input, the Uno LED, enable and PWM. Signals from
the motor side reach the recorder through isolation or a divider. Recorder thresholds are set per
channel.

**Recorder sample rate.** At least 1 MS/s resolves sensor edges well below the Uno's 4 µs
resolution. The encoders may need more. The rate follows from the fastest quadrature edge rate at
the top of the envelope, with a stated minimum number of samples per edge. Check it again once the
encoder resolutions are chosen.

## 4. Geometry and calibration quantities

Measure every quantity below and record it with its method and uncertainty. None has an approved
value.

| Symbol | Quantity | Unit |
|---|---|---|
| *x*1, *x*2, *x*3 | Positions of S1, S2 and S3 along the belt | mm |
| *D*12, *D*23 | Sensor spacings *x*2 − *x*1 and *x*3 − *x*2 | mm |
| *r*d | Effective drive-roller radius under load | mm |
| *r*m | Measuring-wheel radius | mm |
| *c*m | Measuring-wheel counts per belt lap, checked against belt marks | counts |
| *G* | Gear ratio from motor to drive roller | ratio |
| *k*n | Normal belt-to-roller speed ratio, measured with no slip | ratio |
| *f*(*u*) | Roller surface speed against selected duty *u* under nominal load | mm/s |
| *t*s1, *t*s2, *t*s3 | Sensor response times, measured against the calibration reference | µs |
| Clock rates | Uno and RP2040 clock rates and offsets against the recorder, from the sync line | ratio, µs |
| *v* | Belt speed range for trials | mm/s |
| Part | Dimensions, mass, base material | mm, g |
| Tension | Belt tension setting and method | as recorded |

## 5. Roles and permitted outputs

| Node | Inputs | Permitted outputs | Forbidden |
|---|---|---|---|
| Uno R3: passage observer | S1, S2, S3, the sync line and LED commands from Edge | Passage and sync reports over serial. One indicator LED, gated under the Uno's own grant, so that B05 can show a local response to lost commands without motion. | Any motor, driver or motion output |
| RP2040: conveyor controller | Roller encoder, belt encoder, stop-chain status, motor supply present, driver fault, local start input, sync line and commands from Edge | One gated duty from 0 to an owner-set maximum. The driver derives enable from it, with zero meaning disabled, and sets PWM. Status and decision reports. | Reverse drive. Closed-loop speed control that changes the output without a command. Any output without valid authority. Any path around the hardware stop chain. |
| Linux Edge: coordinator | Uno passage and sync reports and RP2040 reports | Drive commands to the RP2040 and LED commands to the Uno, under the integrated A04 rules. Optionally, one marker line to the recorder only. | Any motor, driver or motion output. Granting authority to either board. Any dependency on a cloud service, AI, ROS or Gazebo. |
| Sync pulse source | None | Sync pulses to the Uno, the RP2040 and the recorder | Any other output |
| Reference recorder | The inputs listed in section 2 | None | Any output, and any connection to the control software path |
| Hardware stop chain | Emergency stop and guard interlock | Removes motor power. Reports its status to the RP2040 and the recorder. | Restarting motion on reset |

**Safe state of the RP2040.** The safe output is a selected duty of zero, which disables the driver
and lets the belt coast. It applies when authority expires, the link fails, a command fails
validity or is non-finite, the stop chain opens, the motor supply drops or the driver reports a
fault. The safe state is also a motion outcome: the belt stops within a stopping time and distance
that the safety approver sets for coasting. If coasting cannot meet that time, a brake is needed.
It must engage without firmware whenever the driver enable is at its disabled or pulled default,
as well as when the stop chain removes power. A firmware-dependent brake can only supplement it.
The safety approver approves the safe state, its response time and the stopping time before any
motion. The hardware stop chain does not depend on it.

**Without firmware.** An external pull holds the driver enable at disabled whenever the RP2040 is
unpowered, in reset or in its USB bootloader. A stalled core keeps driving enable and PWM at their
last state, so the pull does not cover a stall. The firmware therefore enables the hardware
watchdog before the first grant, with a timeout inside the approved response time. It feeds the
watchdog only after a completed gate evaluation, so a hung evaluation is caught. The watchdog
reset must cover the IO and PWM blocks, so that enable returns to its pulled default. The RP2040
watchdog can be set to pause while a core is halted by a debugger, so the stop chain stays open
whenever a debug probe is attached. The safety approver decides whether to add an enable that needs
continuous toggling, such as a charge pump or an external watchdog. The driver's direction input, if
it has one, is wired to forward.

**Restart prevention.** Each of the following sets a latch that holds the RP2040 in its safe state:

- A stop-chain opening, captured on an edge-latching input so a brief guard opening is not missed.
- A loss of motor supply after the stop chain, captured the same way. Alternatively, the stop
  chain drops out and stays out on supply loss; the safety approver chooses.
- A driver fault.
- Link loss, and the expiry or revocation of the RP2040's grant.
- Any RP2040 boot or power restoration.

The safety approver decides which other safe-state entries also latch. Only the local start input,
operated by the responsible operator, clears the latch, and only under these conditions:

- The press is a new transition seen after the latch was set. A start input held at boot is a
  fault.
- The stop chain reads closed and the motor supply is present.
- The driver-fault line is clear and the link is up.

A start pressed while any of these conditions fails is ignored. A valid start begins the RP2040's
trusted startup, which reserves and grants a new generation and then provisions Edge with it. Each
board grants and renews its lease only on its own trusted side, and the RP2040 renews only while no
latch is set. Any RP2040 grant after expiry or revocation needs the local start. The Uno grants at
boot, and its lease lasts for that boot. Its LED responds to lost commands through held-command
expiry, not lease expiry. Decision 16 sets the lease duration and renewal period. Neither an Edge
message, nor a stop-chain reset, nor a closed guard can clear the latch. The coordinator never
issues commands in response to stop-chain closure alone. The safety approver decides whether the
stop chain also needs a hardware start circuit. Without one, restart prevention depends on RP2040
firmware that does not exist yet: no current code reads a stop-chain, supply or start input, and
the latch is B04 work.

**Command validity and limits.** Drive commands carry a duty, not a speed. The A08 gate's limits
are 0 to the owner-set maximum, so forward-only is the gate's minimum. The integrated gate rejects
a non-finite command into the safe state. It clamps a finite out-of-range duty to 0 or to the
maximum, applies it and reports it as range-clamped. The gate also needs a slew rate, in duty per
second, which limits decreases as well as increases.

The gate is not an interpolator. It moves the output only when it evaluates a command, by at most
the slew rate multiplied by the time since its previous evaluation. Between commands it holds the
last output. A stop sent as duty-zero commands therefore needs Edge to repeat the command at a
stated period, and the effective ramp follows from that period and the gate's evaluation period.
If Edge stops sending, the duty holds until the held command expires and the gate enters the safe
state. Only entry to the safe state is immediate.

Control is open loop: the RP2040 never changes duty without a command, so a slow drive stays
visible. Edge turns a desired belt speed into a duty with the T0 calibration *f*(*u*). That
conversion is not trusted to enforce limits. Commands follow the integrated A04 rules. Each carries
holder and capability identity, the current generation, a strictly increasing sequence, and a
source time and deadline on a provisioned shared timeline. Commands cannot grant, renew or revoke
authority. Each board reserves and grants its own generation in its trusted startup and evaluates
commands on its own trusted local time. Work outstanding:

- B04: the A04.4 board generation store; the stop-chain, supply and start inputs; the latch; the
  watchdog; and, with A08 board qualification, exclusive ownership of the enable and PWM pins and
  the live execution mode of the RP2040 binding.
- B03: the shared timeline between Edge and each board.
- A04 (M02.05): requiring reserved permissions at live startup.
- B05: an AVR C/C++ command gate and a Uno generation store in EEPROM, meeting the A04.4 rules.
  None exists yet. The A04 fields include a 128-bit generation and 128-bit nanosecond times, which
  AVR needs to handle with multi-byte arithmetic or a reduced profile, decided in B05 or an RFC.
- B04 and B05, with an epoch registry: provisioning each board's generation store with a
  registry-issued epoch. A blank store fails closed until then, and no provisioning tool or
  registry exists yet.
- B04, B05 and B06: the interface by which each board provisions its generation to Edge, and any
  stop request that the RP2040's trusted side would turn into a revoke.

**Trusted boundary.** The validity fields are not authentication, and numeric identities are not
credentials. The Edge host and both USB links are trusted, not authenticated. Requirements by owner:

- **B06 and B07**, because no serial session exists yet: during operation, only the coordinator
  process opens the Uno and RP2040 serial ports and receives the current generations. Studio,
  replay, simulation and other tools do not open those ports during operation.
- **B04, with A08 board qualification:** the A08 adapter's driver holds the only handle to the
  enable and PWM pins. No other firmware path, interrupt or DMA transfer writes them. The RP2040
  binding runs in live execution mode.
- **The approved procedure:** a hardware-in-the-loop run either isolates motor power or replaces the
  motor driver.

Graph roles, simulation, replay and UI requests cannot bypass this local physical authority.

**Maintenance mode.** Flashing, debugging and store provisioning happen in a separate maintenance
mode:

1. The coordinator stops and releases the ports.
2. The stop chain is open for the whole session, including any debug probe.
3. A separately authorised CLI or Studio service takes the port. It flashes, or provisions a
   generation store with a registry-issued epoch over a channel separate from command ingress
   while no grant is active.
4. The firmware identity is recorded and verified.
5. The coordinator resumes, and the RP2040 starts latched until the local start.

## 6. The five time points

Every trial record keeps these five points distinct. Event time and driver response each have two
instants. No time point may be inferred from another without a recorded clock relation.

| Point | Definition | System under test | Ground truth |
|---|---|---|---|
| Event time: beam crossing | The part edge physically crosses a sensor beam | Not observed directly | Sensor output change minus the calibrated response time *t*s, checked against arrival at S3 |
| Event time: sensor output change | The sensor output changes, at the leading and trailing edges of the part | Uno timestamp on one Uno timebase, from `micros()` in an input interrupt or from Timer1 input capture converted to that timebase (see "Uno inputs and reset") | Recorder edge on the sensor line |
| Receipt time | Edge decodes the report frame | Edge monotonic clock at frame decode | Edge clock only. With the optional marker line, the marker edge offset by the marker's characterised output latency. |
| Command decision | Edge decides a command and records its identity, linked to the triggering reports | Edge monotonic clock | Edge clock only |
| Driver response: controller output | The RP2040 changes the enable or PWM output for an accepted command or a safe-state entry | RP2040 64-bit microsecond timer, logged in `drive_decision` with the command identity or latch cause, outcome, reason and flags. That includes held-command expiry found on an idle tick. Slewing can apply a command only in part. | Recorder edge on the enable or PWM line. A duty change takes effect at the next PWM period boundary, so the logged write and this edge can differ by up to one PWM period. |
| Driver response: driver output | The driver changes the voltage at the motor terminals | Not observed | Recorder channel on the motor terminal voltage. The edge is the start or end of PWM switching, at a recorded measurement point and threshold. After the driver is disabled, back-EMF from a coasting motor keeps the terminal voltage up, so this channel marks the end of switching, not stopped motion. At 100% duty there is no switching to end, and motor current gives the instant instead. |
| Actual motion | Roller and belt speed change in response, and the belt stops when commanded or when power is removed | RP2040 roller and belt encoder counts | Recorder roller and belt encoder counts, and the belt-mark sensor |

The stop-chain status edge times the switch, not the power path. T0 characterises the delay
between the auxiliary and main contacts. Motor current is the T8 evidence that power was removed,
and a T8 case with the RP2040's stop-chain response disabled shows that the chain alone removes
it. The supply channel after the chain can stay up from back-EMF and the driver's bus
capacitance.

**Response-time reference instants.** Each T7 and T8 response time is measured on the recorder
from a reference instant that depends on the fault class:

- **Rejected command:** the RP2040's logged evaluation time of that command, mapped through sync.
- **Held-command expiry, including link loss:** the earliest of four instants: lease expiry, the
  command's deadline, source time plus the maximum age, and last acceptance plus the command
  watchdog timeout. Record these limits with each trial. Deadlines are on the shared timeline, so
  they reach the recorder through the B03 relation and then the sync line.
- **Reboot, power cycle and stall:** the fault-injection marker. For a stall, test firmware toggles
  the marker just before the injected hang, and the last watchdog feed is also recorded.
- **Driver fault, stop chain and supply loss:** their own edges.
- **Uno LED:** the earliest of the same four instants on the Uno.

**Clock relations.** Each board timestamps on its own clock, and the recorder is the common
timebase for ground truth. The separate pulse source drives the sync line with numbered markers at
a fixed interval, so each pulse can be identified after a reboot or a missed pulse. The Uno, the
RP2040 and the recorder timestamp it, which gives offset and rate between those three clocks. Edge
is not on the sync line. Relating the Edge clock to the Uno clock needs a B03 mapping with
rollover, reboot epoch and uncertainty. A mapping estimated over the same serial link absorbs the
constant part of the report delay into its offset. It can therefore measure changes in report
delay but not the baseline delay. The baseline needs the optional Edge marker line. T0
characterises the marker's own output latency and jitter. The mean latency is subtracted, and the
jitter is carried as uncertainty in the absolute delay. A marker driven through a USB-attached
output adds latency comparable to the delay it measures.

**Differential report delay.** Until a mapping exists, measure the change in report delay
differentially: the S1-to-S2 receipt-time transit minus the S1-to-S2 event-time transit. This
equals the S2 report delay minus the S1 report delay. Before differencing, rescale Uno intervals to
recorder time with the sync-derived rate. Edge time drifts too. Record `CLOCK_MONOTONIC_RAW`, which
avoids time-synchronisation slewing but keeps the host oscillator's rate error. Then estimate the
Edge rate from the long-run relation between receipt times and rescaled event times. Without rate
correction, the error is about the transit multiplied by the rate difference. For example, a rate
difference of 0.5% over a 3 s transit gives 15 ms. State the residual uncertainty and keep it below
the smallest delay change the trials must resolve, which the test/control owner sets.

**Belt position at passages.** The RP2040 counts the belt encoder and latches the count at each
sync edge. Edge maps each passage to sync time and interpolates the belt position between the
latches either side of it. That meets notes condition 4 through a recorded clock relation. The
error is the sum of three terms:

- Belt speed multiplied by the mapping uncertainty.
- The interpolation error over one sync period while speed changes, for example at slip onset.
- One count.

The recorder captures the same encoder independently.

**Sensor response.** The sensor's own response time lies between the beam crossing and both the
Uno timestamp and the recorder edge. The recorder therefore cannot show a late detection on its
own, because the Uno and the recorder agree, both late. T0 measures each sensor's response time
against the calibration reference. During trials, late detection at S2 shows as a late S2 output
with on-time arrival at S3.

**Uno inputs and reset.** The ATmega328P has two external interrupt pins and one input-capture
pin. Other inputs need pin-change interrupts, which are shared per port, fire on both edges and are
decoded in software from the pin state. There are two timestamp methods:

- **Input interrupt:** reads `micros()`, with 4 µs resolution. Its 32-bit counter wraps after about
  71.6 minutes.
- **Timer1 input capture:** latches Timer1 instead of `micros()`. It needs its own extended counter,
  resolution and wrap, and serves one signal at most.

Every Uno timestamp, for S1 to S3 and sync, is expressed on one extended Uno timebase. If input
capture is used, its value is converted to that timebase by a recorded conversion. The unit,
resolution and wrap of the `passage` and `sync_uno` time fields follow from that timebase.

Record, for S1 to S3 and sync:

- The pin.
- The interrupt type and edge polarity.
- Which signal, if any, uses input capture.

Set minimum sensor and sync pulse widths above the worst-case interrupt latency. On an Uno R3,
opening the USB serial port normally resets the ATmega328P. Record whether this auto-reset is
disabled. Each node keeps a boot epoch in non-volatile memory and increments it on every boot.

## 7. Scenario traces

The values below are **illustrative only**. They show how the measurements separate the cases and
are not a proposed envelope. They assume:

- *D*12 = *D*23 = 300 mm.
- A roller surface speed of 100 mm/s, and *k*n = 1.00, so the normal belt speed equals the roller
  speed.
- A report delay of 5 ms at every sensor. The delayed report adds 200 ms to the S2 report only.
- In the slip case, the belt moves at 90% of the roller surface speed from before S1 until after S3.
- Clock rates are already corrected as described in section 6.

| Measurement | Normal transit | Delayed report | Belt slip |
|---|---|---|---|
| S1 to S2 transit from Uno event times | 3.000 s | 3.000 s | 3.333 s |
| S1 to S2 transit from Edge receipt times | 3.000 s | 3.200 s | 3.333 s |
| S2 minus S1 report delay, differential (section 6) | 0 ms | 200 ms | 0 ms |
| Roller surface speed, from the roller encoder | 100 mm/s | 100 mm/s | 100 mm/s |
| Belt speed, from the belt-contact encoder | 100 mm/s | 100 mm/s | 90 mm/s |
| Belt-to-roller ratio against *k*n | 1.00 | 1.00 | 0.90 |
| Belt travel between S1 and S2 event times | 300 mm | 300 mm | 300 mm |
| Belt travel between S1 and S2 receipt times, as a receipt-time detector would compute it | 300 mm | 320 mm | 300 mm |
| S1 to S3 transit from Uno event times | 6.000 s | 6.000 s | 6.667 s |
| Uno S2 timestamp against recorder S2 edge, after clock mapping | Agree | Agree | Agree |

The absolute report delay, 5 ms normally and 205 ms when delayed, needs the optional Edge marker
line. A mapping derived over the serial link gives only the change. The receipt-time travel row
needs belt counts on the Edge timeline, which requires the Edge-to-RP2040 relation from B03.

**How the cases separate:**

- **Delayed report against slip:** the event-time transit and the differential delay differ, so
  each needs only the Uno timestamps and the Edge receipt times. At S2, receipt times alone show a
  late part in both cases. Belt travel between receipt times would also misread the delayed report
  as part slip.
- **Belt slip against part slip:** belt slip lowers the belt-to-roller ratio while belt travel
  equals *D*12. Part slip keeps the ratio and gives more than *D*12.
- **Part slip against late detection:** judge arrival at S3 against the S1-based schedule. Part slip
  stays late, and late detection at S2 does not. Use the S1-to-S3 transit, not the S2-to-S3
  transit. Part slip confined to S1–S2 leaves the S2-to-S3 transit nominal, and late detection at
  S2 shortens it. An early or false trigger at S1 also makes S3 late against the S1-based
  schedule. Before calling a long transit part slip, check for it, as the notes require. Compare
  the S1 and S2 detection margins where the chosen sensor reports one (decision 4). Also compare
  the S1 pulse length with the S2 and S3 pulses of the same part, from the leading and trailing
  edges in `passage`. A lengthened S1 pulse alone does not settle it, because slip while the part
  crosses S1 lengthens it too.
- **Drive ran slow:** the roller surface speed falls below *f*(*u*) for the selected duty, while the
  ratio stays normal.

The platform under test makes each separation above from its own channels: Uno event times, Edge
receipt times, and RP2040 roller and belt counts. The exception is the belt-mark check on the
measuring wheel, which only the recorder makes. The recorder checks each separation independently.
It alone shows timestamp errors, such as interrupt latency.

**Decision consequence.** A late-part alarm is a timeout on a missing S2 report, and a missing
report can only be judged on Edge receipt time. A detector that uses event times therefore needs a
declared maximum report wait, which the test/control owner sets. It waits up to that bound, then
judges lateness from the event time. A report delayed beyond the wait still raises the alarm. A
detector that uses receipt times raises a false alarm whenever a report is delayed beyond its
margin. The trials compare the two detectors and measure the false-alarm rate and the added
decision latency. Any resulting stop is followed through command decision, controller output,
driver output and actual motion, so the rig measures the cost of a wrong decision. A stop can be
sent as duty-zero commands repeated at the Edge command period. Each command lowers the duty by at
most the slew rate multiplied by the time since the gate's previous evaluation. Idle ticks between
commands use up time without moving the output, so the effective ramp depends on both periods. A
stop request that the RP2040 turns into a revoke would be immediate and would latch, but needs new
B04 interface work. Decision 12 sets the periods and chooses between the two.

**Missing measurement, by configuration:**

| Configuration | Cases that cannot be separated | Missing measurement |
|---|---|---|
| Edge receipt times in place of Uno event times, all else present | Delayed report and late detection at S2. Delayed report and part slip until the part reaches S3. | Sensor-side event timestamps |
| No belt-contact encoder | Belt slip and part slip | Belt-contact encoder |
| No belt-mark check | A slipping measuring wheel and belt slip | Belt marks checked against the measuring wheel |
| No S3 | Part slip and late detection | A later detection point |
| No roller encoder | Belt slip and drive ran slow | Measured roller speed |
| No reference recorder | Uno and RP2040 timestamp errors, such as interrupt latency, against independent edges. A slipping measuring wheel and belt slip. Driver-output and stop timing in T7 and T8. | Independent ground truth |

With every measurement present, including the belt-mark check, the five cases in the
[cause-separation notes](M01-Cause-Separation-Notes.md) have distinct signatures.

## 8. Trial structure

Each trial lists preconditions, procedure, measurements and expected signature. The pass criterion
and repeat count are left for the owners: no trial passes against an unfilled threshold. T7 and T8
report the controller-output time and the motion-stop time separately.

| ID | Trial | Fault creation | Expected signature | Pass criterion and repeats |
|---|---|---|---|---|
| T0 | Calibration | None | Values for section 4, sensor response times against the calibration reference, measuring-wheel counts per lap against belt marks, clock rates and offsets, the Edge marker's latency and jitter, and the delay between the stop chain's auxiliary and main contacts | Owner to set |
| T1 | Normal transit | None | Nominal on every row | Owner to set |
| T2 | Delayed report | Delay inserted in the S2 report path after the Uno timestamp; method unresolved | Delayed-report column, and the decisions of both detectors | Owner to set |
| T3 | Belt slip | Reduced tension or a controlled drag, set up with the stop chain open or applied from outside the guard; method unresolved | Belt-slip column, with the belt-mark check repeated | Owner to set |
| T4 | Part slip | Method unresolved; set up with the stop chain open | Part slip in the notes, with the belt-mark check repeated | Owner to set |
| T5 | Late detection | Changed sensor response or trigger point; method unresolved | Late detection in the notes | Owner to set |
| T6 | Drive ran slow | Driver current limit, added load or reduced supply, at a fixed selected duty | Roller speed below *f*(*u*) with a normal ratio. A separate gate slew-limit case shows, in `drive_decision`, a selected duty below the commanded duty, flagged as slew-limited, with the roller consistent with *f*(*u*). | Owner to set |
| T7 | Authority, link and power faults | See the list below | See the list below | Owner to set |
| T8 | Hardware stop | See the list below | See the list below | Owner to set |

**T7 faults:**

- Expired, stale, duplicate, future-skewed and non-finite commands.
- Negative and over-maximum duty.
- Wrong generation and unknown binding.
- Link loss, and reconnection that replays old commands.
- RP2040 reboot, power cycle and USB unplug and replug, each while Edge still sends commands.
  Bootloader entry. Coordinator restart. A start held closed through a reboot.
- Motor supply interrupted and restored while Edge still sends commands.
- Firmware stall with PWM running, ending in a watchdog reset.
- RP2040 timer rollover. Its 64-bit timer never rolls over in practice, so this needs an approved
  test hook that injects a start value. Without one, record the gap.
- Uno reset on host reconnect, and Uno timer wrap.
- Driver fault.

**T7 expected signature:**

- No output from an invalid, non-finite or old command, and no expired grant revived.
- Negative and over-maximum duty clamped to 0 or to the maximum, applied and reported as
  range-clamped, as the integrated gate does. Whether out-of-range duty should instead enter the
  safe state is an A04 decision, not M01 work.
- Safe output within the approved response time, and within the watchdog timeout for a stall.
- No motion while the RP2040 is unpowered, in reset or in its bootloader.
- After any latch, no motion until the local start, even while Edge still sends commands.
- A start held closed through an RP2040 reboot causes no motion and is reported as a fault.
- The Uno LED turns off when its held command expires, at the earliest of the four instants in
  section 6.
- Passages lost during an Uno reset show as a gap with a new boot epoch.
- Across an Uno timer wrap, transits and the sync mapping stay continuous, with no lost or
  misordered passage.

**T8 cases.** Each stop case expects motor power removed and the belt stopped within the approved
stopping time:

- Emergency stop and guard opening during motion.
- A brief guard opening and closing.
- The same stops with the RP2040's response to the stop-chain input disabled in approved test
  firmware. Motor current must still fall, which shows that the stop chain alone removed power.

Each restart case expects no motion until the local start:

- With an injected command stream that continues throughout, testing the RP2040 latch:
  - Stop-chain reset and guard closing.
  - Start pressed while the stop chain is still open, then the chain reset.
- With the coordinator unmodified: the Edge record shows no `drive_command` between the stop and
  the provisioning that follows the local start.

**Before any motion:**

- An authorised target, the responsible operator and an approved procedure.
- Agreed limits, protections and independent observation.
- Stop criteria.
- The hardware stop chain, the local start input and restart prevention approved and
  functionally tested.
- The RP2040 watchdog enabled, fed only after a completed gate evaluation, with its timeout
  verified.
- Both board generation stores provisioned with a registry-issued epoch.
- No debug probe attached unless the stop chain is open.
- The safe state, its response time and the stopping time approved by the safety approver.
- Firmware identities recorded and verified.

Flashing, physical trials and fault injection on real equipment need a specifically authorised
target, the responsible operator and an approved procedure. Flash only in the maintenance mode of
section 5, with the stop chain open from the start of the session until the first boot is
complete, and verify the firmware identity before restoring motor power. Stop the affected trial on
unexplained motion, a missed limit or loss of observation. Simulation runs of these trials belong
to M05 and do not replace physical results.

## 9. Project specification

The project language is decided in M03.01 (WP-B01), so this section lists content rather than
syntax. Units are explicit. Field types are those the contract language supports today: `bool`,
`int32`, `uint32`, `uint64` and `float32`. No channel uses binary64, which the Uno rejects. The A04
validity fields travel in the command metadata, not as channel fields.

| Component | Target | Role | Existing foundation and status |
|---|---|---|---|
| `passage_observer` | Uno R3, generated static C++ | Timestamps S1 to S3 and sync pulses, publishes passages and drives the gated indicator LED | Generated C++ and AVR ABI checks exist. No AVR C/C++ command gate or generation store exists. Firmware, the gate, the store and physical execution remain B05. |
| `conveyor_drive` | RP2040, `no_std` Rust | Owns the driver behind the A08 permission boundary, applies validated duty commands, counts both encoders, reads the stop-chain and start inputs, holds the restart latch and reports status | The embedded actuator adapter (A08), with a board-independent duty-cycle stand-in driver, and command validity (A04) exist. The board package, generation store, stop-chain and start inputs, latch, watchdog and physical response remain B04. |
| `coordinator` | Linux Edge | Detects late parts from event times with a declared maximum report wait, decides commands, maps clocks and records all channels | A reference host gateway (WP-A02.5, merged in PR #34; M02.01 reconciled the capability register, which had listed it as proposed) routes simulated frames to generated decoders. It opens no serial port and has no link session. Bounded MCAP recording exists. Serial sessions and the executable Edge graph remain B06 and B07. |

| Channel | Producer and consumer | Fields and units |
|---|---|---|
| `passage` | Uno to Edge | Sensor ID (`uint32`); edge (`bool`: leading or trailing); boot epoch (`uint32`); sequence (`uint32`); event time on the Uno timebase (`uint32`, wrapping; unit and wrap from section 6) |
| `sync_uno` | Uno to Edge | Boot epoch (`uint32`); marker number (`uint32`); pulse index since the marker (`uint32`); timestamp on the Uno timebase (`uint32`, wrapping) |
| `uno_led` | Edge to Uno | LED value (`float32`, 0.0 or 1.0; gate limits 0 to 1, with a slew rate that allows a single step), with A04 command metadata. B05 confirms the encoding (decision 18). |
| `drive_command` | Edge to RP2040 | Duty (`float32`, gate limits 0 to the owner-set maximum), with A04 command metadata |
| `sync_rp2040` | RP2040 to Edge | Boot epoch (`uint32`); marker number (`uint32`); pulse index since the marker (`uint32`); timestamp in µs on the RP2040 clock (`uint64`); belt count latched at the sync edge (`int32`) |
| `drive_decision` | RP2040 to Edge: one per evaluated command, one per idle-tick evaluation that changes the outcome, and one per latch entry | Boot epoch (`uint32`); timestamp in µs on the RP2040 clock (`uint64`); evaluated sequence (`uint64`, zero for an idle tick or a latch); commanded duty (`float32`); selected duty (`float32`); outcome (`uint32`: accepted, modified or safe state); reason code (`uint32`, from the integrated rejection and safe-state reasons, or the latch cause); range-clamped (`bool`); slew-limited (`bool`); driver write result and fallback result (`uint32` each: none, ok, unavailable, rejected or unknown outcome) |
| `drive_status` | RP2040 to Edge, periodic | Boot epoch (`uint32`); timestamp in µs on the RP2040 clock (`uint64`); selected duty (`float32`); state (`uint32`: latched, safe or active); latch cause (`uint32`); stop chain closed (`bool`); motor supply present (`bool`); latched driver fault (`bool`); last accepted command sequence (`uint64`); roller counts (`int32`); belt counts (`int32`) |

No field claims physical state. Driver results acknowledge calls only, and an unknown outcome means
the output may have changed. Generation provisioning from each board to Edge, and any stop request,
are not listed. Their interfaces are B04, B05 and B06 work.

The reference recorder is not part of the control graph. Its captures are imported as evidence with
their own identities.

## 10. Ownership and access

| Role | Responsibility | Status |
|---|---|---|
| Product owner | Confirms the M01 decision inputs, including access to the named rig and boards, and approves this specification | To be named |
| Platform lead | With the test/control owner, records what the simulation contract requires: the reference application, named rig and boards, envelope, calibration, repeat counts and thresholds. Also Gate A and B scope, and RFC decisions. | To be named |
| Test/control owner | With the platform lead, the records above. Also the simulation contract, trial thresholds and the maximum report wait. | To be named |
| Rig custodian | Holds the rig, boards and instruments, and controls access | To be named |
| Responsible operator | Runs physical trials under the approved procedure | To be named |
| Safety approver | Approves the guard and access door, the hardware stop chain, motor-supply-loss handling, the local start input and restart prevention, the safe state, its response time, the stopping time, the watchdog and the procedure | To be named |

The rig location, storage, access scheduling and any remote access are unresolved. Remote access to
a powered rig is excluded unless the procedure approves it.

## 11. Unresolved decisions

1. Reference application: this conveyor, the default motor/sensor rig or a small mobile robot.
2. Edge host model, and the reference recorder's model, channel count and sample rate.
3. Motor, driver, supply voltage, maximum duty, gate slew rate, and whether a brake that works
   without firmware is needed to meet the stopping time.
4. Sensor model, response time, any detection-margin output, and the calibration reference.
5. Encoder resolutions, the measuring-wheel design and the belt marks.
6. The electrical interface of every shared signal: level matching for 5 V Uno and 3.3 V RP2040
   inputs, and isolation of motor-side signals to the recorder.
7. Geometry, operating envelope and part set, including the infeed.
8. Safe-state response time, stopping time and distance, which safe-state entries latch, stop
   criteria and the T7 fault limits.
9. Methods for creating a delayed report, belt slip, part slip and late detection.
10. The shared timeline between Edge and each board, and the Edge-to-Uno clock mapping (B03).
11. Whether Edge has a marker line to the recorder, and its characterised output latency.
12. The maximum report wait for the event-time detector, the Edge command period, the gate
    evaluation period, and whether a detector stop is repeated duty-zero commands or a stop request
    turned into a revoke.
13. Calibration methods, repeat counts and numerical thresholds for each trial.
14. The hardware stop chain, motor-supply-loss handling and its detection threshold, the local
    start input and its acceptance conditions, any hardware start circuit, and guard and
    access-door design, with their approval.
15. Uno pin allocation, interrupt types and edge polarity, input-capture use, minimum pulse widths
    and auto-reset handling.
16. The RP2040 power source, the enable polarity and pull, the watchdog timeout, feed point, reset
    scope and debug-pause setting, the timer-rollover test hook, and each board's lease duration
    and renewal period.
17. The sync period and the marker code.
18. The AVR representation of the 128-bit A04 fields and of the LED value, and the Uno generation
    store (B05 or an RFC).
19. The epoch registry and provisioning tool for both board stores.
20. Rig location, custody and access.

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
| ACC-01 | A project with no cloud, AI, ROS or Gazebo dependency |
| ACC-02 | Named Uno and RP2040 boards, identities to record and binary64-free channels in supported contract types. The 128-bit A04 fields still need an AVR representation (decision 18). |
| ACC-05 | Command validity, the safe state and the T7 trials: expired, stale, duplicate, future-skewed, non-finite and invalid-range commands, device reboot and timer rollover. Invalid-range duty is clamped, as the integrated gate does. RP2040 rollover needs an approved test hook. |
| ACC-06 | The physical behaviour the virtual counterpart must model: slip, sensor response, report delay, and coasting or braking |
| ACC-10 | The configuration that Studio and the CLI will later edit and inspect, and the maintenance mode they will use to flash |
| ACC-16 | No claim of support for any board, rig or adapter |
