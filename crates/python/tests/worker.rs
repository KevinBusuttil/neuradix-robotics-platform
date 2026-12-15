//! Integration tests for isolated Python worker supervision.
//!
//! These spawn a real `python3` process. Python is a required prerequisite:
//! a missing or failing interpreter fails each test, never silently skips.
#![cfg(all(target_os = "linux", not(target_env = "uclibc")))]

use std::process::Command;
use std::time::Duration;

use neuradix_python::{PythonWorker, WorkerConfig, WorkerError, WorkerSupervisor};
use neuradix_runtime::HealthState;
use serde_json::json;

/// Fails the calling test unless `python3 --version` runs and succeeds.
fn require_python3() {
    match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => {}
        Ok(out) => panic!(
            "python3 is required but `python3 --version` failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ),
        Err(err) => panic!("python3 is required but could not be run: {err}"),
    }
}

fn base_config() -> WorkerConfig {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let script = format!("{manifest}/tests/workers/testkit_worker.py");
    let python_dir = format!("{manifest}/../../python");
    WorkerConfig::new("python3", script)
        .with_resource_launcher(env!("CARGO_BIN_EXE_neuradix-python-launcher"))
        .unwrap()
        .with_python_path(python_dir)
        .with_config(json!({ "threshold": 12.0 }))
}

#[test]
fn round_trips_a_request_and_passes_config() {
    require_python3();
    let mut worker = PythonWorker::launch(&base_config()).expect("launch");
    assert_eq!(worker.ready_info().name, "testkit-worker");
    assert_eq!(worker.health(), HealthState::Unknown);

    let response = worker.send(&json!({ "depth": 3.0 })).expect("send");
    assert_eq!(response["echo"]["depth"], 3.0);
    assert_eq!(response["config"]["threshold"], 12.0);
    assert_eq!(worker.health(), HealthState::Healthy);

    worker.shutdown();
}

#[test]
fn python_crash_is_isolated_and_recoverable() {
    require_python3();
    let mut worker = PythonWorker::launch(&base_config()).expect("launch");

    // A hard crash inside the worker surfaces as a recoverable error, NOT a
    // crash of this (the supervising) process.
    let err = worker
        .send(&json!({ "crash": true }))
        .expect_err("worker should die");
    assert!(
        matches!(
            err,
            WorkerError::WorkerExited { .. } | WorkerError::StdoutClosed
        ),
        "got {err:?}"
    );
    assert_eq!(worker.health(), HealthState::Unavailable);

    // We are still running (this line executes) — isolation holds. A fresh
    // worker launches and works normally.
    let mut replacement = PythonWorker::launch(&base_config()).expect("relaunch");
    let response = replacement.send(&json!({ "depth": 1.0 })).expect("send");
    assert_eq!(response["echo"]["depth"], 1.0);
    replacement.shutdown();
}

#[test]
fn supervisor_restarts_within_budget_then_gives_up() {
    require_python3();
    let mut supervisor = WorkerSupervisor::start(base_config(), 1).expect("start");

    // Crash #1 -> a restart is available.
    let _ = supervisor.worker().unwrap().send(&json!({ "crash": true }));
    supervisor
        .ensure_alive()
        .expect("first restart within budget");
    assert_eq!(supervisor.restarts_used(), 1);
    let response = supervisor
        .worker()
        .unwrap()
        .send(&json!({ "depth": 2.0 }))
        .expect("send");
    assert_eq!(response["echo"]["depth"], 2.0);

    // Crash #2 -> budget exhausted.
    let _ = supervisor.worker().unwrap().send(&json!({ "crash": true }));
    let err = supervisor.ensure_alive().expect_err("budget exhausted");
    assert!(
        matches!(err, WorkerError::RestartBudgetExhausted { used: 1, max: 1 }),
        "got {err:?}"
    );

    supervisor.shutdown();
}

#[test]
fn a_slow_request_times_out_without_killing_the_supervisor() {
    require_python3();
    let config = base_config()
        .with_request_timeout(Duration::from_millis(200))
        .unwrap();
    let mut worker = PythonWorker::launch(&config).expect("launch");

    let err = worker
        .send(&json!({ "sleep": 1.0 }))
        .expect_err("should time out");
    assert!(matches!(err, WorkerError::Timeout), "got {err:?}");

    worker.shutdown(); // still controllable after a timeout
}
