//! WP-A05 aggregate process-tree budget (M02.07). Default scenarios need no
//! cgroup. Ignored scenarios need `NEURADIX_TEST_CGROUP_PARENT`, a delegated
//! cgroup v2 directory (WP-A01 Tool Prerequisites); each runs in its own
//! process under a 10-second external timeout and prints one
//! `NRX_TREE_EVIDENCE` line. See `tree_harness`.
#![cfg(all(target_os = "linux", not(target_env = "uclibc")))]

mod tree_harness;

use tree_harness::{Scenario, run};

macro_rules! default_scenarios {
    ($($name:ident),+ $(,)?) => {$(
        #[test]
        fn $name() {
            run(stringify!($name), false, scenarios::$name);
        }
    )+};
}
macro_rules! delegated_scenarios {
    ($($name:ident),+ $(,)?) => {$(
        #[test]
        #[ignore = "needs NEURADIX_TEST_CGROUP_PARENT, a delegated cgroup v2 directory (WP-A01)"]
        fn $name() {
            run(stringify!($name), true, scenarios::$name);
        }
    )+};
}

default_scenarios!(
    relative_parent_rejected,
    unconfigured_worker_is_unavailable_mode,
    non_cgroup_parent_refused_before_python,
);
delegated_scenarios!(
    descendant_cpu_aggregated,
    cpu_budget_enforced_during_request,
    cpu_budget_enforced_during_launch,
    cpu_budget_detected_at_idle_poll,
    cpu_budget_attributed_at_exit,
    cpu_budget_attributed_at_closed_stdout,
    escaped_and_churning_descendants_killed,
    bounded_io_failures_under_tree,
    shutdown_and_drop_remove_leaf,
    failed_restart_charged_before_python,
    missing_memory_controller_refused,
    cgroup_file_and_unwritable_parent_refused,
    failed_spawn_removes_leaf,
    supervisor_pulled_into_leaf_is_not_killed,
    unreadable_own_cgroup_is_not_killed,
    replaced_leaf_reported_lost,
    local_control_continues_under_tree_enforcement,
);

mod scenarios {
    use super::Scenario;
    use super::tree_harness::*;
    use neuradix_python::{
        CleanupState, PythonWorker, TreeCleanupState, TreeResource, TreeStage, TreeUsage,
        WorkerError, WorkerFailure, WorkerSupervisor,
    };
    use neuradix_runtime::HealthState;
    use serde_json::{Value, json};
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    const SECOND: Duration = Duration::from_secs(1);

    fn cpu_exceeded(error: &WorkerError) -> TreeUsage {
        match cause(error) {
            WorkerError::TreeBudgetExceeded {
                resource: TreeResource::Cpu,
                usage,
            } => *usage,
            other => panic!("expected the CPU budget, got {other:?}"),
        }
    }
    fn pids(value: &Value) -> Vec<u32> {
        value["pids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|pid| pid.as_u64().unwrap() as u32)
            .collect()
    }
    fn all_dead(s: &Scenario, worker: u32) {
        for pid in s.pids().into_iter().chain([worker]) {
            await_dead(pid);
        }
    }

    pub fn relative_parent_rejected(s: &Scenario) {
        let base = s.config("serve");
        assert_eq!(base.tree_budget(), None);
        assert_eq!(base.cgroup_parent(), None);
        assert!(matches!(
            base.clone().with_tree_budget("relative/workers", budget(1)),
            Err(WorkerError::InvalidConfig(_))
        ));
        let configured = base
            .with_tree_budget("/sys/fs/cgroup/workers", budget(2))
            .unwrap();
        assert_eq!(configured.tree_budget(), Some(budget(2)));
        assert_eq!(
            configured.cgroup_parent(),
            Some(Path::new("/sys/fs/cgroup/workers"))
        );
    }

    /// Not configured: no measurement, no leaf, and behaviour as before.
    pub fn unconfigured_worker_is_unavailable_mode(s: &Scenario) {
        let mut worker = launch(&s.config("serve"));
        assert_eq!(worker.applied_tree_budget(), None);
        assert_eq!(worker.tree_usage(), None);
        let out = worker.send(&json!({"op": "echo", "x": 1})).unwrap();
        assert_eq!(out["x"], 1);
        assert_ne!(worker.health(), HealthState::Unavailable);
        assert_eq!(worker.tree_usage(), None);
        let start = Instant::now();
        let report = worker.shutdown();
        assert_bounded(start, TOTAL);
        assert_eq!(report.state, CleanupState::Reaped);
        assert_eq!(report.signal_error, None);
        assert_eq!(report.tree, None);
        assert_eq!(worker.tree_usage(), None);
        // A failure is not wrapped: cleanup was clean and there is no leaf.
        let mut worker = launch(&s.config("serve"));
        let error = worker.send(&json!({"op": "exit"})).unwrap_err();
        assert!(!matches!(error, WorkerError::Cleanup { .. }), "{error:?}");
        exit_kind(&error);
        assert_eq!(worker.cleanup_report().unwrap().tree, None);
        assert_eq!(s.starts(), 2);
    }

    /// Platform limits: a parent that is not a cgroup v2 directory is refused
    /// before any process is spawned.
    pub fn non_cgroup_parent_refused_before_python(s: &Scenario) {
        let plain = s.state.join("plain");
        std::fs::create_dir(&plain).unwrap();
        let file = s.state.join("file");
        std::fs::write(&file, "").unwrap();
        let missing = s.state.join("missing");
        for (parent, errno) in [(plain, None), (missing, Some(2)), (file, Some(20))] {
            let config = s
                .config("serve")
                .with_tree_budget(&parent, budget(1))
                .unwrap();
            let start = Instant::now();
            let error = launch_err(&config);
            assert_bounded(start, Duration::ZERO);
            assert!(
                matches!(
                    error,
                    WorkerError::TreeSetup { stage: TreeStage::Filesystem, errno: found }
                        if found == errno
                ),
                "{}: {error:?}",
                parent.display()
            );
        }
        assert_eq!(s.starts(), 0, "Python never ran");
    }

    /// cpu.stat aggregates the worker, two children and a setsid double-fork
    /// orphan, against each process's own getrusage.
    pub fn descendant_cpu_aggregated(s: &Scenario) {
        let config = s
            .tree("serve", budget(60))
            .with_request_timeout(Duration::from_secs(10))
            .unwrap();
        let mut worker = launch(&config);
        // The last handshake sample, taken while Python started.
        let startup = worker
            .tree_usage()
            .expect("sampled during launch")
            .cpu_time();
        let out = worker
            .send(&json!({"op": "aggregate", "burn": 0.3}))
            .unwrap();
        let oracle = Duration::from_secs_f64(out["self_cpu"].as_f64().unwrap());
        assert_ne!(worker.health(), HealthState::Unavailable);
        let usage = worker.tree_usage().unwrap().cpu_time();
        let low = oracle.saturating_sub(Duration::from_millis(20));
        let high = oracle + Duration::from_millis(150) + oracle / 10;
        assert!(
            usage >= low && usage <= high,
            "tree {usage:?} outside [{low:?}, {high:?}] around the getrusage sum {oracle:?}"
        );
        let start = Instant::now();
        let report = worker.shutdown();
        let wait = start.elapsed();
        assert_bounded(start, TOTAL);
        let tree = report.tree.unwrap();
        assert_eq!(tree.state, TreeCleanupState::Removed);
        assert_eq!(tree.kill_error, None);
        assert!(tree.cpu_time.unwrap() >= usage);
        all_dead(s, worker.process_id());
        assert!(s.leaves().is_empty());
        evidence(json!({
            "case": "descendant_cpu_aggregated", "budget_s": 60,
            "startup_ms": millis(startup), "getrusage_sum_ms": millis(oracle),
            "parts_s": out["parts"], "tree_ms": millis(usage),
            "final_ms": millis(tree.cpu_time.unwrap()),
            "difference_ms": millis(usage) - millis(oracle),
            "shutdown_ms": millis(wait), "cleanup": format!("{:?}", tree.state),
            "leaf_removed": true
        }));
    }

    /// Two burners started by a handler that then hangs: the request returns
    /// the CPU budget error long before its 10 s timeout.
    pub fn cpu_budget_enforced_during_request(s: &Scenario) {
        let config = s
            .tree("serve", budget(1))
            .with_request_timeout(Duration::from_secs(10))
            .unwrap();
        let mut worker = launch(&config);
        let startup = worker.tree_usage().unwrap().cpu_time();
        let start = Instant::now();
        let error = worker
            .send(&json!({"op": "burn", "n": 2, "hang": true}))
            .unwrap_err();
        let wait = start.elapsed();
        let detected = cpu_exceeded(&error);
        assert!(wait <= 2 * SECOND, "returned after {wait:?}");
        assert!(detected.cpu_time() >= SECOND);
        assert_eq!(worker.last_failure(), Some(WorkerFailure::TreeBudget));
        let report = worker.cleanup_report().unwrap();
        let tree = report.tree.unwrap();
        assert!(
            matches!(
                tree.state,
                TreeCleanupState::Removed | TreeCleanupState::Deferred
            ),
            "{tree:?}"
        );
        let gone = s.await_no_leaves(SECOND);
        let final_cpu = worker.tree_usage().unwrap().cpu_time();
        let overshoot = final_cpu.saturating_sub(SECOND);
        assert!(overshoot <= Duration::from_millis(200), "{overshoot:?}");
        all_dead(s, worker.process_id());
        evidence(json!({
            "case": "cpu_budget_enforced_during_request", "budget_s": 1,
            "startup_ms": millis(startup), "detected_ms": millis(detected.cpu_time()),
            "final_ms": millis(final_cpu), "overshoot_ms": millis(overshoot),
            "wait_ms": millis(wait), "cleanup": format!("{:?}", tree.state),
            "leaf_gone_after_ms": millis(gone), "leaf_removed": true
        }));
    }

    /// Import-time burners are caught inside the handshake.
    pub fn cpu_budget_enforced_during_launch(s: &Scenario) {
        let start = Instant::now();
        let error = launch_err(&s.tree("launch_burn", budget(1)));
        let wait = start.elapsed();
        let detected = cpu_exceeded(&error);
        assert!(wait <= 2 * SECOND, "returned after {wait:?}");
        let overshoot = detected.cpu_time().saturating_sub(SECOND);
        assert!(overshoot <= Duration::from_millis(200), "{overshoot:?}");
        let cleanup = match &error {
            WorkerError::Cleanup { report, .. } => format!("{:?}", report.tree),
            _ => "clean (Reaped, Removed)".into(),
        };
        let gone = s.await_no_leaves(SECOND);
        for pid in s.pids() {
            await_dead(pid);
        }
        assert_eq!(s.starts(), 1);
        evidence(json!({
            "case": "cpu_budget_enforced_during_launch", "budget_s": 1,
            "detected_ms": millis(detected.cpu_time()), "overshoot_ms": millis(overshoot),
            "wait_ms": millis(wait), "cleanup": cleanup,
            "leaf_gone_after_ms": millis(gone), "leaf_removed": true
        }));
    }

    /// An idle worker whose children burn is retired by the next poll.
    pub fn cpu_budget_detected_at_idle_poll(s: &Scenario) {
        let mut supervisor = WorkerSupervisor::start(s.tree("serve", budget(1)), 0).unwrap();
        let worker = supervisor.worker().unwrap();
        let pid = worker.process_id();
        worker.send(&json!({"op": "burn", "n": 2})).unwrap();
        let issued = Instant::now();
        let mut polls = 0;
        let error = loop {
            std::thread::sleep(Duration::from_millis(50));
            polls += 1;
            if let Err(error) = supervisor.poll() {
                break error;
            }
            assert!(
                issued.elapsed() < 5 * SECOND,
                "the budget was never enforced"
            );
        };
        let wait = issued.elapsed();
        let detected = cpu_exceeded(&error);
        let overshoot = detected.cpu_time().saturating_sub(SECOND);
        assert!(overshoot <= Duration::from_millis(300), "{overshoot:?}");
        assert_eq!(supervisor.last_failure(), Some(WorkerFailure::TreeBudget));
        let gone = s.await_no_leaves(SECOND);
        all_dead(s, pid);
        evidence(json!({
            "case": "cpu_budget_detected_at_idle_poll", "budget_s": 1, "poll_ms": 50,
            "polls": polls, "detected_ms": millis(detected.cpu_time()),
            "overshoot_ms": millis(overshoot), "wait_ms": millis(wait),
            "leaf_gone_after_ms": millis(gone), "leaf_removed": true
        }));
    }

    /// The tree exceeds its budget and the worker exits with no supervision
    /// call in between: the exit is attributed to the budget, not reported
    /// as a plain exit.
    pub fn cpu_budget_attributed_at_exit(s: &Scenario) {
        let mut supervisor = WorkerSupervisor::start(s.tree("serve", budget(1)), 0).unwrap();
        let worker = supervisor.worker().unwrap();
        let leader = worker.process_id();
        worker
            .send(&json!({"op": "burn", "n": 2, "seconds": 0.6, "then_exit": true}))
            .unwrap();
        let start = Instant::now();
        while running(leader) {
            assert!(start.elapsed() < 5 * SECOND, "the worker did not exit");
            std::thread::sleep(Duration::from_millis(5));
        }
        let exited = start.elapsed();
        let error = supervisor.poll().unwrap_err();
        let detected = cpu_exceeded(&error);
        assert!(detected.cpu_time() >= Duration::from_millis(1200));
        assert_eq!(supervisor.last_failure(), Some(WorkerFailure::TreeBudget));
        let gone = s.await_no_leaves(SECOND);
        all_dead(s, leader);
        evidence(json!({
            "case": "cpu_budget_attributed_at_exit", "budget_s": 1, "burned_s": [0.6, 0.6],
            "exited_after_ms": millis(exited), "detected_ms": millis(detected.cpu_time()),
            "cause": "TreeBudgetExceeded", "leaf_gone_after_ms": millis(gone),
            "leaf_removed": true
        }));
    }

    /// The worker closes its stdout the moment its leaf reaches the budget
    /// and stays alive. Whether a sample or the end of file comes first, the
    /// failure is attributed to the budget, not reported as a closed stdout.
    pub fn cpu_budget_attributed_at_closed_stdout(s: &Scenario) {
        let config = s
            .tree("serve", budget(1))
            .with_request_timeout(Duration::from_secs(10))
            .unwrap();
        let mut worker = launch(&config);
        let leader = worker.process_id();
        let start = Instant::now();
        let error = worker
            .send(&json!({"op": "close_at_budget", "budget_s": 1}))
            .unwrap_err();
        let wait = start.elapsed();
        let detected = cpu_exceeded(&error);
        let overshoot = detected.cpu_time().saturating_sub(SECOND);
        assert!(overshoot <= Duration::from_millis(300), "{overshoot:?}");
        let gone = s.await_no_leaves(SECOND);
        all_dead(s, leader);
        evidence(json!({
            "case": "cpu_budget_attributed_at_closed_stdout", "budget_s": 1,
            "detected_ms": millis(detected.cpu_time()), "overshoot_ms": millis(overshoot),
            "wait_ms": millis(wait), "cause": "TreeBudgetExceeded",
            "leaf_gone_after_ms": millis(gone), "leaf_removed": true
        }));
    }

    /// setsid double-fork escapees, nested children and a fork churn all
    /// die at shutdown, though the escapees are outside the process group.
    pub fn escaped_and_churning_descendants_killed(s: &Scenario) {
        let mut worker = launch(&s.tree("serve", budget(60)));
        let leader = worker.process_id();
        let out = worker.send(&json!({"op": "escape"})).unwrap();
        let tracked = pids(&out);
        let (group, session) = group_and_session(leader);
        for pid in &tracked[..2] {
            let (their_group, their_session) = group_and_session(*pid);
            assert_ne!(their_group, group, "escapee {pid} is outside the group");
            assert_ne!(
                their_session, session,
                "escapee {pid} is outside the session"
            );
        }
        assert!(tracked.iter().all(|pid| running(*pid)));
        let start = Instant::now();
        let report = worker.shutdown();
        let wait = start.elapsed();
        assert_bounded(start, TOTAL);
        let tree = report.tree.unwrap();
        assert_eq!(tree.state, TreeCleanupState::Removed, "{report:?}");
        assert_eq!(tree.kill_error, None);
        all_dead(s, leader);
        assert!(s.leaves().is_empty());
        evidence(json!({
            "case": "escaped_and_churning_descendants_killed", "budget_s": 60,
            "tracked": tracked.len(), "recorded": s.pids().len(),
            "final_ms": millis(tree.cpu_time.unwrap()), "shutdown_ms": millis(wait),
            "cleanup": format!("{:?}", tree.state), "leaf_removed": true
        }));
    }

    /// The bounded.rs stdio failures keep their errors and bounds in a tree.
    pub fn bounded_io_failures_under_tree(s: &Scenario) {
        let mut waits = serde_json::Map::new();
        for mode in ["blocked_stdin", "flood", "close_stdout", "hang"] {
            let mut worker = launch(&s.adversary(mode, budget(60)));
            let pid = worker.process_id();
            let payload = if mode == "blocked_stdin" {
                json!("x".repeat(900_000))
            } else {
                Value::Null
            };
            let start = Instant::now();
            let error = worker.send(&payload).unwrap_err();
            let wait = start.elapsed();
            assert_bounded(start, TOTAL);
            let expected = matches!(
                (mode, cause(&error)),
                ("blocked_stdin" | "hang", WorkerError::Timeout)
                    | ("flood", WorkerError::QueueMessagesExceeded { .. })
                    | ("close_stdout", WorkerError::StdoutClosed)
            );
            assert!(expected, "{mode}: {error:?}");
            assert_eq!(worker.health(), HealthState::Unavailable);
            let report = worker.cleanup_report().unwrap();
            let repeat = Instant::now();
            assert_eq!(worker.shutdown(), report);
            assert_bounded(repeat, Duration::ZERO);
            assert_eq!(report.tree.unwrap().state, TreeCleanupState::Removed);
            assert!(worker.tree_usage().is_some());
            await_dead(pid);
            assert!(s.leaves().is_empty());
            waits.insert(mode.into(), json!(millis(wait)));
        }
        evidence(json!({
            "case": "bounded_io_failures_under_tree", "budget_s": 60,
            "total_ms": millis(TOTAL), "wait_ms": waits, "cleanup": "Removed",
            "leaf_removed": true
        }));
    }

    pub fn shutdown_and_drop_remove_leaf(s: &Scenario) {
        let mut worker = launch(&s.tree("serve", budget(60)));
        worker.send(&json!({"op": "escape"})).unwrap();
        let start = Instant::now();
        let report = worker.shutdown();
        let shutdown = start.elapsed();
        assert_bounded(start, TOTAL);
        assert_eq!(report.tree.unwrap().state, TreeCleanupState::Removed);
        all_dead(s, worker.process_id());
        assert!(s.leaves().is_empty());
        let mut worker = launch(&s.tree("serve", budget(60)));
        let leader = worker.process_id();
        worker.send(&json!({"op": "escape"})).unwrap();
        let start = Instant::now();
        drop(worker);
        let dropped = start.elapsed();
        assert_bounded(start, RESERVE);
        let gone = s.await_no_leaves(SECOND);
        all_dead(s, leader);
        evidence(json!({
            "case": "shutdown_and_drop_remove_leaf", "budget_s": 60,
            "shutdown_ms": millis(shutdown), "drop_ms": millis(dropped),
            "leaf_gone_after_drop_ms": millis(gone), "leaf_removed": true
        }));
    }

    /// A setup failure after the first worker is charged to the restart
    /// budget although Python never runs again.
    pub fn failed_restart_charged_before_python(s: &Scenario) {
        let mut supervisor = WorkerSupervisor::start(s.tree("serve", budget(60)), 2).unwrap();
        assert_eq!(s.starts(), 1);
        let error = supervisor
            .worker()
            .unwrap()
            .send(&json!({"op": "exit"}))
            .unwrap_err();
        exit_kind(&error);
        assert_eq!(supervisor.health(), HealthState::Unavailable);
        s.await_no_leaves(SECOND);
        std::fs::write(s.sub().join("cgroup.max.descendants"), "0").unwrap();
        let mut waits = Vec::new();
        for used in 1..=2 {
            let start = Instant::now();
            let error = supervisor.poll().unwrap_err();
            waits.push(millis(start.elapsed()));
            assert_bounded(start, Duration::ZERO);
            assert!(
                matches!(
                    error,
                    WorkerError::TreeSetup {
                        stage: TreeStage::Creation,
                        errno: Some(11)
                    }
                ),
                "{error:?}"
            );
            assert_eq!(supervisor.restarts_used(), used);
            assert_eq!(supervisor.last_failure(), Some(WorkerFailure::Launch));
        }
        assert!(matches!(
            supervisor.poll(),
            Err(WorkerError::RestartBudgetExhausted { used: 2, max: 2 })
        ));
        assert_eq!(s.starts(), 1, "Python started exactly once");
        assert!(s.leaves().is_empty());
        evidence(json!({
            "case": "failed_restart_charged_before_python", "budget_s": 60,
            "refusal": "Creation EAGAIN", "restarts_used": 2, "python_starts": 1,
            "refusal_ms": waits, "leaf_removed": true
        }));
    }

    pub fn missing_memory_controller_refused(s: &Scenario) {
        let memory = budget(60).with_memory_bytes(64 << 20).unwrap();
        let start = Instant::now();
        let error = launch_err(&s.tree("serve", memory));
        let wait = start.elapsed();
        assert_bounded(start, Duration::ZERO);
        assert!(
            matches!(
                error,
                WorkerError::TreeSetup {
                    stage: TreeStage::Controllers,
                    errno: None
                }
            ),
            "{error:?}"
        );
        assert!(s.leaves().is_empty());
        assert_eq!(s.starts(), 0);
        evidence(json!({
            "case": "missing_memory_controller_refused", "budget_s": 60,
            "memory_mib": 64, "refusal": "Controllers", "wait_ms": millis(wait),
            "leaf_created": false
        }));
    }

    pub fn cgroup_file_and_unwritable_parent_refused(s: &Scenario) {
        let cases: [(PathBuf, TreeStage, i32); 2] = [
            (
                s.sub().join("cgroup.procs"),
                TreeStage::Filesystem,
                20, // ENOTDIR: interface files report the cgroup2 magic too
            ),
            (cgroup_root(), TreeStage::Creation, 13), // EACCES: root-owned
        ];
        for (parent, expected, errno) in &cases {
            let config = s
                .config("serve")
                .with_tree_budget(parent, budget(60))
                .unwrap();
            let start = Instant::now();
            let error = launch_err(&config);
            assert_bounded(start, Duration::ZERO);
            assert!(
                matches!(
                    error,
                    WorkerError::TreeSetup { stage, errno: Some(found) }
                        if stage == *expected && found == *errno
                ),
                "{}: {error:?}",
                parent.display()
            );
        }
        assert_eq!(s.starts(), 0);
        assert!(s.leaves().is_empty());
        evidence(json!({
            "case": "cgroup_file_and_unwritable_parent_refused", "budget_s": 60,
            "refusals": ["Filesystem ENOTDIR", "Creation EACCES"], "python_starts": 0
        }));
    }

    /// A launcher that cannot be spawned after the leaf exists leaves no
    /// leaf behind.
    pub fn failed_spawn_removes_leaf(s: &Scenario) {
        let config = s
            .tree("serve", budget(60))
            .with_resource_launcher(s.state.join("missing-launcher"))
            .unwrap();
        let start = Instant::now();
        let error = launch_err(&config);
        let wait = start.elapsed();
        assert_bounded(start, Duration::ZERO);
        assert!(matches!(error, WorkerError::Launch(_)), "{error:?}");
        assert!(s.leaves().is_empty());
        assert_eq!(s.starts(), 0);
        evidence(json!({
            "case": "failed_spawn_removes_leaf", "budget_s": 60, "refusal": "Launch",
            "wait_ms": millis(wait), "leaf_removed": true
        }));
    }

    /// A same-user worker pulls the supervisor into its leaf: cleanup must
    /// not write cgroup.kill, and the reaper finishes once it has left.
    pub fn supervisor_pulled_into_leaf_is_not_killed(s: &Scenario) {
        let original = own_cgroup();
        let mut worker = launch(&s.tree("serve", budget(60)));
        let out = worker.send(&json!({"op": "pull_supervisor"})).unwrap();
        assert_eq!(out["moved"], std::process::id());
        let leaves = s.leaves();
        assert_eq!(leaves.len(), 1);
        let inside = own_cgroup();
        assert_ne!(inside, original);
        assert_eq!(
            cgroup_root().join(inside.trim_start_matches('/')),
            leaves[0]
        );
        let start = Instant::now();
        let report = worker.shutdown();
        let wait = start.elapsed();
        assert_bounded(start, TOTAL);
        let tree = report.tree.unwrap();
        assert_eq!(tree.state, TreeCleanupState::SupervisorInside);
        assert_eq!(tree.kill_error, None);
        assert_eq!(report.state, CleanupState::Reaped);
        // Still alive, so no kill was written; the leaf is kept until we leave.
        assert!(leaves[0].exists());
        let back = cgroup_root().join(original.trim_start_matches('/'));
        std::fs::write(back.join("cgroup.procs"), std::process::id().to_string()).unwrap();
        assert_eq!(own_cgroup(), original);
        let gone = s.await_no_leaves(SECOND);
        evidence(json!({
            "case": "supervisor_pulled_into_leaf_is_not_killed", "budget_s": 60,
            "shutdown_ms": millis(wait), "cleanup": format!("{:?}", tree.state),
            "kill_written": false, "leaf_gone_after_return_ms": millis(gone),
            "leaf_removed": true
        }));
    }

    /// As above, but the supervisor cannot open `/proc/self/cgroup` (no free
    /// descriptor) when cleanup runs: the guard fails safe and writes no kill.
    pub fn unreadable_own_cgroup_is_not_killed(s: &Scenario) {
        use nix::sys::resource::{Resource, getrlimit, setrlimit};
        let original = own_cgroup();
        let mut worker = launch(&s.tree("serve", budget(60)));
        let out = worker.send(&json!({"op": "pull_supervisor"})).unwrap();
        assert_eq!(out["moved"], std::process::id());
        let leaves = s.leaves();
        assert_eq!(leaves.len(), 1);
        let (soft, hard) = getrlimit(Resource::RLIMIT_NOFILE).unwrap();
        // Descriptors 0 to 2 are open, so every new open fails with EMFILE.
        setrlimit(Resource::RLIMIT_NOFILE, 3, hard).unwrap();
        let blocked = std::fs::read_to_string("/proc/self/cgroup").unwrap_err();
        let start = Instant::now();
        let report = worker.shutdown();
        let wait = start.elapsed();
        setrlimit(Resource::RLIMIT_NOFILE, soft, hard).unwrap();
        assert_eq!(blocked.raw_os_error(), Some(24), "{blocked:?}");
        assert_bounded(start, TOTAL);
        let tree = report.tree.unwrap();
        assert_eq!(tree.state, TreeCleanupState::SupervisorInside);
        assert_eq!(tree.kill_error, None);
        assert!(leaves[0].exists());
        let back = cgroup_root().join(original.trim_start_matches('/'));
        std::fs::write(back.join("cgroup.procs"), std::process::id().to_string()).unwrap();
        assert_eq!(own_cgroup(), original);
        let gone = s.await_no_leaves(SECOND);
        evidence(json!({
            "case": "unreadable_own_cgroup_is_not_killed", "budget_s": 60,
            "open_error": "EMFILE", "shutdown_ms": millis(wait),
            "cleanup": format!("{:?}", tree.state), "kill_written": false,
            "leaf_gone_after_return_ms": millis(gone), "leaf_removed": true
        }));
    }

    /// The worker replaces its leaf with a same-named directory: the next
    /// poll fails closed and the replacement is never touched.
    pub fn replaced_leaf_reported_lost(s: &Scenario) {
        use std::os::unix::fs::MetadataExt;
        let mut supervisor = WorkerSupervisor::start(s.tree("serve", budget(60)), 0).unwrap();
        let out = supervisor
            .worker()
            .unwrap()
            .send(&json!({"op": "replace_leaf"}))
            .unwrap();
        let replacement = PathBuf::from(out["leaf"].as_str().unwrap());
        // The fixture replaces the leaf only now, while nothing samples it.
        std::fs::write(s.state.join("go"), "").unwrap();
        let end = Instant::now() + 5 * SECOND;
        let inode: u64 = loop {
            if let Ok(text) = std::fs::read_to_string(s.state.join("replaced")) {
                break text.trim().parse().unwrap();
            }
            assert!(Instant::now() < end, "the fixture never replaced its leaf");
            std::thread::sleep(Duration::from_millis(1));
        };
        let start = Instant::now();
        let error = supervisor.poll().unwrap_err();
        let wait = start.elapsed();
        assert_bounded(start, Duration::ZERO);
        // A lost leaf is unclean cleanup, so the cause is wrapped.
        assert!(matches!(error, WorkerError::Cleanup { .. }), "{error:?}");
        let errno = match cause(&error) {
            WorkerError::Io(io) => io.raw_os_error(),
            other => panic!("expected Io, got {other:?}"),
        };
        assert!(matches!(errno, Some(2 | 19)), "{error:?}");
        assert_eq!(supervisor.last_failure(), Some(WorkerFailure::Io));
        let report = supervisor.worker().unwrap().cleanup_report().unwrap();
        let tree = report.tree.unwrap();
        assert_eq!(tree.state, TreeCleanupState::Lost);
        assert_eq!(std::fs::metadata(&replacement).unwrap().ino(), inode);
        // The killed fixture leaves the replacement; this harness removes it.
        let end = Instant::now() + SECOND;
        while std::fs::remove_dir(&replacement).is_err() {
            assert!(Instant::now() < end, "replacement not emptied");
            std::thread::sleep(Duration::from_millis(2));
        }
        evidence(json!({
            "case": "replaced_leaf_reported_lost", "budget_s": 60,
            "errno": errno, "poll_ms": millis(wait), "cleanup": format!("{:?}", tree.state),
            "kill_error": tree.kill_error, "replacement_untouched": true
        }));
    }

    /// A local controller keeps its 5 ms cadence while a tree is attached,
    /// exceeds its CPU budget and is cleaned up.
    pub fn local_control_continues_under_tree_enforcement(s: &Scenario) {
        use neuradix_safety::{
            AuthorityLease, Capability, CommandMeta, CommandPolicy, CommandRequest, Constraint,
            Generation, Identity, LeaseTable, SafetyGate, SessionConfig, SharedTimeline,
        };
        use neuradix_time::{ClockDomain, Duration as RobotDuration, Timestamp};
        let t = |n| Timestamp::new(ClockDomain::Monotonic, n);
        let generation = Generation::new(1).unwrap();
        let policy = CommandPolicy::new(
            SharedTimeline::new(1, ClockDomain::Monotonic).unwrap(),
            RobotDuration::from_secs(1),
            RobotDuration::ZERO,
            RobotDuration::from_millis(100),
        )
        .unwrap();
        let session = SessionConfig::new(generation, t(0), t(10_000_000_000), policy).unwrap();
        let mut table = LeaseTable::new();
        table
            .grant(AuthorityLease::new(
                Identity::new("local"),
                Capability::new("thrust"),
                session,
                None,
            ))
            .unwrap();
        let mut gate = SafetyGate::new(
            table,
            vec![Constraint::range("range", -1.0, 1.0).unwrap()],
            0.0,
        )
        .unwrap();
        let config = s
            .tree("serve", budget(1))
            .with_request_timeout(Duration::from_secs(10))
            .unwrap();
        let task = std::thread::spawn(move || {
            let mut worker = PythonWorker::launch(&config).unwrap_or_else(|e| panic!("{e:?}"));
            let start = Instant::now();
            let error = worker
                .send(&json!({"op": "burn", "n": 2, "hang": true}))
                .unwrap_err();
            let wait = start.elapsed();
            let usage = cpu_exceeded(&error);
            (worker.health(), usage, worker.process_id(), wait)
        });
        let mut ticks = 0u64;
        let mut last = Instant::now();
        let mut max_gap = Duration::ZERO;
        while !task.is_finished() {
            let now = t(ticks as i128 * 5_000_000);
            let meta = CommandMeta {
                generation,
                sequence: ticks,
                source_at: now,
                deadline: t(now.as_nanos() + 100_000_000),
                timeline: 1,
            };
            let decision = gate.evaluate(
                Some(CommandRequest::new(
                    Identity::new("local"),
                    Capability::new("thrust"),
                    0.5,
                    meta,
                )),
                now,
            );
            assert_eq!(decision.applied, 0.5);
            ticks += 1;
            max_gap = max_gap.max(last.elapsed());
            last = Instant::now();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(ticks >= 5, "local controller did not progress");
        let (health, usage, leader, wait) = task.join().unwrap();
        assert_eq!(health, HealthState::Unavailable);
        // Enforced by sampling while the request waits, not by a later exit.
        assert!(wait <= 2 * SECOND, "returned after {wait:?}");
        let overshoot = usage.cpu_time().saturating_sub(SECOND);
        assert!(overshoot <= Duration::from_millis(200), "{overshoot:?}");
        let gone = s.await_no_leaves(SECOND);
        all_dead(s, leader);
        gate.leases_mut()
            .revoke(&Identity::new("local"), &Capability::new("thrust"));
        assert_eq!(
            gate.evaluate(None, t(ticks as i128 * 5_000_000)).applied,
            0.0
        );
        evidence(json!({
            "case": "local_control_continues_under_tree_enforcement", "budget_s": 1,
            "ticks": ticks, "max_tick_gap_ms": millis(max_gap),
            "detected_ms": millis(usage.cpu_time()), "overshoot_ms": millis(overshoot),
            "wait_ms": millis(wait), "leaf_gone_after_ms": millis(gone),
            "leaf_removed": true
        }));
    }
}
