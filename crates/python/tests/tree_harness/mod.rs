//! Shared harness for the WP-A05 tree-budget scenarios (`tests/tree.rs`,
//! `tests/tree_memory.rs`).
//!
//! Every scenario runs in a fresh copy of its test binary, started with
//! `--exact <name>` (and `--ignored` for delegated scenarios) and
//! `NRX_TREE_CASE`, under a 10-second external timeout. There is no
//! always-passing child entry: the child runs the same test function, which
//! runs the scenario because the variable names it.
//!
//! A delegated scenario gets a private sub-parent
//! `S = $NEURADIX_TEST_CGROUP_PARENT/t-<pid>-<case>`. Its prerequisites are
//! checked first and a missing one fails with a message naming WP-A01; nothing
//! is skipped. Afterwards the harness reports anything left in S, kills it
//! with `S/cgroup.kill`, removes S and fails if anything was left.
//! Scenarios are serialised so CPU-heavy cases do not perturb each other.
#![allow(dead_code)]

use neuradix_python::{HeartbeatPolicy, IoLimits, Timeouts, TreeBudget, WorkerConfig, WorkerError};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

pub const TOTAL: Duration = Duration::from_millis(300);
pub const RESERVE: Duration = Duration::from_millis(100);
pub const TOLERANCE: Duration = Duration::from_millis(400);
const EXTERNAL: Duration = Duration::from_secs(10);
const CASE: &str = "NRX_TREE_CASE";
const SUB: &str = "NRX_TREE_SUB";
const STATE: &str = "NRX_TREE_STATE";
const PARENT: &str = "NEURADIX_TEST_CGROUP_PARENT";
const WP_A01: &str = "docs/implementation/WP-A01-Tool-Prerequisites.md";
static SERIAL: Mutex<()> = Mutex::new(());

/// What one scenario process works with.
pub struct Scenario {
    /// Private directory for the fixture's `starts` and `pids` records.
    pub state: PathBuf,
    sub: Option<PathBuf>,
}
impl Scenario {
    /// The private delegated sub-parent S.
    pub fn sub(&self) -> &Path {
        self.sub.as_deref().expect("a delegated scenario")
    }
    /// The tree fixture with bounded timeouts and a 30 s heartbeat, so only
    /// the scenario's own operations probe the worker.
    pub fn config(&self, mode: &str) -> WorkerConfig {
        WorkerConfig::new(
            "python3",
            format!("{}/tests/workers/tree.py", env!("CARGO_MANIFEST_DIR")),
        )
        .with_resource_launcher(env!("CARGO_BIN_EXE_neuradix-python-launcher"))
        .unwrap()
        .with_arg(mode)
        .with_arg(self.state.to_string_lossy())
        .with_timeouts(Timeouts::new(Duration::from_secs(5), TOTAL, TOTAL, RESERVE).unwrap())
        .with_heartbeat(
            HeartbeatPolicy::new(Duration::from_secs(30), Duration::from_secs(30)).unwrap(),
        )
    }
    /// The tree fixture with `budget` in a fresh leaf under S.
    pub fn tree(&self, mode: &str, budget: TreeBudget) -> WorkerConfig {
        self.config(mode)
            .with_tree_budget(self.sub(), budget)
            .unwrap()
    }
    /// The bounded.rs stdio adversary, with its limits, under a tree budget.
    pub fn adversary(&self, mode: &str, budget: TreeBudget) -> WorkerConfig {
        WorkerConfig::new(
            "python3",
            format!("{}/tests/workers/adversary.py", env!("CARGO_MANIFEST_DIR")),
        )
        .with_resource_launcher(env!("CARGO_BIN_EXE_neuradix-python-launcher"))
        .unwrap()
        .with_arg(mode)
        .with_limits(IoLimits::new(256, 1_048_576, 1024, 4).unwrap())
        .with_timeouts(Timeouts::new(Duration::from_secs(5), TOTAL, TOTAL, RESERVE).unwrap())
        .with_tree_budget(self.sub(), budget)
        .unwrap()
    }
    /// Python starts recorded by the fixture.
    pub fn starts(&self) -> usize {
        std::fs::read_to_string(self.state.join("starts")).map_or(0, |text| text.lines().count())
    }
    /// Every descendant PID the fixture recorded.
    pub fn pids(&self) -> Vec<u32> {
        std::fs::read_to_string(self.state.join("pids"))
            .map(|text| text.lines().map(|line| line.parse().unwrap()).collect())
            .unwrap_or_default()
    }
    /// Cgroup directories below S (the live leaves).
    pub fn leaves(&self) -> Vec<PathBuf> {
        subdirectories(self.sub())
    }
    /// Wait until S holds no leaf, at most `within`; returns the wait.
    pub fn await_no_leaves(&self, within: Duration) -> Duration {
        let start = Instant::now();
        loop {
            let leaves = self.leaves();
            if leaves.is_empty() {
                return start.elapsed();
            }
            assert!(
                start.elapsed() < within,
                "leaves still present after {within:?}: {leaves:?}"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

/// Run `case` as described in the module documentation.
pub fn run(case: &str, delegated: bool, scenario: fn(&Scenario)) {
    match std::env::var(CASE) {
        Ok(current) if current == case => {
            let state = PathBuf::from(std::env::var_os(STATE).expect("scenario state"));
            let sub = std::env::var_os(SUB).map(PathBuf::from);
            assert_eq!(sub.is_some(), delegated);
            scenario(&Scenario { state, sub });
            return;
        }
        Ok(other) => panic!("scenario {other} re-ran {case}"),
        Err(_) => {}
    }
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let state = std::env::temp_dir().join(format!("neuradix-tree-{}-{case}", std::process::id()));
    let _ = std::fs::remove_dir_all(&state);
    std::fs::create_dir_all(&state).unwrap();
    let sub = delegated.then(|| prepare(case));
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", case, "--nocapture"]);
    if delegated {
        command.arg("--ignored");
    }
    command
        .env(CASE, case)
        .env(STATE, &state)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    if let Some(sub) = &sub {
        command.env(SUB, sub);
    }
    let mut child = command.spawn().unwrap();
    let end = Instant::now() + EXTERNAL;
    let outcome = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Ok(status);
        }
        if Instant::now() >= end {
            let _ = child.kill();
            let _ = child.wait();
            break Err(());
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let leftovers = sub.as_deref().map(release).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&state);
    match outcome {
        Ok(status) => assert!(status.success(), "scenario {case} failed"),
        Err(()) => panic!("external timeout in {case}; S was killed and removed"),
    }
    assert!(
        leftovers.is_empty(),
        "scenario {case} left work behind: {leftovers:?}"
    );
}

/// Check prerequisites and create S, failing (never skipping) with WP-A01.
fn prepare(case: &str) -> PathBuf {
    let parent = std::env::var_os(PARENT)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| {
            panic!("{PARENT} must name an absolute delegated cgroup v2 directory ({WP_A01})")
        });
    let fs = nix::sys::statfs::statfs(&parent)
        .unwrap_or_else(|error| panic!("{}: {error} ({WP_A01})", parent.display()));
    assert_eq!(
        fs.filesystem_type(),
        nix::sys::statfs::CGROUP2_SUPER_MAGIC,
        "{} is not on cgroup v2 ({WP_A01})",
        parent.display()
    );
    assert!(
        parent.join("cgroup.kill").exists(),
        "{} has no cgroup.kill: Linux 5.14 or later is required ({WP_A01})",
        parent.display()
    );
    let sub = parent.join(format!("t-{}-{case}", std::process::id()));
    std::fs::create_dir(&sub).unwrap_or_else(|error| {
        panic!(
            "cannot create {}: {error}; delegate {} to this user ({WP_A01})",
            sub.display(),
            parent.display()
        )
    });
    if let Err(error) = probe(&sub) {
        release(&sub);
        panic!(
            "a test process cannot be moved into {}: {error}; delegate the common ancestor's \
             cgroup.procs and run the tests inside the delegated subtree ({WP_A01})",
            sub.display()
        );
    }
    sub
}

/// Move a disposable child into S/probe and back out by killing it.
fn probe(sub: &Path) -> std::io::Result<()> {
    let probe = sub.join("probe");
    std::fs::create_dir(&probe)?;
    let mut child = Command::new("sleep").arg("5").spawn()?;
    let moved = std::fs::write(probe.join("cgroup.procs"), child.id().to_string())
        .and_then(|()| std::fs::read_to_string(format!("/proc/{}/cgroup", child.id())))
        .and_then(|text| {
            if text
                .lines()
                .any(|line| line.starts_with("0::") && line.ends_with("/probe"))
            {
                Ok(())
            } else {
                Err(std::io::Error::other("the probe child did not move"))
            }
        });
    let _ = child.kill();
    let _ = child.wait();
    moved?;
    remove(&probe);
    Ok(())
}

/// Report what is left in S, then kill it and remove S.
fn release(sub: &Path) -> Vec<String> {
    let mut left = Vec::new();
    let dirs = subdirectories(sub);
    if populated(sub) {
        let members: Vec<String> = std::iter::once(sub.to_owned())
            .chain(dirs.iter().cloned())
            .filter_map(|dir| std::fs::read_to_string(dir.join("cgroup.procs")).ok())
            .flat_map(|text| text.lines().map(str::to_owned).collect::<Vec<_>>())
            .collect();
        left.push(format!("processes {members:?}"));
    }
    left.extend(dirs.iter().map(|dir| format!("cgroup {}", dir.display())));
    let _ = std::fs::write(sub.join("cgroup.kill"), "1");
    let end = Instant::now() + Duration::from_secs(2);
    while populated(sub) && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(5));
    }
    let mut dirs = dirs;
    dirs.sort_by_key(|dir| std::cmp::Reverse(dir.components().count()));
    for dir in dirs.iter().chain(std::iter::once(&sub.to_owned())) {
        remove(dir);
    }
    if sub.exists() {
        left.push(format!("could not remove {}", sub.display()));
    }
    left
}
fn remove(dir: &Path) {
    for _ in 0..200 {
        if std::fs::remove_dir(dir).is_ok() || !dir.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn populated(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join("cgroup.events"))
        .is_ok_and(|events| events.lines().any(|line| line == "populated 1"))
}
fn subdirectories(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                found.push(entry.path());
                found.extend(subdirectories(&entry.path()));
            }
        }
    }
    found
}

/// The one evidence line of a delegated scenario, at the start of a line.
pub fn evidence(value: Value) {
    println!("\nNRX_TREE_EVIDENCE {value}");
}
pub fn cause(error: &WorkerError) -> &WorkerError {
    match error {
        WorkerError::Cleanup { cause: inner, .. } => cause(inner),
        other => other,
    }
}
/// A plain exit of the worker. The end of file on its stdout can be read a
/// few microseconds before the exit can be waited for, so either error may
/// report the same exit (as in tests/worker.rs and tests/heartbeat.rs).
pub fn exit_kind(error: &WorkerError) -> &'static str {
    match cause(error) {
        WorkerError::WorkerExited { .. } => "WorkerExited",
        WorkerError::StdoutClosed => "StdoutClosed",
        other => panic!("expected a plain exit, got {other:?}"),
    }
}
pub fn budget(cpu_seconds: u64) -> TreeBudget {
    TreeBudget::new(cpu_seconds).unwrap()
}
pub fn launch(config: &WorkerConfig) -> neuradix_python::PythonWorker {
    neuradix_python::PythonWorker::launch(config)
        .unwrap_or_else(|error| panic!("launch failed: {error:?}"))
}
pub fn launch_err(config: &WorkerConfig) -> WorkerError {
    match neuradix_python::PythonWorker::launch(config) {
        Ok(_) => panic!("launch was expected to be refused"),
        Err(error) => error,
    }
}
pub fn assert_bounded(start: Instant, total: Duration) {
    assert!(
        start.elapsed() <= total + TOLERANCE,
        "elapsed {:?}, budget {total:?}",
        start.elapsed()
    );
}
/// A process is dead once `/proc/<pid>` is gone or it is a zombie or dead
/// (bounded.rs `running`).
pub fn running(pid: u32) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    !stat
        .rsplit_once(") ")
        .is_some_and(|(_, tail)| tail.starts_with(['Z', 'X', 'x']))
}
pub fn await_dead(pid: u32) {
    let end = Instant::now() + Duration::from_secs(1);
    loop {
        if !running(pid) {
            return;
        }
        assert!(Instant::now() < end, "process {pid} survived cleanup");
        std::thread::sleep(Duration::from_millis(2));
    }
}
/// Process group and session of a live process.
pub fn group_and_session(pid: u32) -> (u32, u32) {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    let (_, tail) = stat.rsplit_once(") ").unwrap();
    let fields: Vec<&str> = tail.split_whitespace().collect();
    (fields[2].parse().unwrap(), fields[3].parse().unwrap())
}
/// Mount point of the cgroup v2 hierarchy.
pub fn cgroup_root() -> PathBuf {
    let mounts = std::fs::read_to_string("/proc/self/mountinfo").unwrap();
    mounts
        .lines()
        .find_map(|line| {
            let (left, right) = line.split_once(" - ")?;
            if right.split_whitespace().next() != Some("cgroup2") {
                return None;
            }
            left.split_whitespace().nth(4).map(PathBuf::from)
        })
        .expect("a cgroup2 mount")
}
/// This process's unified-hierarchy cgroup, relative to the mount.
pub fn own_cgroup() -> String {
    std::fs::read_to_string("/proc/self/cgroup")
        .unwrap()
        .lines()
        .find_map(|line| line.strip_prefix("0::").map(str::to_owned))
        .expect("a unified cgroup")
}
pub fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}
