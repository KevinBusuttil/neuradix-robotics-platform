//! Linux nonblocking stdio, owned process groups, optional tree leaves and
//! bounded deferred reaping.

use std::path::Path;
use std::time::{Duration, Instant};

use crate::{TreeBudget, TreeCleanup};

/// Direct-child termination observed before supervisor cleanup signalling.
/// A signal records an observation, not proof of CPU or memory exhaustion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservedExit {
    /// Normal process exit code.
    Code(i32),
    /// Terminating signal, with the kernel's core-dump status.
    Signal {
        /// Linux signal number.
        signal: i32,
        /// Whether the kernel reported a core dump.
        core_dumped: bool,
    },
}

/// Result of the one bounded cleanup attempt for a worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanupState {
    /// The direct child was reaped; its group received the cleanup signal.
    Reaped,
    /// The direct child occupies a bounded deferred-reaper slot.
    Deferred,
    /// An external reaper took ownership; no potentially reused PID was signalled.
    OwnershipLost,
    /// The reaper failed; the admission slot is permanently withheld.
    ReaperUnavailable,
}

/// Auditable cleanup result. Process-group signalling is not proof that all
/// descendants have exited. With a tree budget, `cgroup.kill` also reaches every
/// task still in the launch's leaf, whatever its group or session; tasks that
/// migrated out of the leaf are not covered. Escaped-session containment and
/// arbitrary resource containment remain deferred.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleanupReport {
    /// Direct child process ID, for diagnosis.
    pub pid: u32,
    /// Reaping outcome.
    pub state: CleanupState,
    /// OS error from group signalling, if any (ESRCH means already gone).
    pub signal_error: Option<i32>,
    /// Leaf outcome when a tree budget was configured; `None` otherwise.
    pub tree: Option<TreeCleanup>,
}

/// A configured tree budget for one spawn.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(
    not(all(target_os = "linux", not(target_env = "uclibc"))),
    allow(dead_code)
)]
pub(crate) struct TreePlan<'a> {
    /// Trusted, operator-delegated cgroup v2 parent.
    pub parent: &'a Path,
    /// Requested budget.
    pub budget: TreeBudget,
    /// The operation's I/O deadline, checked after leaf creation.
    pub io: Instant,
}

pub(crate) fn pause_until(deadline: Instant) {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if !remaining.is_zero() {
        std::thread::sleep(remaining.min(Duration::from_millis(1)));
    }
}

#[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
mod linux {
    use std::io::{self, Read, Write};
    use std::os::fd::AsFd;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, ChildStdin, ChildStdout, Command};
    use std::sync::LazyLock;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::{self, SyncSender};
    use std::time::{Duration, Instant};

    use nix::errno::Errno;
    use nix::fcntl::{FcntlArg, OFlag, fcntl};
    use nix::sys::signal::{Signal, killpg};
    use nix::sys::wait::{Id, WaitPidFlag, WaitStatus, waitid};
    use nix::unistd::Pid;

    use super::{CleanupReport, CleanupState, ObservedExit, TreePlan, pause_until};
    use crate::tree::{Leaf, Removal, lost};
    use crate::{TreeBudget, TreeCleanup, TreeCleanupState, TreeUsage, WorkerError};

    // Live children, their tree leaves and deferred reaping share the same
    // admission budget: a slot is released only once both are gone.
    const PROCESS_SLOTS: usize = 32;
    static ADMITTED: AtomicUsize = AtomicUsize::new(0);
    struct Deferred {
        child: Option<Child>,
        leaf: Option<Leaf>,
    }
    struct Reaper {
        pending: SyncSender<Deferred>,
    }
    /// Whether a child has been reaped (or reaped by someone else: ownership
    /// is violated, but a slot must not leak).
    fn reaped(child: &mut Child) -> bool {
        match child.try_wait() {
            Ok(Some(_)) => true,
            Err(e) => e.raw_os_error() == Some(Errno::ECHILD as i32),
            Ok(None) => false,
        }
    }
    /// One reaper pass over a deferred leaf; true once it needs no more work.
    /// Never kills while the supervisor itself is inside the leaf.
    fn settle(leaf: &Leaf) -> bool {
        if leaf.holds_supervisor() {
            return false;
        }
        let _ = leaf.kill();
        match leaf.populated() {
            Ok(false) => leaf.remove() != Removal::Busy,
            Ok(true) => false,
            Err(error) => lost(&error),
        }
    }
    static REAPER: LazyLock<io::Result<Reaper>> = LazyLock::new(|| {
        let (pending, rx) = mpsc::sync_channel::<Deferred>(PROCESS_SLOTS);
        std::thread::Builder::new()
            .name("neuradix-child-reaper".into())
            .spawn(move || {
                let mut entries = Vec::<Deferred>::with_capacity(PROCESS_SLOTS);
                loop {
                    match rx.recv_timeout(Duration::from_millis(10)) {
                        Ok(entry) => entries.push(entry),
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                        Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    }
                    entries.retain_mut(|entry| {
                        if entry.child.as_mut().is_some_and(reaped) {
                            entry.child = None;
                        }
                        if entry.leaf.as_ref().is_some_and(settle) {
                            entry.leaf = None;
                        }
                        if entry.child.is_none() && entry.leaf.is_none() {
                            ADMITTED.fetch_sub(1, Ordering::AcqRel);
                            false
                        } else {
                            true
                        }
                    });
                }
            })?;
        Ok(Reaper { pending })
    });

    struct Permit {
        active: bool,
    }
    impl Permit {
        fn acquire() -> Result<Self, WorkerError> {
            REAPER.as_ref().map_err(|e| {
                WorkerError::Io(io::Error::new(
                    e.kind(),
                    "cannot start bounded child reaper",
                ))
            })?;
            // No try-lock rejection during ordinary concurrent starts. Bound
            // contention retries as well as the number of reserved children.
            for _ in 0..PROCESS_SLOTS {
                let count = ADMITTED.load(Ordering::Acquire);
                if count == PROCESS_SLOTS {
                    return Err(WorkerError::ProcessCapacity);
                }
                if ADMITTED
                    .compare_exchange(count, count + 1, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
                {
                    return Ok(Self { active: true });
                }
            }
            Err(WorkerError::ProcessCapacity)
        }
        /// Hand an unreaped child and/or an unremoved leaf to the reaper; true
        /// if it took them.
        fn defer(mut self, child: Option<Child>, leaf: Option<Leaf>) -> bool {
            // The token remains reserved until the reaper observes actual exit
            // and leaf removal. With 32 shared tokens a 32-entry channel cannot
            // overflow normally.
            self.active = false;
            REAPER
                .as_ref()
                .expect("admitted reaper")
                .pending
                .try_send(Deferred { child, leaf })
                .is_ok()
        }
    }
    impl Drop for Permit {
        fn drop(&mut self) {
            if self.active {
                ADMITTED.fetch_sub(1, Ordering::AcqRel);
            }
        }
    }

    fn nonblocking(fd: &impl AsFd) -> io::Result<()> {
        let flags = OFlag::from_bits_truncate(fcntl(fd, FcntlArg::F_GETFL)?);
        fcntl(fd, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK))?;
        Ok(())
    }

    pub(crate) struct Process {
        child: Option<Child>,
        stdin: Option<ChildStdin>,
        stdout: Option<ChildStdout>,
        pid: Pid,
        permit: Option<Permit>,
        report: Option<CleanupReport>,
        owns_child: bool,
        exit: Option<ObservedExit>,
        leaf: Option<Leaf>,
        budget: Option<TreeBudget>,
        final_usage: Option<TreeUsage>,
    }
    impl Process {
        pub fn spawn(
            command: &mut Command,
            cleanup_end: Instant,
            tree: Option<TreePlan<'_>>,
        ) -> Result<Self, WorkerError> {
            let permit = Permit::acquire()?;
            // After admission, so a capacity rejection creates no leaf.
            let leaf = match tree {
                Some(plan) => {
                    let leaf = Leaf::create(plan.parent, plan.budget)?;
                    if Instant::now() >= plan.io {
                        let _ = leaf.remove();
                        return Err(WorkerError::HandshakeTimeout);
                    }
                    Some(leaf)
                }
                None => None,
            };
            let mut child = match command.process_group(0).spawn() {
                Ok(child) => child,
                Err(error) => {
                    if let Some(leaf) = &leaf {
                        let _ = leaf.remove();
                    }
                    return Err(WorkerError::Launch(error));
                }
            };
            let pid = Pid::from_raw(child.id() as i32);
            let stdin = child.stdin.take();
            let stdout = child.stdout.take();
            let mut process = Self {
                child: Some(child),
                stdin,
                stdout,
                pid,
                permit: Some(permit),
                report: None,
                owns_child: true,
                exit: None,
                budget: leaf.as_ref().map(Leaf::budget),
                leaf,
                final_usage: None,
            };
            let setup = (|| {
                nonblocking(
                    process
                        .stdin
                        .as_ref()
                        .ok_or_else(|| io::Error::other("missing stdin"))?,
                )?;
                nonblocking(
                    process
                        .stdout
                        .as_ref()
                        .ok_or_else(|| io::Error::other("missing stdout"))?,
                )
            })();
            if let Err(error) = setup {
                let cleanup = process.finish(cleanup_end);
                return Err(WorkerError::Cleanup {
                    cause: Box::new(WorkerError::Io(error)),
                    report: cleanup,
                });
            }
            Ok(process)
        }
        pub fn id(&self) -> u32 {
            self.pid.as_raw() as u32
        }
        pub fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
            self.stdout
                .as_mut()
                .ok_or_else(|| io::Error::other("closed stdout"))?
                .read(bytes)
        }
        pub fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.stdin
                .as_mut()
                .ok_or_else(|| io::Error::other("closed stdin"))?
                .write(bytes)
        }
        pub fn close_stdin(&mut self) {
            self.stdin.take();
        }
        pub fn has_exited(&mut self) -> Result<bool, WorkerError> {
            if self.report.is_some() {
                return Ok(true);
            }
            // Keep the leader waitable until killpg has run: reaping it earlier
            // would let its PID/PGID be reused before group cleanup.
            match waitid(
                Id::Pid(self.pid),
                WaitPidFlag::WEXITED | WaitPidFlag::WNOHANG | WaitPidFlag::WNOWAIT,
            ) {
                Ok(WaitStatus::StillAlive) => Ok(false),
                Ok(WaitStatus::Exited(_, code)) => {
                    self.exit = Some(ObservedExit::Code(code));
                    Ok(true)
                }
                Ok(WaitStatus::Signaled(_, signal, core_dumped)) => {
                    self.exit = Some(ObservedExit::Signal {
                        signal: signal as i32,
                        core_dumped,
                    });
                    Ok(true)
                }
                Ok(_) => Ok(true),
                Err(Errno::EINTR) => Ok(false),
                Err(Errno::ECHILD) => {
                    self.owns_child = false;
                    Err(WorkerError::ProcessOwnershipLost)
                }
                Err(error) => Err(WorkerError::Io(error.into())),
            }
        }
        pub fn observed_exit(&self) -> Option<ObservedExit> {
            self.exit
        }
        /// Move the blocked launcher into the leaf. The caller confirms just
        /// before that the child is still unreaped, so its PID is not reused.
        pub fn attach_tree(&mut self) -> Result<(), WorkerError> {
            let pid = self.id();
            match self.leaf.as_mut() {
                Some(leaf) => leaf.attach(pid),
                None => Ok(()),
            }
        }
        /// Confirmed tree budget, retained after cleanup.
        pub fn tree_budget(&self) -> Option<TreeBudget> {
            self.budget
        }
        /// A fresh accounting sample while the leaf is held.
        pub fn tree_usage(&self) -> Option<io::Result<TreeUsage>> {
            self.leaf.as_ref().map(Leaf::usage)
        }
        /// The sample read at cleanup, before any removal. It is final only if
        /// the leaf was then removed; `None` if that read failed.
        pub fn final_usage(&self) -> Option<TreeUsage> {
            self.final_usage
        }
        pub fn finish(&mut self, deadline: Instant) -> CleanupReport {
            if let Some(report) = self.report {
                return report;
            }
            self.stdin.take();
            self.stdout.take();
            let _ = self.has_exited();
            let mut signal_error = None;
            let mut child = None;
            if self.owns_child {
                if let Err(error) = killpg(self.pid, Signal::SIGKILL)
                    && error != Errno::ESRCH
                {
                    signal_error = Some(error as i32);
                }
                child = self.child.take();
            } else {
                // Never signal a PID that may have been reused.
                self.child.take();
            }
            // cgroup.kill involves no PID, so it also runs after ownership loss,
            // but never while the supervisor itself sits in the leaf.
            let mut inside = false;
            let mut kill_error = None;
            if let Some(leaf) = &self.leaf {
                inside = leaf.holds_supervisor();
                if !inside {
                    kill_error = leaf.kill().err();
                }
            }
            let mut emptied = self.leaf.is_none() || inside;
            let mut gone = false;
            loop {
                if child.as_mut().is_some_and(reaped) {
                    child = None;
                }
                if !emptied && let Some(leaf) = &self.leaf {
                    match leaf.populated() {
                        Ok(false) => emptied = true,
                        Err(error) if lost(&error) => (emptied, gone) = (true, true),
                        _ => {}
                    }
                }
                if (child.is_none() && emptied) || Instant::now() >= deadline {
                    break;
                }
                pause_until(deadline);
            }
            let mut tree = None;
            let mut pending_leaf = None;
            if let Some(leaf) = self.leaf.take() {
                let usage = if gone { None } else { leaf.usage().ok() };
                if usage.is_some() {
                    self.final_usage = usage;
                }
                let state = if inside {
                    pending_leaf = Some(leaf);
                    TreeCleanupState::SupervisorInside
                } else if gone {
                    TreeCleanupState::Lost
                } else if !emptied {
                    pending_leaf = Some(leaf);
                    TreeCleanupState::Deferred
                } else {
                    match leaf.remove() {
                        Removal::Removed => TreeCleanupState::Removed,
                        Removal::Lost => TreeCleanupState::Lost,
                        Removal::Busy => {
                            pending_leaf = Some(leaf);
                            TreeCleanupState::Deferred
                        }
                    }
                };
                tree = Some(TreeCleanup {
                    state,
                    kill_error,
                    cpu_time: usage.map(TreeUsage::cpu_time),
                    memory_peak: usage.and_then(TreeUsage::memory_peak),
                });
            }
            let child_pending = child.is_some();
            let leaf_pending = pending_leaf.is_some();
            let permit = self.permit.take().expect("owned admission");
            let taken = if child_pending || leaf_pending {
                permit.defer(child, pending_leaf)
            } else {
                drop(permit);
                true
            };
            if leaf_pending
                && !taken
                && let Some(tree) = tree.as_mut()
            {
                tree.state = TreeCleanupState::ReaperUnavailable;
            }
            let state = if !self.owns_child {
                CleanupState::OwnershipLost
            } else if !child_pending {
                CleanupState::Reaped
            } else if taken {
                CleanupState::Deferred
            } else {
                CleanupState::ReaperUnavailable
            };
            let report = CleanupReport {
                pid: self.id(),
                state,
                signal_error,
                tree,
            };
            self.report = Some(report);
            report
        }
    }
    impl Drop for Process {
        fn drop(&mut self) {
            // Emergency/unwind path performs no timed wait and never sends a
            // second signal after an earlier cleanup (avoids PID reuse).
            if self.report.is_none() {
                self.finish(Instant::now());
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn deferred_reaping_retains_its_admission_token_until_exit() {
            let mut permits = Vec::new();
            for _ in 0..PROCESS_SLOTS {
                permits.push(Permit::acquire().unwrap());
            }
            let child = Command::new("sleep").arg("5").spawn().unwrap();
            let pid = Pid::from_raw(child.id() as i32);
            nix::sys::signal::kill(pid, Signal::SIGSTOP).unwrap();
            assert!(permits.pop().unwrap().defer(Some(child), None));
            assert!(matches!(
                Permit::acquire(),
                Err(WorkerError::ProcessCapacity)
            ));
            nix::sys::signal::kill(pid, Signal::SIGKILL).unwrap();
            let end = Instant::now() + Duration::from_secs(1);
            loop {
                if let Ok(permit) = Permit::acquire() {
                    drop(permit);
                    break;
                }
                assert!(Instant::now() < end, "reaper did not release exited child");
                pause_until(end);
            }
            drop(permits);
            for _ in 0..8 {
                let barrier = std::sync::Barrier::new(16);
                std::thread::scope(|scope| {
                    for _ in 0..16 {
                        scope.spawn(|| {
                            barrier.wait();
                            let result = Permit::acquire();
                            barrier.wait();
                            drop(result.expect("capacity exists during concurrent admission"));
                        });
                    }
                });
            }
        }

        #[test]
        #[ignore = "needs NEURADIX_TEST_CGROUP_PARENT, a delegated cgroup v2 directory (WP-A01)"]
        fn deferred_leaf_holds_admission_until_removed() {
            use crate::tree::tests::delegated;
            let _serial = delegated::SERIAL.lock().unwrap();
            let sub = delegated::SubParent::new("deferred");
            let mut permits: Vec<_> = (0..PROCESS_SLOTS)
                .map(|_| Permit::acquire().unwrap())
                .collect();
            let leaf = Leaf::create(&sub.0, TreeBudget::new(1).unwrap()).unwrap();
            let path = std::fs::read_dir(&sub.0)
                .unwrap()
                .flatten()
                .map(|entry| entry.path())
                .find(|path| path.is_dir())
                .unwrap();
            // A same-user worker can lift the descendant limit and leave a
            // sub-cgroup behind; removal is then busy and must be deferred.
            let limit = std::fs::read_to_string(path.join("cgroup.max.descendants")).unwrap();
            assert_eq!(limit.trim(), "0", "leaves allow no sub-cgroups by default");
            std::fs::write(path.join("cgroup.max.descendants"), "max").unwrap();
            std::fs::create_dir(path.join("left-behind")).unwrap();
            assert_eq!(leaf.remove(), Removal::Busy);
            assert!(permits.pop().unwrap().defer(None, Some(leaf)));
            let held = Instant::now() + Duration::from_millis(200);
            while Instant::now() < held {
                assert!(matches!(
                    Permit::acquire(),
                    Err(WorkerError::ProcessCapacity)
                ));
                pause_until(held);
            }
            std::fs::remove_dir(path.join("left-behind")).unwrap();
            let emptied = Instant::now();
            let end = emptied + Duration::from_secs(1);
            let released = loop {
                if let Ok(permit) = Permit::acquire() {
                    drop(permit);
                    break Instant::now();
                }
                assert!(
                    Instant::now() < end,
                    "reaper did not remove the deferred leaf"
                );
                pause_until(end);
            };
            assert!(!path.exists());
            drop(permits);
            println!(
                "\nNRX_TREE_EVIDENCE {{\"case\":\"deferred_leaf_holds_admission_until_removed\",\"held_ms\":200,\"released_within_ms\":{}}}",
                released.duration_since(emptied).as_millis()
            );
        }
    }
}

#[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
pub(crate) use linux::Process;

#[cfg(not(all(target_os = "linux", not(target_env = "uclibc"))))]
mod unsupported {
    use super::{CleanupReport, CleanupState, ObservedExit, TreePlan};
    use crate::{TreeBudget, TreeUsage, WorkerError};
    use std::{io, process::Command, time::Instant};
    pub(crate) struct Process;
    impl Process {
        pub fn spawn(
            _: &mut Command,
            _: Instant,
            _: Option<TreePlan<'_>>,
        ) -> Result<Self, WorkerError> {
            Err(WorkerError::UnsupportedPlatform)
        }
        pub fn attach_tree(&mut self) -> Result<(), WorkerError> {
            Err(WorkerError::UnsupportedPlatform)
        }
        pub fn tree_budget(&self) -> Option<TreeBudget> {
            None
        }
        pub fn tree_usage(&self) -> Option<io::Result<TreeUsage>> {
            None
        }
        pub fn final_usage(&self) -> Option<TreeUsage> {
            None
        }
        pub fn id(&self) -> u32 {
            0
        }
        pub fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::Unsupported.into())
        }
        pub fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::Unsupported.into())
        }
        pub fn close_stdin(&mut self) {}
        pub fn has_exited(&mut self) -> Result<bool, WorkerError> {
            Err(WorkerError::UnsupportedPlatform)
        }
        pub fn observed_exit(&self) -> Option<ObservedExit> {
            None
        }
        pub fn finish(&mut self, _: Instant) -> CleanupReport {
            CleanupReport {
                pid: 0,
                state: CleanupState::OwnershipLost,
                signal_error: None,
                tree: None,
            }
        }
    }
}
#[cfg(not(all(target_os = "linux", not(target_env = "uclibc"))))]
pub(crate) use unsupported::Process;
