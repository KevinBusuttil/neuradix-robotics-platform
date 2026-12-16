//! Graph-to-authority binding scenarios (WP-A08, M02.06): seven named after the
//! A08 review focus in the M01 decision record, plus a valid instrumented driver
//! and review validation. Each scenario runs in a separate process with a
//! ten-second deadline, like the graph and actuator suites.
//!
//! Every grant carries a reserved generation from the shared in-memory fault
//! store, provisioned at epoch 1, so the first value is `(1 << 64) | 1`.
#[path = "../../command-core/tests/support/fault_store.rs"]
mod support;

use neuradix_actuator_binding::*;
use neuradix_graph::{
    ContractRegistry, GraphReport, from_yaml_str, validate, validate_with_registry,
};
use neuradix_safety::actuator::{
    ActuatorBinding, ActuatorDriver, DispatchReport, DriverError, PermissionError, PermissionStatus,
};
use neuradix_safety::reservation::{
    GenerationReserver, ReceiverId, ReservationKey, ReservedGeneration, ReserverConfig,
    RollbackDefense,
};
use neuradix_safety::{
    AuthorityLease, Capability, CommandMeta, CommandPolicy, CommandRequest, Generation, Identity,
    Outcome, RejectReason, SessionConfig, SessionError, SharedTimeline,
};
use neuradix_time::{ClockDomain, Duration, Timestamp};
use std::{
    cell::RefCell,
    num::NonZeroU32,
    path::Path,
    process::{Command, Stdio},
    rc::Rc,
    time::{Duration as WallDuration, Instant},
};
use support::{FaultStore, provisioned};

const REFERENCE: &str = include_str!("../../../examples/reference-auv/deployment.yaml");
const THRUST: &str = "io.neuradix.actuation/thrust-command@1.0.0";
const CAPABILITY: &str = "io.neuradix.actuation/thrust-command";
const HARDWARE: &str = "board/thruster-0";
const DRIVER: &str = "driver/vertical-thruster";
const SAFE: f64 = 0.0;
const RECEIVER: [u8; 16] = *b"neuradix-host-01";
const OTHER_RECEIVER: [u8; 16] = *b"neuradix-host-02";
const G1: u128 = (1 << 64) | 1;

// ---------------------------------------------------------------- graph side

fn registry() -> ContractRegistry {
    ContractRegistry::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/standard"),
    )
    .unwrap()
}
fn resolve(manifest: &str) -> GraphReport {
    validate_with_registry(
        &from_yaml_str(manifest, Path::new("t")).unwrap(),
        &registry(),
    )
}
/// The reference deployment's resolved identity, as a reviewer pins it.
fn pinned() -> String {
    resolve(REFERENCE).resolved_identity().unwrap().to_owned()
}
/// Replace exactly one occurrence, so a fixture edit cannot silently miss.
fn edit(manifest: &str, from: &str, to: &str) -> String {
    assert_eq!(manifest.matches(from).count(), 1, "{from}");
    manifest.replacen(from, to, 1)
}
fn limits() -> OutputLimits {
    OutputLimits::new(-1.0, 1.0, 100.0, SAFE).unwrap()
}
fn receiver() -> ReceiverId {
    ReceiverId::new(RECEIVER).unwrap()
}
fn permitted(endpoint: &str, hardware: &str) -> PermittedDriver {
    PermittedDriver::new(endpoint, hardware, receiver()).unwrap()
}
/// The reviewed vertical-thruster edge in `mode`.
fn reviewed(mode: ExecutionMode) -> ReviewedActuator {
    ReviewedActuator::new(
        "safety",
        "thruster",
        THRUST,
        mode,
        permitted(DRIVER, HARDWARE),
        limits(),
    )
    .unwrap()
}
/// A copy of the standard contracts, changed by `change`, loaded and removed.
fn scratch_registry(tag: &str, change: impl FnOnce(&Path)) -> ContractRegistry {
    let dir = std::env::temp_dir().join(format!("nrx-binding-{}-{tag}", std::process::id()));
    let standard = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/standard");
    for group in std::fs::read_dir(&standard).unwrap() {
        let group = group.unwrap().path();
        let target = dir.join(group.file_name().unwrap());
        std::fs::create_dir_all(&target).unwrap();
        for file in std::fs::read_dir(&group).unwrap() {
            let file = file.unwrap().path();
            std::fs::copy(&file, target.join(file.file_name().unwrap())).unwrap();
        }
    }
    change(&dir);
    let registry = ContractRegistry::load_dir(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    registry
}
/// Bind the thruster of `manifest` against a review pinned at `identity`.
fn bind(
    manifest: &str,
    identity: &str,
    mode: ExecutionMode,
) -> Result<DeploymentBinding, BindingError> {
    let review = ReviewedDeployment::new(identity, vec![reviewed(mode)])?;
    review.bind(&resolve(manifest))?.take("thruster")
}

// --------------------------------------------------------------- driver side

/// Instrumented driver: records every write.
struct Driver {
    calls: Rc<RefCell<Vec<f64>>>,
    endpoint: String,
    hardware: String,
    mode: ExecutionMode,
}
impl ActuatorDriver for Driver {
    fn endpoint(&self) -> &str {
        &self.endpoint
    }
    fn mode(&self) -> ExecutionMode {
        self.mode
    }
    fn write(&mut self, value: f64) -> Result<(), DriverError> {
        self.calls.borrow_mut().push(value);
        Ok(())
    }
}
impl IdentifiedDriver for Driver {
    fn hardware_identity(&self) -> &str {
        &self.hardware
    }
}
type Calls = Rc<RefCell<Vec<f64>>>;
fn driver(endpoint: &str, hardware: &str, mode: ExecutionMode) -> (Driver, Calls) {
    let calls = Calls::default();
    let driver = Driver {
        calls: calls.clone(),
        endpoint: endpoint.to_owned(),
        hardware: hardware.to_owned(),
        mode,
    };
    (driver, calls)
}
/// A bound thruster on the reference deployment, with its driver's write log.
fn bound(mode: ExecutionMode) -> (BoundActuator<Driver>, Calls) {
    let binding = bind(REFERENCE, &pinned(), mode).unwrap();
    let (driver, calls) = driver(DRIVER, HARDWARE, mode);
    (BoundActuator::new(binding, driver).unwrap(), calls)
}

// ------------------------------------------------------------- A04 grant side

fn t(mode: ExecutionMode, ms: i128) -> Timestamp {
    Timestamp::new(mode.clock_domain(), ms * 1_000_000)
}
fn policy(domain: ClockDomain) -> CommandPolicy {
    CommandPolicy::new(
        SharedTimeline::new(1, domain).unwrap(),
        Duration::from_millis(500),
        Duration::ZERO,
        Duration::from_millis(100),
    )
    .unwrap()
}
/// A lease for `binding`'s holder and capability at generation `g`, on the
/// timeline of `domain`.
fn lease(binding: &ActuatorBinding, g: u128, domain: ClockDomain) -> AuthorityLease {
    let at = |ms: i128| Timestamp::new(domain, ms * 1_000_000);
    AuthorityLease::new(
        binding.holder().clone(),
        binding.capability().clone(),
        SessionConfig::new(Generation::new(g).unwrap(), at(0), at(1000), policy(domain)).unwrap(),
        None,
    )
}
type Reserver = GenerationReserver<FaultStore>;
/// A reserver over a fresh in-memory store provisioned at epoch 1 for `key`.
fn reserver_at(key: ReservationKey) -> Reserver {
    let mut store = FaultStore::erased(0xFF);
    provisioned(&mut store, key, 1);
    let config = ReserverConfig::new(NonZeroU32::new(4).unwrap(), RollbackDefense::Unprotected);
    GenerationReserver::open(store, key, config).unwrap()
}
/// A reserver for `binding` on the reviewed receiver.
fn reserver(binding: &ActuatorBinding) -> Reserver {
    reserver_at(ReservationKey::new(receiver(), binding.reservation_key()))
}
/// The next token `reserver` issues and a lease for `binding` at its
/// generation, on `binding`'s own timeline.
fn issue(
    binding: &ActuatorBinding,
    reserver: &mut Reserver,
) -> (AuthorityLease, ReservedGeneration, u128) {
    let token = reserver.reserve().unwrap();
    let g = token.generation().get();
    (lease(binding, g, binding.mode().clock_domain()), token, g)
}
/// Grant the first reserved generation to `actuator`.
fn grant(actuator: &mut BoundActuator<Driver>, mode: ExecutionMode) -> (Reserver, u128) {
    let mut reserver = reserver_at(actuator.binding().reservation_key());
    let (lease, token, g) = issue(actuator.binding().actuator_binding(), &mut reserver);
    let report = actuator.grant(lease, token, t(mode, 0)).unwrap();
    assert_eq!(report.permission, PermissionStatus::Initialized);
    (reserver, g)
}
fn refused(error: PermissionError) -> BindingError {
    BindingError::Permission(error)
}
/// A command from `holder` on the thrust capability, in `mode`'s clock domain.
fn command(
    holder: &str,
    g: u128,
    seq: u64,
    mode: ExecutionMode,
    ms: i128,
    v: f64,
) -> CommandRequest {
    CommandRequest::new(
        Identity::new(holder),
        Capability::new(CAPABILITY),
        v,
        CommandMeta {
            generation: Generation::new(g).unwrap(),
            sequence: seq,
            source_at: t(mode, ms),
            deadline: t(mode, ms + 500),
            timeline: 1,
        },
    )
}
fn tick(
    actuator: &mut BoundActuator<Driver>,
    port: ExecutionMode,
    ms: i128,
    input: Option<CommandRequest>,
) -> DispatchReport {
    actuator.port(port, t(port, ms)).tick(input)
}
fn outcome(report: &DispatchReport) -> Outcome {
    report.decision.as_ref().unwrap().outcome.clone()
}

// ----------------------------------------------------------------- harness

fn run(name: &str) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "binding_child", "--nocapture"])
        .env("NEURADIX_BINDING_CASE", name)
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + WallDuration::from_secs(10);
    loop {
        if let Some(s) = child.try_wait().unwrap() {
            assert!(s.success(), "{name}");
            break;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("deadline: {name}");
        }
        std::thread::sleep(WallDuration::from_millis(5));
    }
}
macro_rules! scenario {
    ($name:ident) => {
        #[test]
        fn $name() {
            run(stringify!($name));
        }
    };
}
scenario!(valid_instrumented_driver);
scenario!(changed_configuration_is_refused);
scenario!(substituted_destination_is_refused);
scenario!(wrong_mode_is_refused);
scenario!(simulated_and_replayed_inputs_never_dispatch);
scenario!(revoked_grant_is_refused);
scenario!(label_only_claim_confers_nothing);
scenario!(delayed_edges_bind_and_instantaneous_cycles_do_not);
scenario!(review_is_validated_and_bindings_are_taken_once);

#[test]
fn binding_child() {
    let Ok(name) = std::env::var("NEURADIX_BINDING_CASE") else {
        return;
    };
    let live = ExecutionMode::Live;
    match name.as_str() {
        "valid_instrumented_driver" => {
            let identity = pinned();
            let review = ReviewedDeployment::new(&identity, vec![reviewed(live)]).unwrap();
            let mut deployment = review.bind(&resolve(REFERENCE)).unwrap();
            assert_eq!(deployment.identity(), identity);
            assert!(deployment.unreviewed_paths().is_empty());
            let binding = deployment.take("thruster").unwrap();
            // Target, port, direction, node and identity come from the graph;
            // mode, hardware, driver and limits from the review.
            let path = binding.path();
            assert_eq!((path.source(), path.target()), ("safety", "thruster"));
            assert_eq!((path.node(), path.node_target()), ("main", "linux-aarch64"));
            assert_eq!(path.port().reference, THRUST);
            assert!(path.port().schema_id.starts_with("sha256:"));
            assert_eq!(path.resolved_identity(), identity);
            assert_eq!(
                *binding.actuator_binding(),
                ActuatorBinding::new("safety", CAPABILITY, DRIVER, live).unwrap()
            );
            assert_eq!(*binding.driver(), permitted(DRIVER, HARDWARE));
            assert_eq!(
                binding.reservation_key(),
                ReservationKey::new(receiver(), binding.actuator_binding().reservation_key())
            );
            assert_eq!(binding.limits(), limits());
            let (driver, calls) = driver(DRIVER, HARDWARE, live);
            let mut actuator = BoundActuator::new(binding, driver).unwrap();
            assert!(calls.borrow().is_empty(), "construction performs no I/O");
            let (_reserver, g) = grant(&mut actuator, live);
            assert_eq!(*calls.borrow(), [SAFE]);
            let report = tick(
                &mut actuator,
                live,
                100,
                Some(command("safety", g, 0, live, 100, 0.5)),
            );
            assert_eq!(outcome(&report), Outcome::Accepted);
            assert_eq!(report.permission, PermissionStatus::Granted);
            assert_eq!(report.write_result, Some(Ok(())));
            assert_eq!(report.generation, Generation::new(g));
            assert_eq!(*calls.borrow(), [SAFE, 0.5]);
            assert_eq!(actuator.last_accepted_at(), Some(t(live, 100)));
            // Range limits from the review apply: 3.0 is clamped to 1.0.
            let report = tick(
                &mut actuator,
                live,
                200,
                Some(command("safety", g, 1, live, 200, 3.0)),
            );
            assert_eq!(outcome(&report), Outcome::Modified);
            assert_eq!(calls.borrow().last(), Some(&1.0));
            // And the lower one: -3.0 is clamped to -1.0.
            let report = tick(
                &mut actuator,
                live,
                300,
                Some(command("safety", g, 2, live, 300, -3.0)),
            );
            assert_eq!(outcome(&report), Outcome::Modified);
            assert_eq!(calls.borrow().last(), Some(&-1.0));
            // Renewal keeps the session; shutdown safes and ends all I/O.
            actuator.renew(t(live, 2000), t(live, 310)).unwrap();
            assert_eq!(
                actuator.shutdown(t(live, 320)).permission,
                PermissionStatus::Shutdown
            );
            assert_eq!(calls.borrow().last(), Some(&SAFE));
            let before = calls.borrow().len();
            tick(
                &mut actuator,
                live,
                330,
                Some(command("safety", g, 3, live, 330, 0.5)),
            );
            assert_eq!(calls.borrow().len(), before);
            assert!(actuator.driver_fault().is_none());
            // The reviewed slew rate applies: 1 unit/s allows 0.1 in 100 ms.
            let slow = ReviewedActuator::new(
                "safety",
                "thruster",
                THRUST,
                live,
                permitted(DRIVER, HARDWARE),
                OutputLimits::new(-1.0, 1.0, 1.0, SAFE).unwrap(),
            )
            .unwrap();
            let mut deployment = ReviewedDeployment::new(&identity, vec![slow])
                .unwrap()
                .bind(&resolve(REFERENCE))
                .unwrap();
            let (slow_driver, slow_calls) = self::driver(DRIVER, HARDWARE, live);
            let mut slowed =
                BoundActuator::new(deployment.take("thruster").unwrap(), slow_driver).unwrap();
            let (_slow_reserver, g) = grant(&mut slowed, live);
            let report = tick(
                &mut slowed,
                live,
                100,
                Some(command("safety", g, 0, live, 100, 1.0)),
            );
            assert_eq!(outcome(&report), Outcome::Modified);
            assert_eq!(*slow_calls.borrow(), [SAFE, 0.1]);
        }
        "changed_configuration_is_refused" => {
            let identity = pinned();
            // A changed component configuration, a changed node target, an added
            // delay, a component moved to another node and a changed component
            // role each change the resolved identity.
            let changes = [
                edit(
                    REFERENCE,
                    "      role: actuator\n",
                    "      role: actuator\n      configuration: {maxThrust: 40}\n",
                ),
                edit(
                    REFERENCE,
                    "      role: safety\n",
                    "      role: safety\n      configuration: {mode: permissive}\n",
                ),
                edit(
                    REFERENCE,
                    "    - name: main\n      target: linux-aarch64",
                    "    - name: main\n      target: linux-x86_64",
                ),
                edit(
                    REFERENCE,
                    "      to: planner\n      contract: io.neuradix.perception/obstacle-map@1.0.0",
                    "      to: planner\n      contract: io.neuradix.perception/obstacle-map@1.0.0\n      delay: {ticks: 1, unit: evaluation-ticks, initialization: require-seed}",
                ),
                edit(
                    REFERENCE,
                    "    - name: perception\n      node: gpu",
                    "    - name: perception\n      node: main",
                ),
                edit(
                    REFERENCE,
                    "    - name: sonar\n      node: main\n",
                    "    - name: sonar\n      node: main\n      role: safety\n",
                ),
            ];
            for changed in &changes {
                assert_eq!(
                    bind(changed, &identity, live).unwrap_err(),
                    BindingError::DeploymentChanged,
                    "{changed}"
                );
                // Re-reviewing the changed deployment is what binds it again.
                let repinned = resolve(changed).resolved_identity().unwrap().to_owned();
                assert!(bind(changed, &repinned, live).is_ok());
            }
            // A changed resolved schema under the same reference and version.
            let other = scratch_registry("schema", |dir| {
                let thrust = dir.join("actuation/thrust-command.yaml");
                let text = std::fs::read_to_string(&thrust).unwrap();
                assert_eq!(
                    text.matches("type: float64").count(),
                    1,
                    "fixture assumption"
                );
                std::fs::write(&thrust, text.replacen("type: float64", "type: float32", 1))
                    .unwrap();
            });
            let changed =
                validate_with_registry(&from_yaml_str(REFERENCE, Path::new("t")).unwrap(), &other);
            assert!(changed.is_valid());
            let review = ReviewedDeployment::new(&identity, vec![reviewed(live)]).unwrap();
            assert_eq!(
                review.bind(&changed).unwrap_err(),
                BindingError::DeploymentChanged
            );
            // A graph checked without a registry, or an invalid graph, is not resolved.
            let review = ReviewedDeployment::new(&identity, vec![reviewed(live)]).unwrap();
            let offline = validate(&from_yaml_str(REFERENCE, Path::new("t")).unwrap());
            assert_eq!(
                review.bind(&offline).unwrap_err(),
                BindingError::NotResolved
            );
        }
        "substituted_destination_is_refused" => {
            let identity = pinned();
            // A driver for another endpoint or another device: refused before any I/O.
            for (endpoint, hardware, error) in [
                (
                    "driver/lateral-thruster",
                    HARDWARE,
                    BindingError::Permission(PermissionError::BindingMismatch),
                ),
                (DRIVER, "board/thruster-1", BindingError::HardwareMismatch),
                (
                    "driver/lateral-thruster",
                    "board/thruster-1",
                    BindingError::HardwareMismatch,
                ),
            ] {
                let binding = bind(REFERENCE, &identity, live).unwrap();
                let (driver, calls) = driver(endpoint, hardware, live);
                assert_eq!(BoundActuator::new(binding, driver).err(), Some(error));
                assert!(calls.borrow().is_empty());
            }
            // A review naming an edge the graph does not declare: another target,
            // the reversed direction, another source (a component without the
            // safety role, or `Safety`, which names no component), another port
            // version, or a target that is not an actuator. The whole review is
            // refused.
            for (source, target, port) in [
                ("safety", "lateral", THRUST),
                ("thruster", "safety", THRUST),
                ("planner", "thruster", THRUST),
                ("Safety", "thruster", THRUST),
                (
                    "safety",
                    "thruster",
                    "io.neuradix.actuation/thrust-command@1.0",
                ),
                ("safety", "thruster", "io.neuradix.actuation/thrust-command"),
                (
                    "planner",
                    "safety",
                    "io.neuradix.control/depth-setpoint@1.0.0",
                ),
            ] {
                let entry = ReviewedActuator::new(
                    source,
                    target,
                    port,
                    live,
                    permitted(DRIVER, HARDWARE),
                    limits(),
                )
                .unwrap();
                let review = ReviewedDeployment::new(&identity, vec![entry]).unwrap();
                assert_eq!(
                    review.bind(&resolve(REFERENCE)).unwrap_err(),
                    BindingError::PathNotDeclared(target.to_owned())
                );
            }
            // A second component with the role `safety` and no edge into the
            // thruster: its role does not make a review naming it as the source
            // match a declared path.
            let labelled = format!(
                "{}    - from: planner\n      to: Safety\n      contract: io.neuradix.control/depth-setpoint@1.0.0\n",
                edit(
                    REFERENCE,
                    "    # Vertical thruster actuator (hard-real-time).",
                    "    - name: Safety\n      node: main\n      executionClass: deterministic\n      role: safety\n      requires: [io.neuradix.control/depth-setpoint@1.0.0]\n    # Vertical thruster actuator (hard-real-time).",
                )
            );
            let graph = resolve(&labelled);
            assert!(graph.is_valid(), "{:?}", graph.issues());
            let entry = ReviewedActuator::new(
                "Safety",
                "thruster",
                THRUST,
                live,
                permitted(DRIVER, HARDWARE),
                limits(),
            )
            .unwrap();
            let review =
                ReviewedDeployment::new(graph.resolved_identity().unwrap(), vec![entry]).unwrap();
            assert_eq!(
                review.bind(&graph).unwrap_err(),
                BindingError::PathNotDeclared("thruster".to_owned())
            );
            // Two reviewed actuators: swapping their drivers is refused for both.
            let two = format!(
                "{}    - from: safety\n      to: lateral\n      contract: {THRUST}\n",
                edit(
                    REFERENCE,
                    "    # Vertical thruster actuator (hard-real-time).",
                    "    - name: lateral\n      node: main\n      executionClass: hard-real-time\n      role: actuator\n      requires: [io.neuradix.actuation/thrust-command@1.0.0]\n    # Vertical thruster actuator (hard-real-time).",
                )
            );
            let two_identity = resolve(&two).resolved_identity().unwrap().to_owned();
            let lateral = ReviewedActuator::new(
                "safety",
                "lateral",
                THRUST,
                live,
                permitted("driver/lateral-thruster", "board/thruster-1"),
                limits(),
            )
            .unwrap();
            let review =
                ReviewedDeployment::new(&two_identity, vec![reviewed(live), lateral]).unwrap();
            let mut deployment = review.bind(&resolve(&two)).unwrap();
            let vertical = deployment.take("thruster").unwrap();
            let lateral = deployment.take("lateral").unwrap();
            let (to_vertical, calls_v) =
                driver("driver/lateral-thruster", "board/thruster-1", live);
            let (to_lateral, calls_l) = driver(DRIVER, HARDWARE, live);
            assert_eq!(
                BoundActuator::new(vertical, to_vertical).err(),
                Some(BindingError::HardwareMismatch)
            );
            assert_eq!(
                BoundActuator::new(lateral, to_lateral).err(),
                Some(BindingError::HardwareMismatch)
            );
            assert!(calls_v.borrow().is_empty() && calls_l.borrow().is_empty());
            // A token reserved for the other actuator's binding is refused by the
            // A04 check, although holder, capability and receiver are the same.
            let mut deployment = ReviewedDeployment::new(&two_identity, vec![reviewed(live)])
                .unwrap()
                .bind(&resolve(&two))
                .unwrap();
            assert_eq!(deployment.unreviewed_paths().len(), 1);
            assert_eq!(deployment.unreviewed_paths()[0].target(), "lateral");
            let (driver_v, calls) = driver(DRIVER, HARDWARE, live);
            let mut actuator =
                BoundActuator::new(deployment.take("thruster").unwrap(), driver_v).unwrap();
            let other = ActuatorBinding::new("safety", CAPABILITY, "driver/lateral-thruster", live)
                .unwrap();
            let (lease_, token, _) = issue(&other, &mut reserver(&other));
            assert_eq!(
                actuator.grant(lease_, token, t(live, 0)).unwrap_err(),
                refused(PermissionError::ReservationMismatch)
            );
            // A token for this very binding from another receiver's store (another
            // board, or a store opened under the wrong identity) is refused before
            // the permission is formed.
            let bound = actuator.binding().actuator_binding().clone();
            let elsewhere = ReservationKey::new(
                ReceiverId::new(OTHER_RECEIVER).unwrap(),
                bound.reservation_key(),
            );
            let (lease_, token, _) = issue(&bound, &mut reserver_at(elsewhere));
            assert_eq!(
                actuator.grant(lease_, token, t(live, 0)).unwrap_err(),
                BindingError::ReceiverMismatch
            );
            assert!(calls.borrow().is_empty());
            let report = tick(
                &mut actuator,
                live,
                0,
                Some(command("safety", G1, 0, live, 0, 0.5)),
            );
            assert_eq!(report.permission, PermissionStatus::Missing);
            assert_eq!(*calls.borrow(), [SAFE]);
            // The reviewed receiver's store still grants the same generation.
            let (_reserver, g) = grant(&mut actuator, live);
            assert_eq!(g, G1);
            // A second edge from the reviewed source into the reviewed target that
            // resolves to the same contract identifier (unversioned, spelled with
            // a space, or another version) would carry the bound holder and
            // capability: the whole review is refused.
            let aliased = |other: &str| {
                let m = edit(
                    REFERENCE,
                    &format!(
                        "      role: safety\n      requires: [io.neuradix.control/depth-setpoint@1.0.0]\n      provides: [{THRUST}]"
                    ),
                    &format!(
                        "      role: safety\n      requires: [io.neuradix.control/depth-setpoint@1.0.0]\n      provides: [{THRUST}, \"{other}\"]"
                    ),
                );
                let m = edit(
                    &m,
                    &format!("      role: actuator\n      requires: [{THRUST}]"),
                    &format!("      role: actuator\n      requires: [{THRUST}, \"{other}\"]"),
                );
                format!("{m}    - from: safety\n      to: thruster\n      contract: \"{other}\"\n")
            };
            let two_versions = scratch_registry("versions", |dir| {
                let text =
                    std::fs::read_to_string(dir.join("actuation/thrust-command.yaml")).unwrap();
                let next = edit(
                    &edit(&text, "version: 1.0.0", "version: 2.0.0"),
                    "thrust:",
                    "thrustPercent:",
                );
                std::fs::write(dir.join("actuation/thrust-command-2.yaml"), next).unwrap();
            });
            for (other, contracts) in [
                ("io.neuradix.actuation/thrust-command", registry()),
                (" io.neuradix.actuation/thrust-command@1.0.0", registry()),
                ("io.neuradix.actuation/thrust-command@2.0.0", two_versions),
            ] {
                let graph = validate_with_registry(
                    &from_yaml_str(&aliased(other), Path::new("t")).unwrap(),
                    &contracts,
                );
                assert!(graph.is_valid(), "{other:?}: {:?}", graph.issues());
                let paths = graph.actuator_paths();
                assert_eq!(paths.len(), 2, "{other:?}");
                assert_eq!(paths[0].port().identifier, paths[1].port().identifier);
                let review = ReviewedDeployment::new(
                    graph.resolved_identity().unwrap(),
                    vec![reviewed(live)],
                )
                .unwrap();
                assert_eq!(
                    review.bind(&graph).unwrap_err(),
                    BindingError::AmbiguousPath("thruster".to_owned()),
                    "{other:?}"
                );
            }
            // An edge on another contract identifier is not an alias: it stays
            // unreviewed and the reviewed edge binds.
            let setpoint = "io.neuradix.control/depth-setpoint@1.0.0";
            let graph = resolve(&aliased(setpoint));
            assert!(graph.is_valid(), "{:?}", graph.issues());
            let mut deployment =
                ReviewedDeployment::new(graph.resolved_identity().unwrap(), vec![reviewed(live)])
                    .unwrap()
                    .bind(&graph)
                    .unwrap();
            assert_eq!(deployment.unreviewed_paths().len(), 1);
            assert_eq!(deployment.unreviewed_paths()[0].port().reference, setpoint);
            assert!(deployment.take("thruster").is_ok());
        }
        "wrong_mode_is_refused" => {
            let identity = pinned();
            // A live review cannot take a simulation or replay driver, and a
            // simulation or replay review cannot take a live driver.
            for (review_mode, driver_mode) in [
                (live, ExecutionMode::Simulation),
                (live, ExecutionMode::Replay),
                (ExecutionMode::Simulation, live),
                (ExecutionMode::Replay, live),
            ] {
                let binding = bind(REFERENCE, &identity, review_mode).unwrap();
                let (driver, calls) = driver(DRIVER, HARDWARE, driver_mode);
                assert_eq!(
                    BoundActuator::new(binding, driver).err(),
                    Some(BindingError::Permission(PermissionError::ModeMismatch))
                );
                assert!(calls.borrow().is_empty());
            }
            let (mut actuator, calls) = bound(live);
            let binding = actuator.binding().actuator_binding().clone();
            // A lease on a simulation or replay timeline is refused at grant.
            for domain in [ClockDomain::Simulation, ClockDomain::Replay] {
                let token = reserver(&binding).reserve().unwrap();
                let g = token.generation().get();
                assert_eq!(
                    actuator
                        .grant(lease(&binding, g, domain), token, t(live, 0))
                        .unwrap_err(),
                    refused(PermissionError::ModeMismatch)
                );
            }
            // A token reserved for the simulation binding of the same edge does not fit.
            let simulated =
                ActuatorBinding::new("safety", CAPABILITY, DRIVER, ExecutionMode::Simulation)
                    .unwrap();
            let token = reserver(&simulated).reserve().unwrap();
            let g = token.generation().get();
            assert_eq!(
                actuator
                    .grant(
                        lease(&binding, g, ClockDomain::Monotonic),
                        token,
                        t(live, 0)
                    )
                    .unwrap_err(),
                refused(PermissionError::ReservationMismatch)
            );
            // A grant at a time on another clock is refused; none of these writes.
            // (An unreserved permission cannot be passed at all: see the
            // `BoundActuator` compile-fail example.)
            for at in [t(ExecutionMode::Replay, 0), t(ExecutionMode::Simulation, 0)] {
                let (lease_, token, _) = issue(&binding, &mut reserver(&binding));
                assert_eq!(
                    actuator.grant(lease_, token, at).unwrap_err(),
                    refused(PermissionError::ModeMismatch)
                );
            }
            assert!(calls.borrow().is_empty());
            // A simulation-bound actuator takes a simulation lease and token only.
            let (mut simulated, sim_calls) = bound(ExecutionMode::Simulation);
            let (lease_, token, _) = issue(&binding, &mut reserver(&binding));
            assert_eq!(
                simulated
                    .grant(lease_, token, t(ExecutionMode::Simulation, 0))
                    .unwrap_err(),
                refused(PermissionError::ModeMismatch)
            );
            assert!(sim_calls.borrow().is_empty());
        }
        "simulated_and_replayed_inputs_never_dispatch" => {
            let (mut actuator, calls) = bound(live);
            let (_reserver, g) = grant(&mut actuator, live);
            // Simulation and replay ports on a live binding: refused before the
            // gate, the safe output is written, the requested value never is.
            for (i, port) in [ExecutionMode::Simulation, ExecutionMode::Replay]
                .into_iter()
                .enumerate()
            {
                let ms = 10 + i as i128;
                let report = actuator
                    .port(port, t(live, ms))
                    .tick(Some(command("safety", g, 0, live, ms, 0.9)));
                assert_eq!(report.permission, PermissionStatus::ModeMismatch);
                assert!(report.decision.is_none());
                assert_eq!(report.output, SAFE);
            }
            // A live port carrying a command timestamped on a replay or simulation
            // clock: the gate rejects it.
            for (seq_ms, source) in [(20, ExecutionMode::Replay), (30, ExecutionMode::Simulation)] {
                let mut request = command("safety", g, 0, live, seq_ms, 0.9);
                request.meta.source_at = t(source, seq_ms);
                let report = tick(&mut actuator, live, seq_ms, Some(request));
                assert_eq!(
                    outcome(&report),
                    Outcome::Rejected(RejectReason::UnsupportedClockRelationship)
                );
                assert_eq!(report.output, SAFE);
            }
            assert!(
                calls.borrow().iter().all(|v| *v == SAFE),
                "{:?}",
                calls.borrow()
            );
            assert!(actuator.last_accepted_at().is_none());
            // The same live sequence is still usable afterwards.
            let report = tick(
                &mut actuator,
                live,
                40,
                Some(command("safety", g, 0, live, 40, 0.9)),
            );
            assert_eq!(outcome(&report), Outcome::Accepted);
            assert_eq!(calls.borrow().last(), Some(&0.9));
            // A simulation-bound actuator dispatches simulation commands to its
            // simulation driver only; its live port is refused.
            let sim = ExecutionMode::Simulation;
            let (mut simulated, sim_calls) = bound(sim);
            let (_r, g) = grant(&mut simulated, sim);
            let report = tick(
                &mut simulated,
                sim,
                10,
                Some(command("safety", g, 0, sim, 10, 0.4)),
            );
            assert_eq!(outcome(&report), Outcome::Accepted);
            let report = simulated
                .port(live, t(sim, 20))
                .tick(Some(command("safety", g, 1, sim, 20, 0.6)));
            assert_eq!(report.permission, PermissionStatus::ModeMismatch);
            assert_eq!(*sim_calls.borrow(), [SAFE, 0.4, SAFE]);
        }
        "revoked_grant_is_refused" => {
            let (mut actuator, calls) = bound(live);
            let (mut reserver, g) = grant(&mut actuator, live);
            let report = tick(
                &mut actuator,
                live,
                100,
                Some(command("safety", g, 0, live, 100, 0.5)),
            );
            assert_eq!(outcome(&report), Outcome::Accepted);
            let report = actuator.revoke(t(live, 110));
            assert_eq!(report.permission, PermissionStatus::Revoked);
            assert_eq!(report.output, SAFE);
            assert_eq!(report.generation, Generation::new(g));
            // Commands under the revoked grant select the safe output.
            for (seq, ms) in [(1, 120), (2, 130)] {
                let report = tick(
                    &mut actuator,
                    live,
                    ms,
                    Some(command("safety", g, seq, live, ms, 0.7)),
                );
                assert_eq!(report.permission, PermissionStatus::Revoked);
                assert!(report.decision.is_none());
                assert_eq!(report.output, SAFE);
            }
            assert_eq!(
                actuator.renew(t(live, 2000), t(live, 140)).unwrap_err(),
                PermissionError::NotGranted
            );
            // The revoked generation cannot be installed again, even from another
            // store that issues the same value (an old store image, contract C8).
            let binding = actuator.binding().actuator_binding().clone();
            let (lease_, token, same) = issue(&binding, &mut self::reserver(&binding));
            assert_eq!(same, g);
            assert_eq!(
                actuator.grant(lease_, token, t(live, 150)).unwrap_err(),
                refused(PermissionError::Session(SessionError::ReusedGeneration))
            );
            assert_eq!(*calls.borrow(), [SAFE, 0.5, SAFE, SAFE, SAFE]);
            // Only a newer reserved generation restores command dispatch.
            let (lease_, token, g2) = issue(&binding, &mut reserver);
            assert!(g2 > g);
            assert_eq!(
                actuator
                    .grant(lease_, token, t(live, 160))
                    .unwrap()
                    .permission,
                PermissionStatus::Initialized
            );
            let report = tick(
                &mut actuator,
                live,
                170,
                Some(command("safety", g2, 0, live, 170, 0.3)),
            );
            assert_eq!(outcome(&report), Outcome::Accepted);
            assert_eq!(calls.borrow().last(), Some(&0.3));
        }
        "label_only_claim_confers_nothing" => {
            // A second component labelled `role: safety` and called `Safety`
            // commands the same thruster. The graph is valid and the reviewer
            // pinned it, but approved only `safety -> thruster`.
            let labelled = format!(
                "{}    - from: planner\n      to: Safety\n      contract: io.neuradix.control/depth-setpoint@1.0.0\n    - from: Safety\n      to: thruster\n      contract: {THRUST}\n",
                edit(
                    REFERENCE,
                    "    # Vertical thruster actuator (hard-real-time).",
                    "    - name: Safety\n      node: main\n      executionClass: deterministic\n      role: safety\n      requires: [io.neuradix.control/depth-setpoint@1.0.0]\n      provides: [io.neuradix.actuation/thrust-command@1.0.0]\n    # Vertical thruster actuator (hard-real-time).",
                )
            );
            let graph = resolve(&labelled);
            assert!(graph.is_valid(), "{:?}", graph.issues());
            let identity = graph.resolved_identity().unwrap().to_owned();
            let review = ReviewedDeployment::new(&identity, vec![reviewed(live)]).unwrap();
            let mut deployment = review.bind(&graph).unwrap();
            // The labelled edge stays unbound, and no component name or role
            // yields a binding.
            assert_eq!(deployment.unreviewed_paths().len(), 1);
            assert_eq!(deployment.unreviewed_paths()[0].source(), "Safety");
            for name in ["Safety", "safety", "planner"] {
                assert_eq!(
                    deployment.take(name).unwrap_err(),
                    BindingError::NotReviewed
                );
            }
            let binding = deployment.take("thruster").unwrap();
            assert_eq!(binding.actuator_binding().holder().as_str(), "safety");
            assert_eq!(binding.path().source(), "safety");
            let (driver, calls) = driver(DRIVER, HARDWARE, live);
            let mut actuator = BoundActuator::new(binding, driver).unwrap();
            // Before any grant, even the reviewed holder gets the safe output.
            let report = tick(
                &mut actuator,
                live,
                0,
                Some(command("safety", G1, 0, live, 0, 0.8)),
            );
            assert_eq!(report.permission, PermissionStatus::Missing);
            // A lease naming the labelled component is refused at grant, with a
            // token for its own binding or for the bound one.
            let bound = actuator.binding().actuator_binding().clone();
            let claimed = ActuatorBinding::new("Safety", CAPABILITY, DRIVER, live).unwrap();
            for mut tokens in [reserver(&claimed), reserver(&bound)] {
                let token = tokens.reserve().unwrap();
                let g = token.generation().get();
                assert_eq!(
                    actuator
                        .grant(
                            lease(&claimed, g, ClockDomain::Monotonic),
                            token,
                            t(live, 5)
                        )
                        .unwrap_err(),
                    refused(PermissionError::BindingMismatch)
                );
            }
            // After the reviewed grant, commands from the labelled component are
            // rejected as an unknown binding and select the safe output.
            let (_reserver, g) = grant(&mut actuator, live);
            let report = tick(
                &mut actuator,
                live,
                100,
                Some(command("Safety", g, 0, live, 100, 0.8)),
            );
            assert_eq!(
                outcome(&report),
                Outcome::Rejected(RejectReason::UnknownBinding)
            );
            assert_eq!(report.output, SAFE);
            assert!(
                calls.borrow().iter().all(|v| *v == SAFE),
                "{:?}",
                calls.borrow()
            );
            // A component called `Safety` without the role fails validation, so
            // nothing binds.
            let unlabelled = edit(
                &labelled,
                "    - name: Safety\n      node: main\n      executionClass: deterministic\n      role: safety\n",
                "    - name: Safety\n      node: main\n      executionClass: deterministic\n",
            );
            let graph = resolve(&unlabelled);
            assert!(
                graph
                    .issues()
                    .iter()
                    .any(|i| i.code == "actuator-authority-bypass")
            );
            let review = ReviewedDeployment::new(&identity, vec![reviewed(live)]).unwrap();
            assert_eq!(review.bind(&graph).unwrap_err(), BindingError::NotResolved);
            // A review that approves no actuator binds nothing, whatever the roles.
            let mut empty = ReviewedDeployment::new(&pinned(), Vec::new())
                .unwrap()
                .bind(&resolve(REFERENCE))
                .unwrap();
            assert_eq!(
                empty.take("thruster").unwrap_err(),
                BindingError::NotReviewed
            );
            assert_eq!(empty.unreviewed_paths().len(), 1);
        }
        "delayed_edges_bind_and_instantaneous_cycles_do_not" => {
            // A legal delayed loop planner -> safety -> planner (the return edge
            // delayed one tick) validates with a v3 identity and binds.
            let looped = edit(
                REFERENCE,
                "      requires: [io.neuradix.perception/obstacle-map@1.0.0]\n      provides: [io.neuradix.control/depth-setpoint@1.0.0]",
                &format!(
                    "      requires: [io.neuradix.perception/obstacle-map@1.0.0, {THRUST}]\n      provides: [io.neuradix.control/depth-setpoint@1.0.0]"
                ),
            );
            let instantaneous = format!(
                "{looped}    - from: safety\n      to: planner\n      contract: {THRUST}\n"
            );
            let delayed = format!(
                "{instantaneous}      delay: {{ticks: 1, unit: evaluation-ticks, initialization: require-seed}}\n"
            );
            let graph = resolve(&delayed);
            assert!(graph.is_valid(), "{:?}", graph.issues());
            let identity = graph.resolved_identity().unwrap().to_owned();
            assert!(identity.starts_with("neuradix.deployment.resolved.v3:sha256:"));
            let binding = bind(&delayed, &identity, live).unwrap();
            assert!(binding.path().delay().is_instantaneous());
            let (driver, _calls) = driver(DRIVER, HARDWARE, live);
            assert!(BoundActuator::new(binding, driver).is_ok());
            // The same loop without the delay is an instantaneous cycle: invalid,
            // unresolved, and refused whatever identity was reviewed.
            let graph = resolve(&instantaneous);
            assert!(graph.issues().iter().any(|i| i.code == "prohibited-cycle"));
            assert!(graph.resolved_identity().is_none());
            for pin in [identity.as_str(), &pinned()] {
                assert_eq!(
                    bind(&instantaneous, pin, live).unwrap_err(),
                    BindingError::NotResolved
                );
            }
            // A delayed command edge into the actuator binds and records its delay.
            let slow = edit(
                REFERENCE,
                &format!("      to: thruster\n      contract: {THRUST}"),
                &format!(
                    "      to: thruster\n      contract: {THRUST}\n      delay: {{ticks: 3, unit: evaluation-ticks, initialization: require-seed}}"
                ),
            );
            let slow_identity = resolve(&slow).resolved_identity().unwrap().to_owned();
            assert_eq!(
                bind(&slow, &slow_identity, live)
                    .unwrap()
                    .path()
                    .delay()
                    .ticks(),
                3
            );
        }
        "review_is_validated_and_bindings_are_taken_once" => {
            let identity = pinned();
            let declared = validate(&from_yaml_str(REFERENCE, Path::new("t")).unwrap())
                .identity()
                .unwrap()
                .to_owned();
            let (prefix, digest) = identity.split_at(identity.len() - 64);
            for bad in [
                declared.as_str(),
                "",
                prefix,
                &format!("{prefix}{}", &digest[1..]),
                &format!("{prefix}{}0", digest),
                &format!("{prefix}{}", digest.to_uppercase()),
                &format!("{}{digest}", prefix.replace("v2", "v4")),
                &format!(" {identity}"),
            ] {
                assert_eq!(
                    ReviewedDeployment::new(bad, vec![reviewed(live)]).unwrap_err(),
                    BindingError::InvalidIdentity,
                    "{bad:?}"
                );
            }
            // Names follow the ActuatorBinding grammar, untrimmed; ports are bounded.
            for name in [
                "",
                " safety",
                "Safety\u{0}",
                "sa fety",
                "a@b",
                &"x".repeat(MAX_BINDING_NAME_BYTES + 1),
            ] {
                for (source, target) in [(name, "thruster"), ("safety", name)] {
                    assert_eq!(
                        ReviewedActuator::new(
                            source,
                            target,
                            THRUST,
                            live,
                            permitted(DRIVER, HARDWARE),
                            limits()
                        )
                        .unwrap_err(),
                        BindingError::InvalidName
                    );
                }
                for (endpoint, hardware) in [(name, HARDWARE), (DRIVER, name)] {
                    assert_eq!(
                        PermittedDriver::new(endpoint, hardware, receiver()).unwrap_err(),
                        BindingError::InvalidName
                    );
                }
            }
            let long = "x".repeat(MAX_BINDING_NAME_BYTES);
            assert!(
                ReviewedActuator::new(
                    &long,
                    &long,
                    THRUST,
                    live,
                    permitted(&long, &long),
                    limits()
                )
                .is_ok()
            );
            for port in ["", "a\nb", &"p".repeat(MAX_PORT_BYTES + 1)] {
                assert_eq!(
                    ReviewedActuator::new(
                        "safety",
                        "thruster",
                        port,
                        live,
                        permitted(DRIVER, HARDWARE),
                        limits()
                    )
                    .unwrap_err(),
                    BindingError::InvalidPort
                );
            }
            assert!(
                ReviewedActuator::new(
                    "safety",
                    "thruster",
                    &"p".repeat(MAX_PORT_BYTES),
                    live,
                    permitted(DRIVER, HARDWARE),
                    limits()
                )
                .is_ok()
            );
            for (min, max, rate, safe) in [
                (1.0, -1.0, 1.0, 0.0),
                (-1.0, 1.0, -1.0, 0.0),
                (-1.0, 1.0, 1.0, 2.0),
                (f64::NAN, 1.0, 1.0, 0.0),
                (-1.0, f64::INFINITY, 1.0, 0.0),
                (-1.0, 1.0, f64::NAN, 0.0),
            ] {
                assert_eq!(
                    OutputLimits::new(min, max, rate, safe).unwrap_err(),
                    BindingError::InvalidOutputConfig
                );
            }
            // No target, driver or hardware identity twice; a bounded review.
            let entry = |target: &str, hardware: &str, driver: &str| {
                ReviewedActuator::new(
                    "safety",
                    target,
                    THRUST,
                    live,
                    permitted(driver, hardware),
                    limits(),
                )
                .unwrap()
            };
            for (entries, error) in [
                (
                    vec![entry("thruster", "h1", "d1"), entry("thruster", "h2", "d2")],
                    BindingError::DuplicateTarget,
                ),
                (
                    vec![entry("a", "h1", "d1"), entry("b", "h2", "d1")],
                    BindingError::DuplicateDriver,
                ),
                (
                    vec![entry("a", "h1", "d1"), entry("b", "h1", "d2")],
                    BindingError::DuplicateHardware,
                ),
            ] {
                assert_eq!(
                    ReviewedDeployment::new(&identity, entries).unwrap_err(),
                    error
                );
            }
            let many = |n: usize| {
                (0..n)
                    .map(|i| entry(&format!("t{i}"), &format!("h{i}"), &format!("d{i}")))
                    .collect::<Vec<_>>()
            };
            assert!(ReviewedDeployment::new(&identity, many(MAX_REVIEWED_ACTUATORS)).is_ok());
            // Two channels of one board share its receiver.
            assert!(ReviewedDeployment::new(&identity, many(2)).is_ok());
            assert_eq!(
                many(2)[0].driver().receiver(),
                many(2)[1].driver().receiver()
            );
            assert_eq!(
                ReviewedDeployment::new(&identity, many(MAX_REVIEWED_ACTUATORS + 1)).unwrap_err(),
                BindingError::TooManyActuators
            );
            // One binding per reviewed actuator per review.
            let review = ReviewedDeployment::new(&identity, vec![reviewed(live)]).unwrap();
            assert_eq!(review.identity(), identity);
            assert_eq!(review.actuators(), [reviewed(live)]);
            // Each accessor returns its own constructor argument.
            let entry = &review.actuators()[0];
            assert_eq!(
                (entry.source(), entry.target(), entry.port(), entry.mode()),
                ("safety", "thruster", THRUST, live)
            );
            assert_eq!(
                (
                    entry.driver().endpoint(),
                    entry.driver().hardware(),
                    entry.driver().receiver()
                ),
                (DRIVER, HARDWARE, receiver())
            );
            let bounds = OutputLimits::new(-2.0, 3.0, 4.0, 0.5).unwrap();
            assert_eq!(
                (bounds.min(), bounds.max(), bounds.rate(), bounds.safe()),
                (-2.0, 3.0, 4.0, 0.5)
            );
            assert_eq!(entry.limits(), limits());
            let mut deployment = review.bind(&resolve(REFERENCE)).unwrap();
            assert!(deployment.take("thruster").is_ok());
            assert_eq!(
                deployment.take("thruster").unwrap_err(),
                BindingError::AlreadyBound
            );
        }
        other => panic!("unknown scenario {other}"),
    }
}
