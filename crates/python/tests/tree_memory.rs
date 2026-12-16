//! WP-A05 tree memory budget (M02.07). Every scenario is ignored and needs
//! `NEURADIX_TEST_CGROUP_PARENT`, a delegated cgroup v2 directory whose
//! `cgroup.subtree_control` enables the memory controller (WP-A01 Tool
//! Prerequisites). CI runs them in the `python-tree-budget` job; on hosts
//! where memory is bound to cgroup v1 they cannot run and are recorded as
//! NOT RUN. Each prints one `NRX_TREE_EVIDENCE` line. See `tree_harness`.
#![cfg(all(target_os = "linux", not(target_env = "uclibc")))]

mod tree_harness;

use tree_harness::{Scenario, run};

macro_rules! memory_scenarios {
    ($($name:ident),+ $(,)?) => {$(
        #[test]
        #[ignore = "needs NEURADIX_TEST_CGROUP_PARENT with the memory controller delegated (WP-A01)"]
        fn $name() {
            run(stringify!($name), true, scenarios::$name);
        }
    )+};
}

memory_scenarios!(
    memory_budget_exceeded_kills_tree,
    ancestor_memory_limit_not_attributed,
    memory_within_budget_measured,
    large_tree_cleanup_measured,
);

mod scenarios {
    use super::Scenario;
    use super::tree_harness::*;
    use neuradix_python::{
        PythonWorker, ResourceLimits, TreeBudget, TreeCleanupState, TreeResource, TreeUsage,
        WorkerConfig, WorkerError, WorkerFailure, WorkerSupervisor,
    };
    use neuradix_runtime::HealthState;
    use serde_json::json;
    use std::time::{Duration, Instant};

    const MIB: u64 = 1 << 20;
    const SECOND: Duration = Duration::from_secs(1);

    /// Enable the memory controller for S's leaves; S itself holds no task.
    fn delegate_memory(s: &Scenario) {
        std::fs::write(s.sub().join("cgroup.subtree_control"), "+memory").unwrap_or_else(|error| {
            panic!(
                "cannot enable memory below {}: {error}; enable +memory in the delegated \
                 parent's cgroup.subtree_control (docs/implementation/WP-A01-Tool-Prerequisites.md)",
                s.sub().display()
            )
        });
    }
    /// Address space well above the tree budget, so RLIMIT_AS never fires first.
    fn config(s: &Scenario, budget: TreeBudget) -> WorkerConfig {
        s.tree("serve", budget)
            .with_resources(ResourceLimits::new(300, 1 << 30).unwrap())
            .with_request_timeout(Duration::from_secs(10))
            .unwrap()
    }
    fn page() -> u64 {
        nix::unistd::sysconf(nix::unistd::SysconfVar::PAGE_SIZE)
            .unwrap()
            .unwrap() as u64
    }
    /// Poll until the supervised worker fails, at most 5 s.
    fn await_failure(supervisor: &mut WorkerSupervisor, start: Instant) -> WorkerError {
        loop {
            if let Err(error) = supervisor.poll() {
                return error;
            }
            assert!(start.elapsed() < 5 * SECOND, "no failure within 5 s");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    fn final_usage(supervisor: &mut WorkerSupervisor) -> TreeUsage {
        supervisor.worker().unwrap().tree_usage().unwrap()
    }

    /// Two children touching 40 MiB each exceed a 64 MiB tree budget: the
    /// kernel kills the whole leaf and the cause is the memory budget.
    pub fn memory_budget_exceeded_kills_tree(s: &Scenario) {
        delegate_memory(s);
        let budget = budget(60).with_memory_bytes(64 * MIB).unwrap();
        let mut supervisor = WorkerSupervisor::start(config(s, budget), 0).unwrap();
        let worker = supervisor.worker().unwrap();
        assert_eq!(
            worker.applied_tree_budget().unwrap().memory_bytes(),
            Some(64 * MIB)
        );
        let leader = worker.process_id();
        let start = Instant::now();
        let error = match worker.send(&json!({"op": "alloc", "n": 2, "mib": 40})) {
            Err(error) => error,
            Ok(_) => await_failure(&mut supervisor, start),
        };
        let wait = start.elapsed();
        let detected = match cause(&error) {
            WorkerError::TreeBudgetExceeded {
                resource: TreeResource::Memory,
                usage,
            } => *usage,
            other => panic!("expected the memory budget, got {other:?}"),
        };
        assert!(detected.memory_limit_events().unwrap() >= 1);
        assert_eq!(supervisor.last_failure(), Some(WorkerFailure::TreeBudget));
        for pid in s.pids().into_iter().chain([leader]) {
            await_dead(pid);
        }
        let gone = s.await_no_leaves(2 * SECOND);
        let usage = final_usage(&mut supervisor);
        let peak = usage.memory_peak().expect("memory.peak (Linux 5.19+)");
        assert!(peak <= 64 * MIB, "peak {peak}");
        evidence(json!({
            "case": "memory_budget_exceeded_kills_tree", "budget_s": 60, "memory_mib": 64,
            "touched_mib": [40, 40], "detected_ms": millis(wait),
            "limit_events": detected.memory_limit_events(), "oom_kills": usage.memory_oom_kills(),
            "peak_bytes": peak, "final_ms": millis(usage.cpu_time()),
            "leaf_gone_after_ms": millis(gone), "leaf_removed": true
        }));
    }

    /// An OOM caused by an ancestor's limit is a plain exit, not the leaf's
    /// budget: only the leaf's own `oom` event is attributed.
    pub fn ancestor_memory_limit_not_attributed(s: &Scenario) {
        delegate_memory(s);
        std::fs::write(s.sub().join("memory.max"), (64 * MIB).to_string()).unwrap();
        let budget = budget(60).with_memory_bytes(256 * MIB).unwrap();
        let mut supervisor = WorkerSupervisor::start(config(s, budget), 0).unwrap();
        let worker = supervisor.worker().unwrap();
        let leader = worker.process_id();
        let start = Instant::now();
        let error = match worker.send(&json!({"op": "alloc", "n": 2, "mib": 50})) {
            Err(error) => error,
            Ok(_) => await_failure(&mut supervisor, start),
        };
        let wait = start.elapsed();
        let kind = exit_kind(&error);
        assert_eq!(supervisor.last_failure(), Some(WorkerFailure::Exited));
        let usage = final_usage(&mut supervisor);
        assert_eq!(usage.memory_limit_events(), Some(0));
        assert!(usage.memory_oom_kills().unwrap() >= 1);
        for pid in s.pids().into_iter().chain([leader]) {
            await_dead(pid);
        }
        let gone = s.await_no_leaves(2 * SECOND);
        evidence(json!({
            "case": "ancestor_memory_limit_not_attributed", "budget_s": 60,
            "memory_mib": 256, "ancestor_mib": 64, "touched_mib": [50, 50],
            "wait_ms": millis(wait), "limit_events": usage.memory_limit_events(),
            "oom_kills": usage.memory_oom_kills(), "cause": kind,
            "leaf_gone_after_ms": millis(gone), "leaf_removed": true
        }));
    }

    /// 32 MiB touched under a 128 MiB budget is measured without failure.
    pub fn memory_within_budget_measured(s: &Scenario) {
        delegate_memory(s);
        let requested = 128 * MIB + 100;
        let budget = budget(60).with_memory_bytes(requested).unwrap();
        let mut worker =
            PythonWorker::launch(&config(s, budget)).unwrap_or_else(|error| panic!("{error:?}"));
        let applied = worker
            .applied_tree_budget()
            .unwrap()
            .memory_bytes()
            .unwrap();
        assert_eq!(applied, requested / page() * page());
        let leaves = s.leaves();
        assert_eq!(leaves.len(), 1);
        let max = std::fs::read_to_string(leaves[0].join("memory.max")).unwrap();
        assert_eq!(max.trim().parse::<u64>().unwrap(), applied);
        worker
            .send(&json!({"op": "alloc", "n": 1, "mib": 32, "wait": true}))
            .unwrap();
        assert_ne!(worker.health(), HealthState::Unavailable);
        let usage = worker.tree_usage().unwrap();
        let peak = usage.memory_peak().expect("memory.peak (Linux 5.19+)");
        assert!((32 * MIB..=applied).contains(&peak), "peak {peak}");
        assert_eq!(usage.memory_limit_events(), Some(0));
        let current = usage.memory_current().unwrap();
        let start = Instant::now();
        let report = worker.shutdown();
        let wait = start.elapsed();
        assert_eq!(report.tree.unwrap().state, TreeCleanupState::Removed);
        assert!(s.leaves().is_empty());
        evidence(json!({
            "case": "memory_within_budget_measured", "budget_s": 60,
            "requested_bytes": requested, "applied_bytes": applied, "touched_mib": 32,
            "current_bytes": current, "peak_bytes": peak,
            "cpu_ms": millis(usage.cpu_time()), "shutdown_ms": millis(wait),
            "cleanup": "Removed", "leaf_removed": true
        }));
    }

    /// Cleanup cost of a large tree (4 x 256 MiB): removed within the reserve,
    /// or deferred with the leaf gone within 2 s.
    pub fn large_tree_cleanup_measured(s: &Scenario) {
        delegate_memory(s);
        let budget = budget(60).with_memory_bytes(1536 * MIB).unwrap();
        let mut worker =
            PythonWorker::launch(&config(s, budget)).unwrap_or_else(|error| panic!("{error:?}"));
        worker
            .send(&json!({"op": "alloc", "n": 4, "mib": 256, "wait": true}))
            .unwrap();
        assert_ne!(worker.health(), HealthState::Unavailable);
        let before = worker.tree_usage().unwrap();
        let start = Instant::now();
        let report = worker.shutdown();
        let reported = start.elapsed();
        let tree = report.tree.unwrap();
        assert!(
            matches!(
                tree.state,
                TreeCleanupState::Removed | TreeCleanupState::Deferred
            ),
            "{tree:?}"
        );
        s.await_no_leaves(2 * SECOND);
        let removed = start.elapsed();
        for pid in s.pids() {
            await_dead(pid);
        }
        evidence(json!({
            "case": "large_tree_cleanup_measured", "budget_s": 60, "memory_mib": 1536,
            "touched_mib": [256, 256, 256, 256], "current_bytes": before.memory_current(),
            "reserve_ms": millis(RESERVE), "report_ms": millis(reported),
            "cleanup": format!("{:?}", tree.state), "shutdown_to_removal_ms": millis(removed),
            "leaf_removed": true
        }));
    }
}
