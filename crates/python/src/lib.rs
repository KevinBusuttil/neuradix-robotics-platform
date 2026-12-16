//! # neuradix-python
//!
//! Managed, **isolated** Python worker processes.
//!
//! A Python component runs as a separate OS process supervised from Rust over a
//! newline-delimited JSON protocol. This upholds the platform's Python rules
//! (§19.4): Python runs outside the deterministic control path, and a Python
//! **crash is isolated** — it surfaces as a recoverable
//! [`WorkerError::WorkerExited`], never as a crash of the runtime (v1.0
//! acceptance criterion §41.6).
//!
//! The [`WorkerSupervisor`] adds a bounded restart budget so a flapping worker
//! cannot restart forever. A worker's [`neuradix_runtime::HealthState`] can be
//! fed to `neuradix_safety::FdirMonitor` so a Python crash drives the system to
//! a safe mode.
//!
//! The companion Python library `python/neuradix_worker.py` provides a native
//! `run(handler)` loop so a component author writes ordinary Python.
//!
//! WP-A05 bounds Linux GNU/musl stdio, receive storage, serialization, operation
//! deadlines and cleanup. [`IoLimits`] and [`Timeouts`] validate configuration.
//! [`PythonWorker::send`] borrows JSON; a terminal failure retires the worker.
//! [`CleanupReport`] distinguishes reaped and deferred cleanup. Other OSes return
//! [`WorkerError::UnsupportedPlatform`] before launch. No per-worker I/O thread
//! exists; at most 32 live/deferred children share one bounded reaper thread.
//! Process-group cleanup requires exclusive child-reaping ownership. This is not
//! a security sandbox or comprehensive CPU/memory containment. [`HeartbeatPolicy`]
//! and periodic [`WorkerSupervisor::poll`] provide bounded responsiveness health,
//! including idle periods. A ready process starts Unknown; only a matching timely
//! reply establishes Healthy. Keep all supervision calls outside local control.
//!
//! [`ResourceLimits`] defaults to 300 lifetime CPU seconds and 256 MiB of virtual
//! address space per process. Linux launch requires a trusted, absolute
//! `neuradix-python-launcher` path via [`WorkerConfig::with_resource_launcher`].
//! Build/install that binary from this same package. It checks unprivileged
//! credentials through procfs, sets no_new_privs and verifies equal soft/hard
//! RLIMIT_CPU/RLIMIT_AS before exec; supervisor limits are never changed.
//! Setup and worker handshake share the original total deadline. Missing setup
//! or failed enforcement never falls back to unrestricted execution.
//! The child inherits only PATH, LANG and explicit SDK configuration/import paths;
//! ambient loader hooks and other environment variables are removed.
//! [`PythonWorker::applied_resources`] reports confirmed page-rounded upper bounds;
//! [`PythonWorker::observed_exit`] reports an observed exit without guessing cause.
//! CPU time is not elapsed time, and address space is not RSS or an aggregate/GPU
//! quota. Normal descendants inherit limits but have separate CPU accounting.
//!
//! An optional [`TreeBudget`], set with [`WorkerConfig::with_tree_budget`], bounds
//! each launch's whole process tree: the worker and every descendant that stays
//! in the launch's own cgroup v2 leaf under an operator-delegated parent,
//! whatever its process group or session. Lifetime CPU (`cpu.stat`) is checked
//! by the supervisor at every supervision call and about every 10 ms while an
//! exchange waits, so it can be overshot by the tree's CPU rate times the gap
//! to the next check; memory is limited by the kernel (`memory.max`, no swap,
//! group OOM kill). Cleanup adds `cgroup.kill` and removes the leaf, and the 32
//! live/deferred slots also hold leaves until they are removed. A removed leaf
//! was empty when removed; processes that migrated out of it are neither
//! counted nor killed. Without a tree budget [`PythonWorker::applied_tree_budget`]
//! is `None`, the unavailable mode: aggregate CPU and memory are neither
//! measured nor bounded and behaviour is unchanged. A configured budget that the
//! host cannot apply refuses launch with [`WorkerError::TreeSetup`]; it never
//! runs unbounded. See `docs/implementation/WP-A05-Worker-Tree-Budget.md`.
//!
//! ## Not yet implemented
//!
//! In-process PyO3/Maturin bindings with NumPy zero-copy views (§19.1–§19.2) are
//! a planned enhancement; this increment delivers the process-isolation
//! supervisor and the crash-safety guarantee first.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod config;
pub mod error;
mod heartbeat;
mod process;
mod protocol;
mod resource;
pub mod supervisor;
mod tree;
pub mod worker;

pub use config::{HeartbeatPolicy, IoLimits, Timeouts, WorkerConfig};
pub use error::WorkerError;
pub use heartbeat::WorkerFailure;
pub use process::{CleanupReport, CleanupState, ObservedExit};
pub use resource::{ResourceLimits, ResourceStage};
pub use supervisor::WorkerSupervisor;
pub use tree::{TreeBudget, TreeCleanup, TreeCleanupState, TreeResource, TreeStage, TreeUsage};
pub use worker::{IoStats, PythonWorker, ReadyInfo};
