//! Validated worker I/O and deadline configuration.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::{ResourceLimits, TreeBudget, WorkerError};

/// Immutable wire/storage limits. Line sizes include the terminating newline.
/// One request is outstanding at a time; there is no outbound request queue.
///
/// ```compile_fail
/// use neuradix_python::IoLimits;
/// let mut limits = IoLimits::default();
/// limits.incoming_bytes = usize::MAX;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct IoLimits {
    incoming_bytes: usize,
    outgoing_bytes: usize,
    queued_bytes: usize,
    queued_messages: usize,
}
impl IoLimits {
    /// Validate line limits (64 bytes..=1 MiB), receive storage (one incoming
    /// line..=4 MiB) and complete queued messages (1..=128).
    pub fn new(
        incoming_bytes: usize,
        outgoing_bytes: usize,
        queued_bytes: usize,
        queued_messages: usize,
    ) -> Result<Self, WorkerError> {
        if !(64..=1_048_576).contains(&incoming_bytes)
            || !(64..=1_048_576).contains(&outgoing_bytes)
            || !(incoming_bytes..=4_194_304).contains(&queued_bytes)
            || !(1..=128).contains(&queued_messages)
        {
            return Err(WorkerError::InvalidConfig("invalid line or queue limits"));
        }
        Ok(Self {
            incoming_bytes,
            outgoing_bytes,
            queued_bytes,
            queued_messages,
        })
    }
    /// Maximum incoming JSON line bytes, including newline.
    pub fn incoming_bytes(self) -> usize {
        self.incoming_bytes
    }
    /// Maximum outgoing JSON line bytes, including newline.
    pub fn outgoing_bytes(self) -> usize {
        self.outgoing_bytes
    }
    /// Maximum receive storage, including complete lines and the partial line.
    pub fn queued_bytes(self) -> usize {
        self.queued_bytes
    }
    /// Maximum complete lines waiting in receive storage.
    pub fn queued_messages(self) -> usize {
        self.queued_messages
    }
    /// Exactly one synchronous request; concurrent access requires exclusive ownership.
    pub fn outstanding_requests(self) -> usize {
        1
    }
}
impl Default for IoLimits {
    fn default() -> Self {
        Self::new(65_536, 65_536, 262_144, 16).expect("valid defaults")
    }
}

/// Total operation timeouts and cleanup reserve, all immutable and validated.
#[derive(Debug, Clone, Copy)]
pub struct Timeouts {
    handshake: Duration,
    request: Duration,
    shutdown: Duration,
    cleanup: Duration,
}
impl Timeouts {
    /// Each total must be greater than the nonzero cleanup reserve and at most
    /// 60 seconds. Cleanup is at most one second. No timeout restarts mid-operation.
    pub fn new(
        handshake: Duration,
        request: Duration,
        shutdown: Duration,
        cleanup: Duration,
    ) -> Result<Self, WorkerError> {
        if cleanup.is_zero()
            || cleanup > Duration::from_secs(1)
            || [handshake, request, shutdown]
                .into_iter()
                .any(|t| t <= cleanup || t > Duration::from_secs(60))
        {
            return Err(WorkerError::InvalidConfig(
                "invalid total timeout or cleanup reserve",
            ));
        }
        Ok(Self {
            handshake,
            request,
            shutdown,
            cleanup,
        })
    }
    /// Total launch/handshake operation budget, including cleanup.
    pub fn handshake(self) -> Duration {
        self.handshake
    }
    /// Total request operation budget, including serialization and cleanup.
    pub fn request(self) -> Duration {
        self.request
    }
    /// Total explicit graceful-shutdown budget, including cleanup.
    pub fn shutdown(self) -> Duration {
        self.shutdown
    }
    /// Reserved cleanup budget; also the entire Drop budget.
    pub fn cleanup(self) -> Duration {
        self.cleanup
    }
}
impl Default for Timeouts {
    fn default() -> Self {
        Self::new(
            Duration::from_secs(10),
            Duration::from_secs(10),
            Duration::from_millis(500),
            Duration::from_millis(50),
        )
        .expect("valid defaults")
    }
}

/// Immutable responsiveness policy, measured only by the supervisor's Instant.
/// Cleanup uses the separate Timeouts reserve. Neither interval nor response
/// budget can be zero or greater than 60 seconds.
///
/// ```compile_fail
/// use neuradix_python::HeartbeatPolicy;
/// let mut policy = HeartbeatPolicy::default();
/// policy.interval = std::time::Duration::ZERO;
/// ```
#[derive(Debug, Clone, Copy)]
pub struct HeartbeatPolicy {
    interval: Duration,
    response: Duration,
}
impl HeartbeatPolicy {
    /// Set the interval after a confirmation (or initial handshake) and the
    /// response-processing budget after that due time. Equality expires.
    pub fn new(interval: Duration, response: Duration) -> Result<Self, WorkerError> {
        if [interval, response]
            .into_iter()
            .any(|value| value < Duration::from_millis(1) || value > Duration::from_secs(60))
        {
            return Err(WorkerError::InvalidConfig(
                "heartbeat durations must be 1ms..=60s",
            ));
        }
        Ok(Self { interval, response })
    }
    /// Time from the last confirmation (or handshake) until a probe is due.
    pub fn interval(self) -> Duration {
        self.interval
    }
    /// I/O budget from due time; cleanup reserve is additional.
    pub fn response(self) -> Duration {
        self.response
    }
}
impl Default for HeartbeatPolicy {
    fn default() -> Self {
        Self::new(Duration::from_secs(5), Duration::from_secs(1)).expect("valid defaults")
    }
}

/// Launch configuration. Operational invariants can only be changed through
/// validated value types. Launch arguments and the executable are trusted input.
#[derive(Debug, Clone)]
pub struct WorkerConfig {
    pub(crate) interpreter: PathBuf,
    pub(crate) script: PathBuf,
    pub(crate) args: Vec<String>,
    pub(crate) python_path: Vec<PathBuf>,
    pub(crate) config: Value,
    pub(crate) skip_inputs: bool,
    pub(crate) limits: IoLimits,
    pub(crate) timeouts: Timeouts,
    pub(crate) heartbeat: HeartbeatPolicy,
    pub(crate) resource_launcher: Option<PathBuf>,
    pub(crate) resources: ResourceLimits,
    pub(crate) tree: Option<(PathBuf, TreeBudget)>,
}
impl WorkerConfig {
    /// Configure an interpreter and script with bounded defaults.
    pub fn new(interpreter: impl Into<PathBuf>, script: impl Into<PathBuf>) -> Self {
        Self {
            interpreter: interpreter.into(),
            script: script.into(),
            args: Vec::new(),
            python_path: Vec::new(),
            config: Value::Null,
            skip_inputs: true,
            limits: IoLimits::default(),
            timeouts: Timeouts::default(),
            heartbeat: HeartbeatPolicy::default(),
            resource_launcher: None,
            resources: ResourceLimits::default(),
            tree: None,
        }
    }
    /// Set trusted structured startup configuration; launch bounds its encoding.
    pub fn with_config(mut self, config: Value) -> Self {
        self.config = config;
        self
    }
    /// Add a Python import directory.
    pub fn with_python_path(mut self, dir: impl Into<PathBuf>) -> Self {
        self.python_path.push(dir.into());
        self
    }
    /// Add a trusted script argument.
    pub fn with_arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }
    /// Set the declared input-skip policy.
    pub fn with_skip_inputs(mut self, skip: bool) -> Self {
        self.skip_inputs = skip;
        self
    }
    /// Install validated immutable I/O limits.
    pub fn with_limits(mut self, limits: IoLimits) -> Self {
        self.limits = limits;
        self
    }
    /// Install validated immutable total timeouts.
    pub fn with_timeouts(mut self, timeouts: Timeouts) -> Self {
        self.timeouts = timeouts;
        self
    }
    /// Install a validated responsiveness policy. Poll even when no inputs arrive.
    pub fn with_heartbeat(mut self, heartbeat: HeartbeatPolicy) -> Self {
        self.heartbeat = heartbeat;
        self
    }
    /// Select the installed trusted neuradix-python-launcher by absolute path.
    /// The operator must protect this executable and its parent directories.
    /// Launch fails explicitly if this required boundary is not configured.
    pub fn with_resource_launcher(mut self, path: impl Into<PathBuf>) -> Result<Self, WorkerError> {
        let path = path.into();
        if !path.is_absolute() {
            return Err(WorkerError::InvalidConfig(
                "resource launcher path must be absolute",
            ));
        }
        self.resource_launcher = Some(path);
        Ok(self)
    }
    /// Install validated per-process limits, applied before interpreter execution.
    pub fn with_resources(mut self, resources: ResourceLimits) -> Self {
        self.resources = resources;
        self
    }
    /// Requested immutable resource policy, before platform page rounding.
    pub fn resources(&self) -> ResourceLimits {
        self.resources
    }
    /// Bound each launch's whole process tree with `budget`, in a fresh cgroup
    /// v2 leaf created under `cgroup_parent` (Linux only).
    ///
    /// `cgroup_parent` must be an absolute path to a trusted cgroup v2
    /// directory that the operator delegated to the supervisor's user: it may
    /// create directories there and its `cgroup.procs` and the common ancestor
    /// it shares with the supervisor's own cgroup allow the move. For a memory
    /// budget the operator also enables the memory controller in its
    /// `cgroup.subtree_control`. Place the supervisor itself outside this
    /// directory, and set any hard ceilings (`pids.max`, `memory.max`,
    /// `cgroup.max.descendants`) on it or above, where workers cannot change
    /// them. The parent and budget are set together. A launch that the host
    /// cannot apply them to is refused with [`WorkerError::TreeSetup`]; under
    /// [`crate::WorkerSupervisor`] a refused replacement is charged to the
    /// restart budget before it is attempted, while the initial start and a
    /// direct [`crate::PythonWorker::launch`] return the error.
    pub fn with_tree_budget(
        mut self,
        cgroup_parent: impl Into<PathBuf>,
        budget: TreeBudget,
    ) -> Result<Self, WorkerError> {
        let parent = cgroup_parent.into();
        if !parent.is_absolute() {
            return Err(WorkerError::InvalidConfig(
                "tree budget cgroup parent must be absolute",
            ));
        }
        self.tree = Some((parent, budget));
        Ok(self)
    }
    /// Requested tree budget, before page rounding; `None` when not configured.
    pub fn tree_budget(&self) -> Option<TreeBudget> {
        self.tree.as_ref().map(|(_, budget)| *budget)
    }
    /// Configured delegated cgroup v2 parent for tree leaves.
    pub fn cgroup_parent(&self) -> Option<&Path> {
        self.tree.as_ref().map(|(parent, _)| parent.as_path())
    }
    /// Configured immutable responsiveness policy.
    pub fn heartbeat(&self) -> HeartbeatPolicy {
        self.heartbeat
    }
    /// Validate a new total request timeout. This builder now returns a Result.
    pub fn with_request_timeout(mut self, timeout: Duration) -> Result<Self, WorkerError> {
        self.timeouts = Timeouts::new(
            self.timeouts.handshake,
            timeout,
            self.timeouts.shutdown,
            self.timeouts.cleanup,
        )?;
        Ok(self)
    }
    /// Configured immutable I/O limits.
    pub fn limits(&self) -> IoLimits {
        self.limits
    }
    /// Configured immutable operation budgets.
    pub fn timeouts(&self) -> Timeouts {
        self.timeouts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_storage_and_deadline_configurations_are_rejected() {
        for (incoming, outgoing, bytes, messages) in [
            (0, 64, 64, 1),
            (64, usize::MAX, 64, 1),
            (128, 64, 127, 1),
            (64, 64, usize::MAX, 1),
            (64, 64, 64, 0),
            (64, 64, 64, 129),
        ] {
            assert!(IoLimits::new(incoming, outgoing, bytes, messages).is_err());
        }
        let total = Duration::from_millis(100);
        for reserve in [Duration::ZERO, total, Duration::from_secs(2)] {
            assert!(Timeouts::new(total, total, total, reserve).is_err());
        }
        assert!(
            WorkerConfig::new("python3", "worker.py")
                .with_request_timeout(Duration::ZERO)
                .is_err()
        );
        assert_eq!(IoLimits::default().outstanding_requests(), 1);
    }
}
