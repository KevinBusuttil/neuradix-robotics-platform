//! Optional aggregate budget for one worker launch's whole process tree,
//! measured and enforced through its own Linux cgroup v2 leaf under a trusted,
//! operator-delegated parent directory.

use std::time::Duration;

use crate::WorkerError;

const MAX_CPU_SECONDS: u64 = 86_400;
const MIN_MEMORY_BYTES: u64 = 16 * 1024 * 1024;
const MAX_MEMORY_BYTES: u64 = 1024 * 1024 * 1024 * 1024;

/// Immutable aggregate budget for every task of one launch while it stays in
/// that launch's cgroup leaf, whatever its process group or session.
///
/// The lifetime CPU budget is mandatory. `cpu.stat` is a core cgroup v2 file,
/// so it is measurable on every supported host. The kernel has no lifetime CPU
/// limit for a cgroup: the supervisor samples it at every supervision call and,
/// while an exchange waits, about every 10 ms, and retires the worker once it
/// is reached. Overshoot is therefore the tree's CPU rate times the time to the
/// next sample, not zero. Per-process [`crate::ResourceLimits`] stay the hard
/// per-process bound.
///
/// The memory limit is optional and kernel-enforced (`memory.max`); it needs
/// the memory controller enabled for the delegated parent's children, or launch
/// is refused. Each launch gets a fresh leaf and a fresh budget, so a
/// replacement charged to the restart budget has its own allowance.
///
/// ```compile_fail
/// use neuradix_python::TreeBudget;
/// let mut budget = TreeBudget::new(10).unwrap();
/// budget.cpu_seconds = 0;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeBudget {
    cpu_seconds: u64,
    memory_bytes: Option<u64>,
}
impl TreeBudget {
    /// Lifetime CPU of the whole tree, 1..=86,400 seconds of CPU time (not
    /// elapsed time), summed over all of its processes and threads.
    pub fn new(cpu_seconds: u64) -> Result<Self, WorkerError> {
        if !(1..=MAX_CPU_SECONDS).contains(&cpu_seconds) {
            return Err(WorkerError::InvalidConfig(
                "tree CPU budget must be 1..=86400 seconds",
            ));
        }
        Ok(Self {
            cpu_seconds,
            memory_bytes: None,
        })
    }
    /// Kernel-enforced memory limit for the whole tree, 16 MiB..=1 TiB,
    /// rounded down to whole pages at launch. Reaching it makes the kernel
    /// OOM-kill the leaf as a group (`memory.oom.group`), with swap excluded
    /// (`memory.swap.max` 0).
    pub fn with_memory_bytes(mut self, bytes: u64) -> Result<Self, WorkerError> {
        if !(MIN_MEMORY_BYTES..=MAX_MEMORY_BYTES).contains(&bytes) {
            return Err(WorkerError::InvalidConfig(
                "tree memory budget must be 16 MiB..=1 TiB",
            ));
        }
        self.memory_bytes = Some(bytes);
        Ok(self)
    }
    /// Lifetime CPU seconds for the whole tree.
    pub fn cpu_seconds(self) -> u64 {
        self.cpu_seconds
    }
    /// Memory limit in bytes, if one is requested. `None` means memory is not
    /// bounded by this budget.
    pub fn memory_bytes(self) -> Option<u64> {
        self.memory_bytes
    }
    #[cfg_attr(
        not(all(target_os = "linux", not(target_env = "uclibc"))),
        allow(dead_code)
    )]
    pub(crate) fn rounded(self, page: u64) -> Self {
        Self {
            memory_bytes: self.memory_bytes.map(|bytes| bytes / page * page),
            ..self
        }
    }
    pub(crate) fn cpu_time(self) -> Duration {
        Duration::from_secs(self.cpu_seconds)
    }
}

/// Setup stage that refused a configured tree budget. Launch never falls back
/// to running without the configured budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeStage {
    /// The parent is not an openable cgroup v2 directory.
    Filesystem,
    /// The memory controller is not enabled for the parent's children.
    Controllers,
    /// Creating, opening or locking a fresh `domain` leaf.
    Creation,
    /// Writing or reading back a leaf limit, or resolving the page size.
    Limits,
    /// The leaf has no usable `cgroup.kill` (Linux before 5.14).
    Kill,
    /// Moving the blocked launcher into the leaf.
    Attachment,
    /// Confirming after attachment that the launcher is the leaf's only member.
    Verification,
}

/// Aggregate resource whose budget retired a worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeResource {
    /// The lifetime CPU time of the leaf reached the budget.
    Cpu,
    /// The leaf's own memory limit invoked the OOM killer.
    Memory,
}

/// One sample of a leaf's kernel accounting. Memory values are `None` when the
/// leaf has no memory controller (for example on hybrid cgroup v1/v2 hosts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeUsage {
    pub(crate) cpu_time: Duration,
    pub(crate) memory_current: Option<u64>,
    pub(crate) memory_peak: Option<u64>,
    pub(crate) memory_limit_events: Option<u64>,
    pub(crate) memory_oom_kills: Option<u64>,
}
impl TreeUsage {
    /// CPU time charged to the leaf (`cpu.stat` usage_usec): every task while
    /// it was a member, including exited ones.
    pub fn cpu_time(self) -> Duration {
        self.cpu_time
    }
    /// Memory charged to the leaf now (`memory.current`): anonymous memory,
    /// page cache, tmpfs and kernel memory.
    pub fn memory_current(self) -> Option<u64> {
        self.memory_current
    }
    /// Highest memory charge seen (`memory.peak`, Linux 5.19 or later).
    pub fn memory_peak(self) -> Option<u64> {
        self.memory_peak
    }
    /// Times the leaf's own memory limit invoked the OOM killer
    /// (`memory.events.local` oom).
    pub fn memory_limit_events(self) -> Option<u64> {
        self.memory_limit_events
    }
    /// Tasks of the leaf killed by any OOM killer, including host-wide or
    /// ancestor-limit OOM (`memory.events.local` oom_kill).
    pub fn memory_oom_kills(self) -> Option<u64> {
        self.memory_oom_kills
    }
}

/// Fate of a launch's leaf at its one bounded cleanup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeCleanupState {
    /// The leaf was empty when it was removed within the cleanup deadline.
    /// This says nothing about processes that had migrated out of it.
    Removed,
    /// The leaf had not emptied, or could not be removed, in time. The bounded
    /// reaper keeps the admission slot, kills again and removes the leaf once
    /// it is empty.
    Deferred,
    /// The supervisor process was found inside the leaf (moved there by a
    /// same-user process), or could not read its own cgroup to rule that out,
    /// so `cgroup.kill` was not written. The reaper kills and removes the leaf
    /// once the supervisor is known to be outside; the admission slot is held
    /// until then.
    SupervisorInside,
    /// The leaf was removed or replaced by someone else. Nothing further is
    /// written to that name.
    Lost,
    /// The reaper could not take the leaf; its admission slot stays withheld.
    ReaperUnavailable,
}

/// Leaf cleanup outcome carried by [`crate::CleanupReport`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeCleanup {
    /// What happened to the leaf.
    pub state: TreeCleanupState,
    /// OS error from writing `cgroup.kill`, independent of `state`.
    pub kill_error: Option<i32>,
    /// CPU time of the leaf at report time; final when `Removed`.
    pub cpu_time: Option<Duration>,
    /// Memory peak of the leaf at report time, where the host reports it.
    pub memory_peak: Option<u64>,
}

#[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
pub(crate) use linux::{Leaf, Removal};

#[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
mod linux {
    use std::fs::File;
    use std::io::{self, Read, Write};
    use std::os::fd::OwnedFd;
    use std::os::unix::fs::{FileExt, MetadataExt};
    use std::path::Path;
    use std::sync::LazyLock;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    use nix::errno::Errno;
    use nix::fcntl::{AtFlags, Flock, FlockArg, OFlag, open, openat};
    use nix::sys::stat::{Mode, fstatat, mkdirat};
    use nix::sys::statfs::{CGROUP2_SUPER_MAGIC, fstatfs};
    use nix::unistd::{SysconfVar, UnlinkatFlags, sysconf, unlinkat};

    use super::{TreeBudget, TreeStage, TreeUsage};
    use crate::WorkerError;

    /// Bound on any cgroup interface or procfs file read here.
    const READ_LIMIT: usize = 4096;
    /// Fresh leaf names tried before refusing with EEXIST.
    pub(super) const NAME_ATTEMPTS: u64 = 16;
    pub(super) static NEXT_LEAF: AtomicU64 = AtomicU64::new(0);
    /// `<pid>-<start time in clock ticks>`: unique for the boot even after PID
    /// reuse, without trusting any PID's liveness.
    static INSTANCE: LazyLock<String> = LazyLock::new(|| {
        let start = std::fs::read_to_string("/proc/self/stat")
            .ok()
            .and_then(|stat| {
                let (_, tail) = stat.rsplit_once(") ")?;
                // Field 22 (starttime) is the 20th field after the command.
                tail.split_whitespace().nth(19).map(str::to_owned)
            })
            .unwrap_or_else(|| "0".into());
        format!("{}-{start}", std::process::id())
    });
    pub(super) fn leaf_name(counter: u64) -> String {
        format!("nrx-{}-{counter}", *INSTANCE)
    }

    fn stage(stage: TreeStage, error: impl Into<io::Error>) -> WorkerError {
        WorkerError::TreeSetup {
            stage,
            errno: error.into().raw_os_error(),
        }
    }
    fn refused(stage: TreeStage) -> WorkerError {
        WorkerError::TreeSetup { stage, errno: None }
    }
    fn open_in(dir: &File, name: &str, flags: OFlag) -> io::Result<File> {
        let fd: OwnedFd = openat(dir, name, flags | OFlag::O_CLOEXEC, Mode::empty())?;
        Ok(File::from(fd))
    }
    fn read_in(dir: &File, name: &str) -> io::Result<String> {
        let mut bytes = Vec::with_capacity(256);
        open_in(dir, name, OFlag::O_RDONLY)?
            .take(READ_LIMIT as u64)
            .read_to_end(&mut bytes)?;
        String::from_utf8(bytes).map_err(|_| io::ErrorKind::InvalidData.into())
    }
    /// A fresh value from a kept interface descriptor; ENODEV once the leaf is
    /// gone, so a replaced leaf is never read as this one.
    fn pread(file: &File) -> io::Result<String> {
        let mut bytes = [0u8; READ_LIMIT];
        let n = file.read_at(&mut bytes, 0)?;
        String::from_utf8(bytes[..n].to_vec()).map_err(|_| io::ErrorKind::InvalidData.into())
    }
    fn write_in(dir: &File, name: &str, value: &str) -> io::Result<()> {
        open_in(dir, name, OFlag::O_WRONLY)?.write_all(value.as_bytes())
    }
    /// The value of `key` in `key value` lines (cpu.stat, *.events*).
    pub(crate) fn keyed(text: &str, key: &str) -> Option<u64> {
        text.lines().find_map(|line| {
            let (name, value) = line.split_once(' ')?;
            if name == key {
                value.trim().parse().ok()
            } else {
                None
            }
        })
    }
    /// The unified-hierarchy (`0::`) path in /proc/<pid>/cgroup.
    pub(crate) fn unified(text: &str) -> Option<&str> {
        text.lines().find_map(|line| line.strip_prefix("0::"))
    }
    /// Whether `own` is the leaf path `leaf` or a cgroup below it.
    pub(crate) fn within(own: &str, leaf: &str) -> bool {
        own == leaf
            || own
                .strip_prefix(leaf)
                .is_some_and(|rest| rest.starts_with('/'))
    }
    pub(super) fn open_kill(dir: &File) -> Result<File, WorkerError> {
        open_in(dir, "cgroup.kill", OFlag::O_WRONLY).map_err(|error| stage(TreeStage::Kill, error))
    }
    fn page_size() -> Result<u64, WorkerError> {
        sysconf(SysconfVar::PAGE_SIZE)
            .map_err(|error| stage(TreeStage::Limits, error))?
            .and_then(|value| u64::try_from(value).ok())
            .filter(|value| *value > 0)
            .ok_or(refused(TreeStage::Limits))
    }

    /// Outcome of one removal attempt.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum Removal {
        /// This leaf's directory was removed.
        Removed,
        /// It still has members or sub-cgroups, or removal failed; retry later.
        Busy,
        /// The name is gone or names another directory; never touch it again.
        Lost,
    }

    /// One launch's leaf. It is addressed only through descriptors held since
    /// creation, so a removed and recreated directory of the same name is
    /// never read, killed or adopted as this one. An exclusive flock on the
    /// leaf directory marks it live for operator tooling.
    pub(crate) struct Leaf {
        parent: File,
        name: String,
        dir: Flock<File>,
        cpu_stat: File,
        events: File,
        kill: File,
        inode: u64,
        budget: TreeBudget,
        memory: bool,
        /// Unified-hierarchy path recorded by verification, for the self-guard.
        cgroup: Option<String>,
    }
    impl Leaf {
        /// Create, lock and configure a fresh leaf under a trusted parent.
        pub fn create(parent: &Path, budget: TreeBudget) -> Result<Self, WorkerError> {
            let page = page_size()?;
            let parent: OwnedFd = open(
                parent,
                OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|error| stage(TreeStage::Filesystem, error))?;
            let parent = File::from(parent);
            // O_DIRECTORY matters: files inside cgroup2 report the same magic.
            let fs = fstatfs(&parent).map_err(|error| stage(TreeStage::Filesystem, error))?;
            if fs.filesystem_type() != CGROUP2_SUPER_MAGIC {
                return Err(refused(TreeStage::Filesystem));
            }
            if budget.memory_bytes().is_some() {
                // Controllers are never inferred from file presence.
                let enabled = read_in(&parent, "cgroup.subtree_control")
                    .map_err(|error| stage(TreeStage::Controllers, error))?;
                if !enabled.split_whitespace().any(|token| token == "memory") {
                    return Err(refused(TreeStage::Controllers));
                }
            }
            let mut attempts = 0;
            let name = loop {
                let name = leaf_name(NEXT_LEAF.fetch_add(1, Ordering::Relaxed));
                match mkdirat(&parent, name.as_str(), Mode::from_bits_truncate(0o755)) {
                    Ok(()) => break name,
                    // Never adopt an existing directory: it may hold stale
                    // processes or another owner's limits.
                    Err(Errno::EEXIST) if attempts + 1 < NAME_ATTEMPTS => attempts += 1,
                    Err(error) => return Err(stage(TreeStage::Creation, error)),
                }
            };
            // Identify the directory made here before anything else touches
            // it. If that fails, it is left alone: it cannot be told apart.
            let created =
                inode_at(&parent, &name).map_err(|error| stage(TreeStage::Creation, error))?;
            match Self::open(parent, name, created, budget.rounded(page)) {
                Ok(leaf) => Ok(leaf),
                Err((parent, name, error)) => {
                    // Still empty: no process was ever attached.
                    discard(&parent, &name, created);
                    Err(error)
                }
            }
        }
        #[allow(clippy::result_large_err)]
        pub(super) fn open(
            parent: File,
            name: String,
            created: u64,
            budget: TreeBudget,
        ) -> Result<Self, (File, String, WorkerError)> {
            let dir = match open_in(&parent, &name, OFlag::O_RDONLY | OFlag::O_DIRECTORY) {
                Ok(dir) => dir,
                Err(error) => return Err((parent, name, stage(TreeStage::Creation, error))),
            };
            let dir = match Flock::lock(dir, FlockArg::LockExclusiveNonblock) {
                Ok(dir) => dir,
                Err((_, error)) => return Err((parent, name, stage(TreeStage::Creation, error))),
            };
            let opened = (|| {
                let inode = dir
                    .metadata()
                    .map_err(|error| stage(TreeStage::Creation, error))?
                    .ino();
                // The name may have been replaced since it was made.
                if inode != created {
                    return Err(refused(TreeStage::Creation));
                }
                // A threaded parent yields a "domain invalid" child whose kill
                // and attachment fail; refuse it here.
                let kind = read_in(&dir, "cgroup.type")
                    .map_err(|error| stage(TreeStage::Creation, error))?;
                if kind.trim() != "domain" {
                    return Err(refused(TreeStage::Creation));
                }
                let kill = open_kill(&dir)?;
                let cpu_stat = open_in(&dir, "cpu.stat", OFlag::O_RDONLY)
                    .map_err(|error| stage(TreeStage::Creation, error))?;
                let events = open_in(&dir, "cgroup.events", OFlag::O_RDONLY)
                    .map_err(|error| stage(TreeStage::Creation, error))?;
                let controllers = read_in(&dir, "cgroup.controllers")
                    .map_err(|error| stage(TreeStage::Creation, error))?;
                let memory = controllers
                    .split_whitespace()
                    .any(|token| token == "memory");
                Ok((inode, kill, cpu_stat, events, memory))
            })();
            let (inode, kill, cpu_stat, events, memory) = match opened {
                Ok(opened) => opened,
                Err(error) => return Err((parent, name, error)),
            };
            let leaf = Self {
                parent,
                name,
                dir,
                cpu_stat,
                events,
                kill,
                inode,
                budget,
                memory,
                cgroup: None,
            };
            match leaf.configure() {
                Ok(()) => Ok(leaf),
                Err(error) => {
                    let Self { parent, name, .. } = leaf;
                    Err((parent, name, error))
                }
            }
        }
        fn configure(&self) -> Result<(), WorkerError> {
            let limit = |file: &str, value: &str| -> Result<(), WorkerError> {
                write_in(&self.dir, file, value)
                    .map_err(|error| stage(TreeStage::Limits, error))?;
                let applied =
                    read_in(&self.dir, file).map_err(|error| stage(TreeStage::Limits, error))?;
                if applied.trim() != value {
                    return Err(refused(TreeStage::Limits));
                }
                Ok(())
            };
            // Ordinary workers cannot create sub-cgroups. A same-user worker
            // can reset this; the operator's parent ceiling is the real bound.
            limit("cgroup.max.descendants", "0")?;
            self.cpu()
                .map_err(|error| stage(TreeStage::Limits, error))?;
            if let Some(bytes) = self.budget.memory_bytes() {
                limit("memory.max", &bytes.to_string())?;
                // Required: without it swap would extend the budget.
                limit("memory.swap.max", "0")?;
                limit("memory.oom.group", "1")?;
                read_in(&self.dir, "memory.events.local")
                    .map_err(|error| stage(TreeStage::Limits, error))?;
            }
            Ok(())
        }
        /// Confirmed budget, memory rounded down to whole pages.
        pub fn budget(&self) -> TreeBudget {
            self.budget
        }
        /// Move the blocked launcher (one process that has not yet executed
        /// Python) into the leaf. The caller has just confirmed that `pid` is
        /// its own unreaped child, so the PID cannot have been reused.
        pub fn attach(&mut self, pid: u32) -> Result<(), WorkerError> {
            write_in(&self.dir, "cgroup.procs", &pid.to_string())
                .map_err(|error| stage(TreeStage::Attachment, error))?;
            // Writing a zombie's PID succeeds without moving it: verify.
            let members = read_in(&self.dir, "cgroup.procs")
                .map_err(|error| stage(TreeStage::Verification, error))?;
            let mut lines = members.lines();
            if lines.next() != Some(pid.to_string().as_str()) || lines.next().is_some() {
                return Err(refused(TreeStage::Verification));
            }
            let own = std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
                .map_err(|error| stage(TreeStage::Verification, error))?;
            let path = unified(&own)
                .filter(|path| path.rsplit('/').next() == Some(self.name.as_str()))
                .ok_or(refused(TreeStage::Verification))?;
            self.cgroup = Some(path.to_owned());
            Ok(())
        }
        /// CPU time charged to the leaf so far.
        pub fn cpu(&self) -> io::Result<Duration> {
            keyed(&pread(&self.cpu_stat)?, "usage_usec")
                .map(Duration::from_micros)
                .ok_or_else(|| io::ErrorKind::InvalidData.into())
        }
        /// One accounting sample; memory values only where measured.
        pub fn usage(&self) -> io::Result<TreeUsage> {
            let cpu_time = self.cpu()?;
            if !self.memory {
                return Ok(TreeUsage {
                    cpu_time,
                    memory_current: None,
                    memory_peak: None,
                    memory_limit_events: None,
                    memory_oom_kills: None,
                });
            }
            let value = |name: &str| -> io::Result<Option<u64>> {
                match read_in(&self.dir, name) {
                    Ok(text) => Ok(text.trim().parse().ok()),
                    // memory.peak needs Linux 5.19 or later.
                    Err(error)
                        if error.kind() == io::ErrorKind::NotFound && name == "memory.peak" =>
                    {
                        Ok(None)
                    }
                    Err(error) => Err(error),
                }
            };
            let events = read_in(&self.dir, "memory.events.local")?;
            Ok(TreeUsage {
                cpu_time,
                memory_current: value("memory.current")?,
                memory_peak: value("memory.peak")?,
                memory_limit_events: keyed(&events, "oom"),
                memory_oom_kills: keyed(&events, "oom_kill"),
            })
        }
        /// Whether the calling (supervisor) process may be in this leaf or
        /// below. Fails safe: once the leaf is verified, a `/proc/self/cgroup`
        /// that cannot be read, or that has no unified entry, counts as
        /// inside, so no kill is ever written without knowing. False before
        /// verification: no untrusted code has run until then.
        pub fn holds_supervisor(&self) -> bool {
            let Some(leaf) = self.cgroup.as_deref() else {
                return false;
            };
            match std::fs::read_to_string("/proc/self/cgroup") {
                Ok(text) => unified(&text).is_none_or(|own| within(own, leaf)),
                Err(_) => true,
            }
        }
        /// SIGKILL every task in the leaf and below, whatever its process group
        /// or session. No PID is involved, so none can have been reused. The
        /// caller checks [`Self::holds_supervisor`] first.
        pub fn kill(&self) -> Result<(), i32> {
            match self.kill.write_at(b"1", 0) {
                Ok(1) => Ok(()),
                Ok(_) => Err(Errno::EIO as i32),
                Err(error) => Err(error.raw_os_error().unwrap_or(Errno::EIO as i32)),
            }
        }
        /// Whether tasks remain. Unreaped zombies do not count.
        pub fn populated(&self) -> io::Result<bool> {
            keyed(&pread(&self.events)?, "populated")
                .map(|value| value != 0)
                .ok_or_else(|| io::ErrorKind::InvalidData.into())
        }
        /// Remove the leaf only while its name still refers to this directory.
        /// Sub-cgroups are not removed recursively (they make this Busy).
        pub fn remove(&self) -> Removal {
            match inode_at(&self.parent, &self.name) {
                Ok(inode) if inode == self.inode => {}
                Ok(_) | Err(Errno::ENOENT) => return Removal::Lost,
                Err(_) => return Removal::Busy,
            }
            match unlinkat(&self.parent, self.name.as_str(), UnlinkatFlags::RemoveDir) {
                Ok(()) => Removal::Removed,
                Err(Errno::ENOENT) => Removal::Lost,
                Err(_) => Removal::Busy,
            }
        }
    }
    impl std::fmt::Debug for Leaf {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("Leaf")
                .field("name", &self.name)
                .field("budget", &self.budget)
                .finish_non_exhaustive()
        }
    }
    /// The inode a name in `parent` refers to now, without following links.
    // `st_ino` is narrower than u64 on some 32-bit targets.
    #[allow(clippy::useless_conversion)]
    pub(super) fn inode_at(parent: &File, name: &str) -> Result<u64, Errno> {
        fstatat(parent, name, AtFlags::AT_SYMLINK_NOFOLLOW).map(|stat| u64::from(stat.st_ino))
    }
    /// Remove an empty directory that [`Leaf::create`] made, only while its
    /// name still refers to it: a replacement is never removed.
    pub(super) fn discard(parent: &File, name: &str, created: u64) {
        if inode_at(parent, name) == Ok(created) {
            let _ = unlinkat(parent, name, UnlinkatFlags::RemoveDir);
        }
    }
    /// Whether an error means the leaf is gone (removed or replaced).
    pub(crate) fn lost(error: &io::Error) -> bool {
        error.kind() == io::ErrorKind::NotFound
            || error.raw_os_error() == Some(Errno::ENODEV as i32)
    }
}
#[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
pub(crate) use linux::lost;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn tree_budget_bounds() {
        for cpu in [0, 86_401, u64::MAX] {
            assert!(TreeBudget::new(cpu).is_err());
        }
        assert_eq!(TreeBudget::new(1).unwrap().cpu_seconds(), 1);
        assert_eq!(TreeBudget::new(86_400).unwrap().cpu_seconds(), 86_400);
        let budget = TreeBudget::new(1).unwrap();
        assert_eq!(budget.memory_bytes(), None);
        for bytes in [0, MIN_MEMORY_BYTES - 1, MAX_MEMORY_BYTES + 1, u64::MAX] {
            assert!(budget.with_memory_bytes(bytes).is_err());
        }
        for bytes in [MIN_MEMORY_BYTES, MAX_MEMORY_BYTES] {
            assert_eq!(
                budget.with_memory_bytes(bytes).unwrap().memory_bytes(),
                Some(bytes)
            );
        }
        // Page rounding is inward and never touches the CPU budget.
        let rounded = budget
            .with_memory_bytes(MIN_MEMORY_BYTES + 4097)
            .unwrap()
            .rounded(4096);
        assert_eq!(rounded.memory_bytes(), Some(MIN_MEMORY_BYTES + 4096));
        assert_eq!(rounded.cpu_seconds(), 1);
        assert_eq!(budget.rounded(4096), budget);
    }

    #[test]
    fn worker_error_stays_small() {
        // clippy::result_large_err fires above 128 bytes; the tree outcome
        // must never push every Result<_, WorkerError> over it.
        assert!(std::mem::size_of::<WorkerError>() <= 128);
        assert!(std::mem::size_of::<crate::CleanupReport>() <= 64);
    }

    #[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
    #[test]
    fn interface_parsing_and_kill_probe() {
        use super::linux::{keyed, open_kill, unified, within};
        assert_eq!(
            keyed("usage_usec 997387\nuser_usec 1\n", "usage_usec"),
            Some(997_387)
        );
        assert_eq!(keyed("populated 0\nfrozen 0\n", "populated"), Some(0));
        assert_eq!(keyed("oom 2\noom_kill 3\n", "oom"), Some(2));
        assert_eq!(keyed("oom_kill 3\n", "oom"), None);
        let hybrid = "9:name=systemd:/\n1:cpu:/\n0::/nrx/workers/nrx-1-2-3\n";
        assert_eq!(unified(hybrid), Some("/nrx/workers/nrx-1-2-3"));
        assert_eq!(unified("4:memory:/x\n"), None);
        assert!(within("/a/leaf", "/a/leaf"));
        assert!(within("/a/leaf/sub", "/a/leaf"));
        assert!(!within("/a/leaf2", "/a/leaf"));
        assert!(!within("/a", "/a/leaf"));
        // Without cgroup.kill (Linux before 5.14), setup refuses at Kill.
        let dir = std::env::temp_dir().join(format!("neuradix-tree-kill-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let error = open_kill(&std::fs::File::open(&dir).unwrap()).unwrap_err();
        std::fs::remove_dir(&dir).unwrap();
        assert!(matches!(
            error,
            WorkerError::TreeSetup {
                stage: TreeStage::Kill,
                errno: Some(2)
            }
        ));
    }

    /// A leaf name replaced between creation and opening is neither opened as
    /// the leaf nor removed by the rollback. Plain directories suffice: the
    /// identity check comes before any cgroup file is read.
    #[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
    #[test]
    fn creation_rollback_checks_identity() {
        use super::linux::{Leaf, discard, inode_at};
        let base = std::env::temp_dir().join(format!("nrx-identity-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir(&base).unwrap();
        let parent = || std::fs::File::open(&base).unwrap();
        let budget = TreeBudget::new(1).unwrap();
        std::fs::create_dir(base.join("leaf")).unwrap();
        let created = inode_at(&parent(), "leaf").unwrap();
        // Keep the original allocated so the replacement gets another inode.
        std::fs::rename(base.join("leaf"), base.join("original")).unwrap();
        std::fs::create_dir(base.join("leaf")).unwrap();
        let replaced = inode_at(&parent(), "leaf").unwrap();
        assert_ne!(replaced, created);
        assert!(matches!(
            Leaf::open(parent(), "leaf".into(), created, budget),
            Err((
                _,
                _,
                WorkerError::TreeSetup {
                    stage: TreeStage::Creation,
                    errno: None
                }
            ))
        ));
        discard(&parent(), "leaf", created);
        assert_eq!(
            inode_at(&parent(), "leaf"),
            Ok(replaced),
            "a replacement is kept"
        );
        // The directory that was made is removed under its current name, and
        // a matching identity passes the check (then fails on cgroup.type).
        discard(&parent(), "original", created);
        assert!(!base.join("original").exists());
        assert!(matches!(
            Leaf::open(parent(), "leaf".into(), replaced, budget),
            Err((
                _,
                _,
                WorkerError::TreeSetup {
                    stage: TreeStage::Creation,
                    errno: Some(2)
                }
            ))
        ));
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// Needs NEURADIX_TEST_CGROUP_PARENT: a delegated cgroup v2 directory with
    /// this test process inside the same delegated subtree (WP-A01).
    #[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
    pub(crate) mod delegated {
        use std::path::PathBuf;
        use std::sync::Mutex;

        /// Ignored LIB tests share the process-wide leaf counter.
        pub static SERIAL: Mutex<()> = Mutex::new(());

        pub fn parent() -> PathBuf {
            let parent = std::env::var_os("NEURADIX_TEST_CGROUP_PARENT").map(PathBuf::from);
            let parent = parent.filter(|path| path.is_absolute()).expect(
                "NEURADIX_TEST_CGROUP_PARENT must name an absolute delegated cgroup v2 directory \
                 (docs/implementation/WP-A01-Tool-Prerequisites.md)",
            );
            assert!(
                parent.join("cgroup.procs").exists(),
                "{} is not a cgroup directory",
                parent.display()
            );
            parent
        }
        /// A private sub-parent, removed (after a kill) when dropped.
        pub struct SubParent(pub PathBuf);
        impl SubParent {
            pub fn new(case: &str) -> Self {
                let path = parent().join(format!("t-{}-{case}", std::process::id()));
                std::fs::create_dir(&path).expect("create a private sub-parent");
                Self(path)
            }
        }
        impl Drop for SubParent {
            fn drop(&mut self) {
                let mut dirs: Vec<PathBuf> = walk(&self.0);
                dirs.sort_by_key(|dir| std::cmp::Reverse(dir.components().count()));
                for dir in &dirs {
                    let _ = std::fs::write(dir.join("cgroup.kill"), "1");
                }
                for dir in dirs {
                    for _ in 0..200 {
                        if std::fs::remove_dir(&dir).is_ok() {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                }
            }
        }
        fn walk(dir: &std::path::Path) -> Vec<PathBuf> {
            let mut dirs = vec![dir.to_owned()];
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                        dirs.extend(walk(&entry.path()));
                    }
                }
            }
            dirs
        }
    }

    #[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
    #[test]
    #[ignore = "needs NEURADIX_TEST_CGROUP_PARENT, a delegated cgroup v2 directory (WP-A01)"]
    fn leaf_names_are_never_adopted() {
        use super::linux::{NAME_ATTEMPTS, NEXT_LEAF, leaf_name};
        use std::os::unix::fs::MetadataExt;
        use std::sync::atomic::Ordering;
        let _serial = delegated::SERIAL.lock().unwrap();
        let sub = delegated::SubParent::new("names");
        let budget = TreeBudget::new(1).unwrap();
        // Pre-create the next three names; creation must skip, not adopt.
        let next = NEXT_LEAF.load(Ordering::Relaxed);
        let squatters: Vec<_> = (next..next + 3)
            .map(|counter| {
                let path = sub.0.join(leaf_name(counter));
                std::fs::create_dir(&path).unwrap();
                (path.clone(), std::fs::metadata(&path).unwrap().ino())
            })
            .collect();
        let leaf = Leaf::create(&sub.0, budget).unwrap();
        assert!(sub.0.join(leaf_name(next + 3)).is_dir());
        for (path, inode) in &squatters {
            assert_eq!(std::fs::metadata(path).unwrap().ino(), *inode);
        }
        assert_eq!(leaf.remove(), Removal::Removed);
        assert!(!sub.0.join(leaf_name(next + 3)).exists());
        // A leaf whose name now names another directory is never removed.
        let replaced = Leaf::create(&sub.0, budget).unwrap();
        let path = sub.0.join(leaf_name(NEXT_LEAF.load(Ordering::Relaxed) - 1));
        std::fs::remove_dir(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let inode = std::fs::metadata(&path).unwrap().ino();
        assert_eq!(replaced.remove(), Removal::Lost);
        assert_eq!(std::fs::metadata(&path).unwrap().ino(), inode);
        std::fs::remove_dir(&path).unwrap();
        // Sixteen collisions in a row refuse with EEXIST.
        let next = NEXT_LEAF.load(Ordering::Relaxed);
        for counter in next..next + NAME_ATTEMPTS {
            std::fs::create_dir(sub.0.join(leaf_name(counter))).unwrap();
        }
        assert!(matches!(
            Leaf::create(&sub.0, budget),
            Err(WorkerError::TreeSetup {
                stage: TreeStage::Creation,
                errno: Some(17)
            })
        ));
        println!(
            "\nNRX_TREE_EVIDENCE {{\"case\":\"leaf_names_are_never_adopted\",\"skipped\":3,\"replaced_name\":\"Lost, untouched\",\"refused_after\":{NAME_ATTEMPTS}}}"
        );
    }

    #[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
    #[test]
    #[ignore = "needs NEURADIX_TEST_CGROUP_PARENT, a delegated cgroup v2 directory (WP-A01)"]
    fn attach_verifies_membership() {
        let _serial = delegated::SERIAL.lock().unwrap();
        let sub = delegated::SubParent::new("attach");
        let budget = TreeBudget::new(1).unwrap();
        // A held zombie: the write succeeds but moves nothing.
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let pid = child.id();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .unwrap()
            .rsplit_once(") ")
            .is_some_and(|(_, tail)| tail.starts_with('Z'))
        {
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let mut leaf = Leaf::create(&sub.0, budget).unwrap();
        assert!(matches!(
            leaf.attach(pid),
            Err(WorkerError::TreeSetup {
                stage: TreeStage::Verification,
                errno: None
            })
        ));
        child.wait().unwrap();
        // A nonexistent PID is refused at attachment.
        assert!(matches!(
            leaf.attach(i32::MAX as u32),
            Err(WorkerError::TreeSetup {
                stage: TreeStage::Attachment,
                errno: Some(3)
            })
        ));
        // A live child is attached, verified and killed without any PID.
        let mut live = std::process::Command::new("sleep")
            .arg("5")
            .spawn()
            .unwrap();
        leaf.attach(live.id()).unwrap();
        assert!(leaf.populated().unwrap());
        assert!(!leaf.holds_supervisor());
        // A second process moves in and its own /proc entry names the leaf,
        // but the leaf no longer holds the attached process alone.
        let mut second = std::process::Command::new("sleep")
            .arg("5")
            .spawn()
            .unwrap();
        assert!(matches!(
            leaf.attach(second.id()),
            Err(WorkerError::TreeSetup {
                stage: TreeStage::Verification,
                errno: None
            })
        ));
        leaf.kill().unwrap();
        second.wait().unwrap();
        let status = live.wait().unwrap();
        assert!(!leaf.populated().unwrap());
        assert_eq!(leaf.remove(), Removal::Removed);
        assert!(
            leaf.populated().is_err(),
            "a removed leaf is never read again"
        );
        assert!(super::lost(&leaf.populated().unwrap_err()));
        println!(
            "\nNRX_TREE_EVIDENCE {{\"case\":\"attach_verifies_membership\",\"zombie\":\"Verification\",\"missing\":\"Attachment ESRCH\",\"second_member\":\"Verification\",\"killed\":\"{status:?}\"}}"
        );
    }
}
