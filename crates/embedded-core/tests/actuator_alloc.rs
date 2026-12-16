//! The embedded actuator boundary performs no heap allocation at runtime.
//!
//! `neuradix-embedded-core` is `no_std` without `alloc`, so heap use cannot
//! compile. This test additionally counts allocations on the current thread
//! across construction, grant, dispatch, fault, revocation and shutdown on a
//! live `new` adapter running on reserved grants, after it refused an
//! unreserved first grant with no driver call, and on a simulation `new`
//! adapter running on unreserved grants (the offline compatibility path); and
//! across the WP-A04.4 reserved startup: provision, open (refused and
//! accepted), reserve, `reserve_from_window`, `DriverPermission::reserved`, a
//! strict grant, a regrant from the window and their refusals.

#[path = "../../command-core/tests/support/fault_store.rs"]
mod support;

use core::num::NonZeroU32;
use neuradix_embedded_core::reservation::{
    GenerationReserver, NamespaceEpoch, OpenError, ProvisionError, ProvisionGuards, ReceiverId,
    ReservationKey, ReserveError, ReserverConfig, RollbackDefense, provision,
};
use neuradix_embedded_core::{
    ActuatorAdapter, ActuatorBinding, ActuatorDriver, AuthorityLease, Command, CommandMeta,
    CommandPolicy, DriverError, DriverPermission, ExecutionMode, Generation, Limits,
    PermissionError, PermissionStatus, SessionConfig, SharedTimeline,
};
use neuradix_time::{ClockDomain, Duration, Timestamp};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use support::FaultStore;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = COUNTING.try_with(|on| {
            if on.get() {
                ALLOCATIONS.with(|n| n.set(n.get() + 1));
            }
        });
        // SAFETY: forwards the caller's layout contract to the system allocator.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: ptr/layout come from the matching System allocation above.
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;

/// Counts its writes in a cell the test can read while the adapter owns the
/// driver; the 6th write fails.
struct Driver<'a> {
    mode: ExecutionMode,
    writes: &'a Cell<u32>,
}
impl ActuatorDriver for Driver<'_> {
    fn endpoint(&self) -> u64 {
        7
    }
    fn mode(&self) -> ExecutionMode {
        self.mode
    }
    fn write(&mut self, _value: f32) -> Result<(), DriverError> {
        self.writes.set(self.writes.get() + 1);
        if self.writes.get() == 6 {
            Err(DriverError::UnknownOutcome)
        } else {
            Ok(())
        }
    }
}

fn at(mode: ExecutionMode, ms: i128) -> Timestamp {
    Timestamp::new(mode.clock_domain(), ms * 1_000_000)
}
fn t(ms: i128) -> Timestamp {
    at(ExecutionMode::Live, ms)
}
fn limits() -> Limits {
    Limits::with_slew_rate(-1.0, 1.0, 10.0).unwrap()
}
fn lease_in(mode: ExecutionMode, generation: Generation) -> AuthorityLease {
    let policy = CommandPolicy::new(
        SharedTimeline::new(1, mode.clock_domain()).unwrap(),
        Duration::from_millis(500),
        Duration::ZERO,
        Duration::from_millis(100),
    )
    .unwrap();
    AuthorityLease::new(
        1,
        2,
        SessionConfig::new(generation, at(mode, 0), at(mode, 1000), policy).unwrap(),
    )
}

/// Construction-to-shutdown sequence on `adapter`, in its binding's mode (Live
/// or Simulation): idle tick, grant, four commands (the 4th write fails: one
/// safe fallback, then the fault latches), a Replay-mode port, a renewal and a
/// regrant both refused by the latched fault, revocation and shutdown. `next`
/// makes each grant's permission. Returns the command ticks' driver calls.
fn run(
    adapter: &mut ActuatorAdapter<Driver<'_>>,
    mut next: impl FnMut() -> DriverPermission,
) -> u32 {
    let mode = adapter.binding().mode();
    let t = |ms| at(mode, ms);
    let command = |generation, sequence, ms| Command {
        holder: 1,
        capability: 2,
        value: 0.7,
        meta: CommandMeta {
            generation,
            sequence,
            source_at: t(ms),
            deadline: t(ms + 200),
            timeline: 1,
        },
    };
    let mut observed = 0u32;
    adapter.port(mode, t(0)).tick(None);
    let first = next();
    let generation = first.generation();
    adapter.grant(first, t(1)).unwrap();
    for i in 0..4u64 {
        let ms = 2 + i as i128 * 10;
        let r = adapter
            .port(mode, t(ms))
            .tick(Some(command(generation, i, ms)));
        observed += r.driver_calls() as u32;
    }
    adapter.port(ExecutionMode::Replay, t(50)).tick(None);
    assert_eq!(
        adapter.renew(t(2000), t(51)).err(),
        Some(PermissionError::DriverFault)
    );
    adapter.revoke(t(52));
    assert_eq!(
        adapter.grant(next(), t(53)).err(),
        Some(PermissionError::DriverFault)
    );
    adapter.shutdown(t(54));
    observed
}

/// A live `new` adapter refuses an unreserved first grant with no driver call
/// and no state change, then runs [`run`] on reserved grants: a committing
/// reserve for the first, a window value for the regrant. Returns the command
/// ticks' driver calls and the store `(reads, writes)`.
fn live_scenario(writes: &Cell<u32>) -> (u32, (u64, u64)) {
    let mode = ExecutionMode::Live;
    let binding = ActuatorBinding::new(1, 2, 7, mode);
    let key = ReservationKey::new(
        ReceiverId::new([0x5A; 16]).unwrap(),
        binding.reservation_key(),
    );
    let config = ReserverConfig::new(NonZeroU32::new(2).unwrap(), RollbackDefense::Unprotected);
    let mut store = FaultStore::erased(0xFF);
    support::provisioned(&mut store, key, 1);
    let mut reserver = GenerationReserver::open(&mut store, key, config)
        .map_err(|f| f.error)
        .unwrap();

    let mut adapter =
        ActuatorAdapter::new(binding, limits(), 0.0, Driver { mode, writes }).unwrap();
    assert!(adapter.requires_reserved_generations());
    let plain =
        DriverPermission::new(binding, lease_in(mode, Generation::new(1).unwrap())).unwrap();
    assert_eq!(
        adapter.grant(plain, t(0)).err(),
        Some(PermissionError::ReservationRequired)
    );
    assert_eq!(writes.get(), 0, "a refused grant makes 0 driver calls");
    assert_eq!(adapter.status(), PermissionStatus::Missing);
    assert_eq!(adapter.generation(), None);

    let observed = run(&mut adapter, || {
        let token = reserver.reserve().unwrap();
        let lease = lease_in(mode, token.generation());
        DriverPermission::reserved(binding, lease, token).unwrap()
    });
    (observed, reserver.into_store().calls())
}

/// The offline compatibility path: a simulation `new` adapter runs [`run`] on
/// unreserved grants of generations 1 and 2. Returns the command ticks' driver
/// calls.
fn offline_scenario(writes: &Cell<u32>) -> u32 {
    let mode = ExecutionMode::Simulation;
    let binding = ActuatorBinding::new(1, 2, 7, mode);
    let mut adapter =
        ActuatorAdapter::new(binding, limits(), 0.0, Driver { mode, writes }).unwrap();
    assert!(!adapter.requires_reserved_generations());
    let mut g = 0;
    let observed = run(&mut adapter, || {
        g += 1;
        let lease = lease_in(mode, Generation::new(g).unwrap());
        DriverPermission::new(binding, lease).unwrap()
    });
    assert!(!adapter.requires_reserved_generations());
    observed
}

/// Never-failing driver for the reserved flow.
struct Pwm {
    writes: u32,
}
impl ActuatorDriver for Pwm {
    fn endpoint(&self) -> u64 {
        7
    }
    fn mode(&self) -> ExecutionMode {
        ExecutionMode::Live
    }
    fn write(&mut self, _value: f32) -> Result<(), DriverError> {
        self.writes += 1;
        Ok(())
    }
}

/// Reserved startup and replacement over the fixed-array `FaultStore`.
/// Returns the driver calls and the store `(reads, writes)` observed.
fn reserved_scenario() -> (u64, (u64, u64)) {
    let binding = ActuatorBinding::new(1, 2, 7, ExecutionMode::Live);
    let key = ReservationKey::new(
        ReceiverId::new([0x5A; 16]).unwrap(),
        binding.reservation_key(),
    );
    let epoch = NamespaceEpoch::new(1).unwrap();
    let config = ReserverConfig::new(NonZeroU32::new(2).unwrap(), RollbackDefense::Unprotected);
    let policy = CommandPolicy::new(
        SharedTimeline::new(1, ClockDomain::Monotonic).unwrap(),
        Duration::from_millis(500),
        Duration::ZERO,
        Duration::from_millis(100),
    )
    .unwrap();
    let lease = |generation: Generation| {
        AuthorityLease::new(
            1,
            2,
            SessionConfig::new(generation, t(0), t(1000), policy).unwrap(),
        )
    };
    let command = |generation: Generation, sequence, ms| Command {
        holder: 1,
        capability: 2,
        value: 0.7,
        meta: CommandMeta {
            generation,
            sequence,
            source_at: t(ms),
            deadline: t(ms + 200),
            timeline: 1,
        },
    };

    let mut adapter = ActuatorAdapter::new_reserved(
        binding,
        Limits::with_slew_rate(-1.0, 1.0, 10.0).unwrap(),
        0.0,
        Pwm { writes: 0 },
    )
    .unwrap();
    let mut observed = 0u64;
    let mut store = FaultStore::erased(0xFF);

    // Fail-closed paths: a blank store refuses open; safe ticks only.
    let blank = GenerationReserver::open(&mut store, key, config).map_err(|f| f.error);
    assert_eq!(blank.err(), Some(OpenError::Blank));
    let idle = adapter.port(ExecutionMode::Live, t(0)).tick(None);
    assert_eq!(idle.permission, PermissionStatus::Missing);
    observed += idle.driver_calls() as u64;

    // Trusted provisioning, then a refused re-provision of the same epoch.
    provision(&mut store, key, epoch, ProvisionGuards::default()).unwrap();
    assert_eq!(
        provision(&mut store, key, epoch, ProvisionGuards::default()).err(),
        Some(ProvisionError::EpochNotNewer { highest: epoch })
    );

    let mut reserver = GenerationReserver::open(&mut store, key, config)
        .map_err(|f| f.error)
        .unwrap();
    // Nothing committed yet: the window is empty.
    assert_eq!(
        reserver.reserve_from_window().err(),
        Some(ReserveError::CommitRequired)
    );

    // The strict adapter refuses an unreserved permission.
    let plain = DriverPermission::new(binding, lease(Generation::new(1).unwrap())).unwrap();
    assert_eq!(
        adapter.grant(plain, t(1)).err(),
        Some(PermissionError::ReservationRequired)
    );

    // Reserve (commit) then strict grant, then traffic.
    let token = reserver.reserve().unwrap();
    let g1 = token.generation();
    let init = adapter
        .grant(
            DriverPermission::reserved(binding, lease(g1), token).unwrap(),
            t(2),
        )
        .unwrap();
    observed += init.driver_calls() as u64;
    for i in 0..3u64 {
        let ms = 10 + i as i128 * 10;
        let r = adapter
            .port(ExecutionMode::Live, t(ms))
            .tick(Some(command(g1, i, ms)));
        observed += r.driver_calls() as u64;
    }

    // Regrant from the window while granted (0 store calls).
    let spare = reserver.reserve_from_window().unwrap();
    let g2 = spare.generation();
    let init = adapter
        .grant(
            DriverPermission::reserved(binding, lease(g2), spare).unwrap(),
            t(50),
        )
        .unwrap();
    observed += init.driver_calls() as u64;
    let r = adapter
        .port(ExecutionMode::Live, t(60))
        .tick(Some(command(g2, 0, 60)));
    observed += r.driver_calls() as u64;

    // Window exhausted: CommitRequired; revoke first, then commit and grant.
    assert_eq!(
        reserver.reserve_from_window().err(),
        Some(ReserveError::CommitRequired)
    );
    observed += adapter.revoke(t(70)).driver_calls() as u64;
    let token = reserver.reserve().unwrap();
    let g3 = token.generation();
    observed += adapter
        .grant(
            DriverPermission::reserved(binding, lease(g3), token).unwrap(),
            t(71),
        )
        .unwrap()
        .driver_calls() as u64;

    // Token refusal: the lease generation differs from the token's.
    let token = reserver.reserve_from_window().unwrap();
    assert_eq!(
        DriverPermission::reserved(binding, lease(g3), token).err(),
        Some(PermissionError::ReservationMismatch)
    );
    let status = reserver.status();
    assert_eq!(status.window_remaining, 0);
    assert_eq!(status.poisoned, None);
    let store_calls = reserver.into_store().calls();

    assert!(adapter.requires_reserved_generations());
    observed += adapter.shutdown(t(80)).driver_calls() as u64;
    (observed, store_calls)
}

#[test]
fn actuator_boundary_allocates_nothing() {
    let live_writes = Cell::new(0);
    let offline_writes = Cell::new(0);
    COUNTING.with(|on| on.set(true));
    let (live_observed, live_store_calls) = std::hint::black_box(live_scenario(&live_writes));
    let offline_observed = std::hint::black_box(offline_scenario(&offline_writes));
    let (driver_calls, store_calls) = std::hint::black_box(reserved_scenario());
    COUNTING.with(|on| on.set(false));
    // Live and offline `run`: the command ticks report 1 + 1 + 1 + 2 (the failed
    // write and its safe fallback) = 5. Driver writes: 1 idle + 1 grant + 5 for
    // the commands + 1 Replay-mode port + 1 revoke + 1 shutdown = 10; the refused
    // unreserved grant (live), renewal and regrant make none.
    assert_eq!(live_observed, 5);
    assert_eq!(live_writes.get(), 10);
    assert_eq!(offline_observed, 5);
    assert_eq!(offline_writes.get(), 10);
    // Live store: provision (4, 2), open (2, 0), one commit (4, 2); the regrant's
    // window value makes none.
    assert_eq!(live_store_calls, (10, 4));
    // Driver: 1 idle + 1 grant + 3 commands + 1 regrant + 1 command + 1 revoke
    // + 1 grant + 1 shutdown = 10.
    assert_eq!(driver_calls, 10);
    // Store: blank open (2, 0), provision (4, 2), refused provision (2, 0),
    // open (2, 0), two commits (8, 4); the window regrant, `reserve_from_window`
    // refusals, `status` and the token refusal make none.
    assert_eq!(store_calls, (18, 6));
    assert_eq!(ALLOCATIONS.with(Cell::get), 0);
}
