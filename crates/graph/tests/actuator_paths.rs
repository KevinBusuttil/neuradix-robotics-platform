//! Declared actuator paths (WP-A08, M02.06). Each scenario has an independent
//! ten-second process deadline, like the other graph suites.
use neuradix_graph::{
    ContractRegistry, GraphReport, from_yaml_str, validate, validate_with_registry,
};
use std::{
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

const REFERENCE: &str = include_str!("../../../examples/reference-auv/deployment.yaml");
const THRUST: &str = "io.neuradix.actuation/thrust-command@1.0.0";

fn registry() -> ContractRegistry {
    ContractRegistry::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/standard"),
    )
    .unwrap()
}
fn resolved(manifest: &str) -> GraphReport {
    validate_with_registry(
        &from_yaml_str(manifest, Path::new("t")).unwrap(),
        &registry(),
    )
}
/// Replace exactly one occurrence, so a fixture edit cannot silently miss.
fn edit(manifest: &str, from: &str, to: &str) -> String {
    assert_eq!(manifest.matches(from).count(), 1, "{from}");
    manifest.replacen(from, to, 1)
}
/// (source, target, port reference) in report order.
fn edges(report: &GraphReport) -> Vec<(String, String, String)> {
    report
        .actuator_paths()
        .iter()
        .map(|p| {
            (
                p.source().to_owned(),
                p.target().to_owned(),
                p.port().reference.clone(),
            )
        })
        .collect()
}
fn edge(source: &str, target: &str) -> (String, String, String) {
    (source.to_owned(), target.to_owned(), THRUST.to_owned())
}

fn run(name: &str) {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "paths_child", "--nocapture"])
        .env("NEURADIX_PATHS_CASE", name)
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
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
        std::thread::sleep(Duration::from_millis(5));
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
scenario!(paths_need_a_resolved_identity);
scenario!(paths_list_every_actuator_edge_and_nothing_else);
scenario!(delayed_edges_and_instantaneous_cycles);

#[test]
fn paths_child() {
    let Ok(name) = std::env::var("NEURADIX_PATHS_CASE") else {
        return;
    };
    match name.as_str() {
        "paths_need_a_resolved_identity" => {
            let raw = from_yaml_str(REFERENCE, Path::new("t")).unwrap();
            // Without a registry: valid, declared identity only, no paths.
            let offline = validate(&raw);
            assert!(offline.is_valid() && offline.resolved_identity().is_none());
            assert!(offline.actuator_paths().is_empty());
            // With a registry: one path, carrying the facts the identity covers.
            let report = resolved(REFERENCE);
            let identity = report.resolved_identity().unwrap();
            assert!(identity.starts_with("neuradix.deployment.resolved.v2:sha256:"));
            assert_eq!(edges(&report), vec![edge("safety", "thruster")]);
            let path = &report.actuator_paths()[0];
            assert_eq!(path.resolved_identity(), identity);
            assert_eq!((path.node(), path.node_target()), ("main", "linux-aarch64"));
            assert_eq!(
                path.port().identifier,
                "io.neuradix.actuation/thrust-command"
            );
            assert_eq!(path.port().version, "1.0.0");
            assert!(path.port().schema_id.starts_with("sha256:"));
            assert_eq!(
                Some(path.port()),
                report.resolved().iter().find(|r| r.reference == THRUST)
            );
            assert!(path.delay().is_instantaneous());
            // An invalid graph has neither identity nor paths, even with a registry.
            let bypass = edit(
                REFERENCE,
                "    - from: safety\n      to: thruster",
                "    - from: planner\n      to: thruster",
            );
            let bypass = edit(
                &bypass,
                "      provides: [io.neuradix.control/depth-setpoint@1.0.0]",
                "      provides: [io.neuradix.control/depth-setpoint@1.0.0, io.neuradix.actuation/thrust-command@1.0.0]",
            );
            let report = resolved(&bypass);
            assert!(
                report
                    .issues()
                    .iter()
                    .any(|i| i.code == "actuator-authority-bypass")
            );
            assert!(report.resolved_identity().is_none() && report.actuator_paths().is_empty());
            // An actuator placed on an empty node name is missing its node, not a
            // valid graph whose actuator edge would be left out of the paths.
            let nowhere = edit(
                REFERENCE,
                "    - name: thruster\n      node: main",
                "    - name: thruster\n      node: \"\"",
            );
            let report = resolved(&nowhere);
            assert!(
                report
                    .issues()
                    .iter()
                    .any(|i| i.code == "missing-field" && i.path == "spec.components[4].node"),
                "{:?}",
                report.issues()
            );
            assert!(report.resolved_identity().is_none() && report.actuator_paths().is_empty());
        }
        "paths_list_every_actuator_edge_and_nothing_else" => {
            // A second component labelled `role: safety` and called `Safety`, a
            // second actuator, and a second contract on `safety -> thruster`. All
            // new edges are declarations like the first.
            let setpoint = "io.neuradix.control/depth-setpoint@1.0.0";
            let two_ports = edit(
                REFERENCE,
                &format!(
                    "      role: safety\n      requires: [{setpoint}]\n      provides: [{THRUST}]"
                ),
                &format!(
                    "      role: safety\n      requires: [{setpoint}]\n      provides: [{THRUST}, {setpoint}]"
                ),
            );
            let two_ports = edit(
                &two_ports,
                &format!("      role: actuator\n      requires: [{THRUST}]"),
                &format!("      role: actuator\n      requires: [{THRUST}, {setpoint}]"),
            );
            let extended = edit(
                &two_ports,
                "    # Vertical thruster actuator (hard-real-time).",
                "    - name: Safety\n      node: main\n      executionClass: deterministic\n      role: safety\n      requires: [io.neuradix.control/depth-setpoint@1.0.0]\n      provides: [io.neuradix.actuation/thrust-command@1.0.0]\n    - name: lateral\n      node: gpu\n      executionClass: hard-real-time\n      role: actuator\n      requires: [io.neuradix.actuation/thrust-command@1.0.0]\n    # Vertical thruster actuator (hard-real-time).",
            );
            let extended = format!(
                "{extended}    - from: planner\n      to: Safety\n      contract: io.neuradix.control/depth-setpoint@1.0.0\n    - from: Safety\n      to: thruster\n      contract: {THRUST}\n    - from: safety\n      to: lateral\n      contract: {THRUST}\n    - from: safety\n      to: thruster\n      contract: {setpoint}\n"
            );
            let control = (
                "safety".to_owned(),
                "thruster".to_owned(),
                setpoint.to_owned(),
            );
            let report = resolved(&extended);
            assert!(report.is_valid(), "{:?}", report.issues());
            assert_ne!(
                report.resolved_identity(),
                resolved(REFERENCE).resolved_identity()
            );
            // Sorted by target, source and contract reference; edges into
            // non-actuators are absent.
            assert_eq!(
                edges(&report),
                vec![
                    edge("safety", "lateral"),
                    edge("Safety", "thruster"),
                    edge("safety", "thruster"),
                    control.clone(),
                ]
            );
            let lateral = &report.actuator_paths()[0];
            assert_eq!(
                (lateral.node(), lateral.node_target()),
                ("gpu", "linux-x86_64")
            );
            // Reordering the manifest changes neither the identity nor the order.
            let mut raw = from_yaml_str(&extended, Path::new("t")).unwrap();
            let spec = raw.spec.as_mut().unwrap();
            spec.connections.reverse();
            spec.components.reverse();
            let reordered = validate_with_registry(&raw, &registry());
            assert_eq!(reordered.resolved_identity(), report.resolved_identity());
            assert_eq!(reordered.actuator_paths(), report.actuator_paths());
            // Without `role: actuator`, `lateral` is no actuator whatever it drives,
            // and its edge is not a path.
            let normal = edit(
                &extended,
                "      role: actuator\n      requires: [io.neuradix.actuation/thrust-command@1.0.0]\n    # Vertical",
                "      requires: [io.neuradix.actuation/thrust-command@1.0.0]\n    # Vertical",
            );
            let report = resolved(&normal);
            assert!(report.is_valid(), "{:?}", report.issues());
            assert_eq!(
                edges(&report),
                vec![
                    edge("Safety", "thruster"),
                    edge("safety", "thruster"),
                    control
                ]
            );
        }
        "delayed_edges_and_instantaneous_cycles" => {
            // A delayed command edge into the actuator: valid, v3, delay recorded.
            let delayed = edit(
                REFERENCE,
                &format!("      to: thruster\n      contract: {THRUST}"),
                &format!(
                    "      to: thruster\n      contract: {THRUST}\n      delay: {{ticks: 2, unit: evaluation-ticks, initialization: require-seed}}"
                ),
            );
            let report = resolved(&delayed);
            assert!(report.is_valid(), "{:?}", report.issues());
            assert!(
                report
                    .resolved_identity()
                    .unwrap()
                    .starts_with("neuradix.deployment.resolved.v3:sha256:")
            );
            assert_eq!(report.actuator_paths()[0].delay().ticks(), 2);
            // A feedback loop planner -> safety -> planner: instantaneous fails and
            // has no paths; delayed on the return edge, it validates with paths.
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
            let report = resolved(&instantaneous);
            assert!(report.issues().iter().any(|i| i.code == "prohibited-cycle"));
            assert!(report.resolved_identity().is_none() && report.actuator_paths().is_empty());
            let delayed_loop = format!(
                "{instantaneous}      delay: {{ticks: 1, unit: evaluation-ticks, initialization: require-seed}}\n"
            );
            let report = resolved(&delayed_loop);
            assert!(report.is_valid(), "{:?}", report.issues());
            assert_eq!(edges(&report), vec![edge("safety", "thruster")]);
        }
        other => panic!("unknown scenario {other}"),
    }
}
