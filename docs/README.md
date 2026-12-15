# Neuradix documentation

The current direction is a unified robotics development and operations platform from Arduino to enterprise, with conventional control, simulation and optional AI sharing one engineering model.

## Current document set

| Document | Authority and purpose |
|---|---|
| [Functional Specification v0.6](Neuradix_Robotics_Platform_Functional_Specification_v0.6.md) | Current functional/technical planning requirements; retains detailed domain ambitions with separate release scopes |
| [Detailed Implementation Plan v0.4](Neuradix_Implementation_Plan_v0.4.md) | Work packages, dependencies, owner roles, engineer-week ranges, 90-day capacity plan, acceptance catalogue and traceability |
| [Review and Strategy v1.0](Neuradix_Robotics_Platform_Review_and_Strategy_v1.0.md) | Repository-native revised research report with pinned code findings and external citations |
| [Pending Manufacturing integration](integrations/Neuradix-Manufacturing.md) | Incoming product dependency, RI increments and selected-profile qualification; no runtime implementation claim |
| [Capability Status](Neuradix_Capability_Status.md) | Integrated implementation and evidence; partial work packages and open findings |
| [WP-A01 merged-state inventory](implementation/WP-A01-Merged-State-Inventory.md) | Each active claim on `main` `41bc653` mapped to its merge commit, paths, example, cargo test target and evidence class; checked in CI (M02.01) |
| [Delivery Status](implementation/Delivery-Status.md) | Compact progress record for the milestone steps: state, evidence, owner and next step; no capability claims |
| [M01 design-partner brief](product/M01-Design-Partner-Brief.md), [cause-separation notes](product/M01-Cause-Separation-Notes.md), [interview guide](product/M01-Interview-Guide.md) and [baseline sheet](product/M01-Baseline-Measurement-Sheet.md) | Draft first offer (M01.01): fixed-scope late-part evidence review, measurement conditions, blank baseline and hypothetical example; provisional until a customer confirms it |
| [M01 reference system and trial specification](product/M01-Reference-System-Specification.md) | Draft proposal (M01.02): guarded benchtop conveyor with Uno R3, RP2040, Linux Edge and an independent motion reference; five time points, scenario traces and unresolved decisions; nothing approved |
| [M01 decision record and evidence register](product/M01-Decision-Record.md) | Pending M01 decision (M01.03): missing inputs, evidence references, actual capacity and external dependencies, proposed A-package owners and reviewers, next experiment; offer provisional |
| [A02.1 compact channel binding evidence](implementation/WP-A02-Compact-Channel-Binding.md) | Integrated (PR #26): verified channel manifest, collision-checked no_std envelope and table, end-to-end decoder binding. Post-merge P1 correction (digest-verified tables, generated board table) integrated (PR #27). Channel manifest/verify/table CLI integrated (WP-A02.4, PR #33); reference gateway integrated (WP-A02.5, PR #34) |
| [A02.5 reference gateway evidence](implementation/WP-A02-Reference-Gateway.md) | Integrated (PR #34): verified complete compact-channel mapping before traffic, framed bytes to generated decoders and typed handlers, bounded input handling, sourced identity report; telemetry only, host simulation with a simulated producer, sessions in WP-B06 |
| [A02.2 legacy recording migration evidence](implementation/WP-A02-Legacy-Recording-Migration.md) | Integrated (PR #31): c8aa467-produced fixture, pinned legacy decoder, provenance-checked conversion to scalar v2, optional recording wire metadata. Bounded `record migrate` CLI integrated (WP-A02.3, PR #32) |
| [A04.4 generation reservation evidence](implementation/WP-A04.4-Generation-Reservation.md) | Integrated (PR #24): portable durable allocator, strict reserved grants on both actuator boundaries, Linux host store, fault injection; remaining board-store obligation |
| [A08 embedded actuator permission evidence](implementation/WP-A08-Embedded-Actuator-Permission.md) | Integrated (PR #22): allocation-free no_std owned-driver boundary, MCU cross-compilation, remaining A08 and Gate A acceptance |
| [A08 host actuator permission evidence](implementation/WP-A08-Actuator-Permission-Binding.md) | Trusted grants, owned driver dispatch, fixed-mode/time ports and remaining embedded/physical qualification |
| [A08 delayed-feedback evidence](implementation/WP-A08-Delayed-Feedback-Validation.md) | Explicit tick boundaries, offline instantaneous DAG proof, v3 identity migration and remaining runtime obligations |
| [A08 resolved deployment identity evidence](implementation/WP-A08-Resolved-Deployment-Identity.md) | Canonical configuration, resolved schema/layout identity, migration and remaining graph acceptance |
| [A07 program replay runner evidence](implementation/WP-A07-Program-Replay-Runner.md) | Fresh selected processor execution, pinned cases, bounded exact comparison and remaining replay acceptance |
| [A06 bounded MCAP writer evidence](implementation/WP-A06-Bounded-MCAP-Writer.md) | Uncompressed streaming, failure policy, independent export verification and measured memory |
| [A06 bounded MCAP import evidence](implementation/WP-A06-Bounded-MCAP-Import.md) | Maintained parsing, explicit unsupported outcomes, independent fixtures and measured memory |
| [A05 resource-limit evidence](implementation/WP-A05-Worker-Resource-Limits.md) | Linux per-process CPU/AS policy, trusted launcher, migration and remaining acceptance |
| [A05 heartbeat evidence](implementation/WP-A05-Worker-Heartbeat.md) | Responsiveness windows, idle scheduling, bounded recovery, migration and remaining acceptance |
| [A05 bounded worker I/O evidence](implementation/WP-A05-Bounded-Worker-IO.md) | Protocol/storage limits, total deadlines, Linux cleanup, API migration and remaining extension acceptance |
| [A04.3 slew alignment evidence](implementation/WP-A04.3-Slew-Alignment.md) | Shared physical rate semantics, changing-period conformance, migration and remaining acceptance |
| [A04.2 command freshness evidence](implementation/WP-A04.2-Command-Freshness.md) | Bounded freshness, deadlines, generations, sequence, scheduling and API migration |
| [A04.1 trusted evaluation evidence](implementation/WP-A04.1-Trusted-Evaluation.md) | Trusted runtime time, numeric invariants, API migration and remaining A04 scope |
| [Gate A codec evidence](implementation/Gate-A-Embedded-Wire-and-ABI.md) | Integrated wire/ABI changes, exact CI results, migration and remaining acceptance work |
| [Embedded Plan v0.2](Neuradix_Embedded_Profile_Implementation_Plan_v0.2.md) | Actual Uno/MCU milestones, target ABI, tooling and conformance |
| [Studio Plan v0.2](Neuradix_Studio_Implementation_Plan_v0.2.md) | Planned integrated authoring, simulation, deployment and diagnosis; only headless inspection is implemented |
| [CLI Specification v0.2](Neuradix_CLI_Command_Specification_v0.2.md) | Proposed command surface and compatibility; implemented commands remain separately identified |
| [RFC Backlog v0.4](Neuradix_RFC_Backlog_v0.4.md) | Integrated RFC alignment and reserved new decisions |
| [Studio XR Plan v0.2](Neuradix_Studio_XR_Implementation_Plan_v0.2.md) | Supplemental later-profile design; current platform gates override older sequencing |

## Mandatory simulation direction

As of 6 November 2026, Milestone 5 requires Gazebo-independent simulation for the selected reference application, Milestone 6 integrates Studio, and Milestone 7 qualifies simulation/replay/HIL against physical measurements. This replaces the headless-Gazebo-first planning default. Physics-engine reuse is permitted; Gazebo adapters cannot fulfil the requirement. See the [acceptance contract](implementation/Gazebo-Independent-Simulation-Acceptance.md). These deliverables are pending; existing fixture tests do not close Gate C.

## Precedence and maturity

User-approved scope and current project decisions govern the work. Within this current planning document set, v0.6 owns normative behaviour, v0.4 owns sequencing/estimates, and Capability Status owns implementation claims. Specialist plans refine the same work packages; they do not create separate release commitments. The research report supplies rationale, not evidence that recommendations are already implemented. RFCs and ADRs keep their recorded status until explicitly amended.

The first supported release is the named cross-target workflow through Gate E. Enterprise HA, additional boards/protocols, domain packs, optional AI, Swarm, XR and Flight discovery are Gate F extensions with their own evidence. All requirements apply when the corresponding feature/profile is claimed; a future requirement does not make a current feature available.

## Historical versions

Functional Specifications [v0.4](Neuradix_Robotics_Platform_Functional_Specification_v0.4.md), [v0.5](Neuradix_Robotics_Platform_Functional_Specification_v0.5.md) and its [addendum](Neuradix_Robotics_Platform_Functional_Specification_v0.5_Addendum.md); Implementation Plans [v0.1](Neuradix_Implementation_Plan_v0.1.md), [v0.2](Neuradix_Implementation_Plan_v0.2.md), [v0.3](Neuradix_Implementation_Plan_v0.3.md); earlier [Embedded](Neuradix_Embedded_Profile_Implementation_Plan_v0.1.md), [Studio](Neuradix_Studio_Implementation_Plan_v0.1.md), [CLI](Neuradix_CLI_Command_Specification_v0.1.md), and RFC backlogs [v0.2](Neuradix_RFC_Backlog_v0.2.md)/[v0.3](Neuradix_RFC_Backlog_v0.3.md) are retained for history and are superseded for current scope/sequencing.

The v0.5 generator is historical. It must not rewrite the current README or v0.6. Edit v0.6 directly and keep its contents links and requirement traceability consistent with the implementation plan.

