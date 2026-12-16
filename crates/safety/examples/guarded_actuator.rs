//! One host test driver. No physical device is operated or qualified.
//!
//! A live adapter first refuses an unreserved permission before any driver write.
//! The guarded walkthrough then runs on the offline compatibility path: a
//! simulation binding, driver and clock, where `DriverPermission::new` is
//! accepted until a reserved grant latches the adapter.
use neuradix_safety::{
    AuthorityLease, Capability, CommandMeta, CommandPolicy, CommandRequest, Generation, Identity,
    SessionConfig, SharedTimeline, actuator::*,
};
use neuradix_time::{Duration, Timestamp};
use std::{cell::Cell, rc::Rc};
struct TestDriver {
    mode: ExecutionMode,
    writes: Rc<Cell<usize>>,
}
impl ActuatorDriver for TestDriver {
    fn endpoint(&self) -> &str {
        "example/thruster"
    }
    fn mode(&self) -> ExecutionMode {
        self.mode
    }
    fn write(&mut self, value: f64) -> Result<(), DriverError> {
        self.writes.set(self.writes.get() + 1);
        println!("test driver write ({:?}): {value}", self.mode);
        Ok(())
    }
}
/// A lease for `generation` on the `mode`'s clock domain, valid for 0..1000 ms.
fn lease(
    mode: ExecutionMode,
    generation: Generation,
) -> Result<AuthorityLease, Box<dyn std::error::Error>> {
    let domain = mode.clock_domain();
    let ms = |ms: i128| Timestamp::new(domain, ms * 1_000_000);
    let policy = CommandPolicy::new(
        SharedTimeline::new(1, domain)?,
        Duration::from_millis(500),
        Duration::ZERO,
        Duration::from_millis(100),
    )?;
    let session = SessionConfig::new(generation, ms(0), ms(1000), policy)?;
    Ok(AuthorityLease::new(
        Identity::new("controller"),
        Capability::new("thrust"),
        session,
        None,
    ))
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A fixed, unreserved generation. Only the offline compatibility path accepts
    // it. Live startup must durably reserve a newer generation before enabling
    // ingress: see the `reserved_startup` example (`neuradix_command_core::reservation`,
    // re-exported as `neuradix_safety::reservation`, with
    // `DriverPermission::reserved`). A board reservation store remains open.
    let generation = Generation::new(1).unwrap();

    // Live: there is no unreserved path. The first grant is refused before any
    // driver write, and the adapter stays without permission.
    let mode = ExecutionMode::Live;
    let t = |ms: i128| Timestamp::new(mode.clock_domain(), ms * 1_000_000);
    let live_writes = Rc::new(Cell::new(0));
    let binding = ActuatorBinding::new("controller", "thrust", "example/thruster", mode)?;
    let mut live = ActuatorAdapter::new(
        ActuatorConfig::new(binding.clone(), -1.0, 1.0, 10.0, 0.0)?,
        TestDriver {
            mode,
            writes: Rc::clone(&live_writes),
        },
    )?;
    assert!(live.requires_reserved_generations());
    let refused = live.grant(
        DriverPermission::new(binding, lease(mode, generation)?)?,
        t(0),
    );
    assert!(matches!(refused, Err(PermissionError::ReservationRequired)));
    assert_eq!(live_writes.get(), 0);
    assert_eq!(live.binding_count(), 0);
    println!(
        "live adapter refused an unreserved permission: ReservationRequired, {} driver writes",
        live_writes.get()
    );
    assert_eq!(live.shutdown(t(10)).output, 0.0);

    // Offline compatibility path: simulation binding, driver mode and clock.
    let mode = ExecutionMode::Simulation;
    let t = |ms: i128| Timestamp::new(mode.clock_domain(), ms * 1_000_000);
    let binding = ActuatorBinding::new("controller", "thrust", "example/thruster", mode)?;
    let mut adapter = ActuatorAdapter::new(
        ActuatorConfig::new(binding.clone(), -1.0, 1.0, 10.0, 0.0)?,
        TestDriver {
            mode,
            writes: Rc::new(Cell::new(0)),
        },
    )?;
    assert!(!adapter.requires_reserved_generations());
    let command = |sequence: u64, ms: i128| {
        CommandRequest::new(
            Identity::new("controller"),
            Capability::new("thrust"),
            0.5,
            CommandMeta {
                generation,
                sequence,
                source_at: t(ms),
                deadline: t(ms + 500),
                timeline: 1,
            },
        )
    };
    assert_eq!(
        adapter
            .port(mode, t(0))
            .tick(Some(command(0, 0)))
            .permission,
        PermissionStatus::Missing
    );
    adapter.grant(
        DriverPermission::new(binding, lease(mode, generation)?)?,
        t(0),
    )?;
    let report = adapter.port(mode, t(100)).tick(Some(command(0, 100)));
    assert_eq!(report.output, 0.5);
    assert_eq!(report.write_result, Some(Ok(())));
    // A replay port cannot drive the simulation binding.
    let denied = adapter
        .port(ExecutionMode::Replay, t(110))
        .tick(Some(command(1, 110)));
    assert_eq!(denied.permission, PermissionStatus::ModeMismatch);
    assert_eq!(denied.output, 0.0);
    let revoked = adapter.revoke(t(120));
    assert_eq!(revoked.output, 0.0);
    assert_eq!(
        adapter
            .port(mode, t(130))
            .tick(Some(command(1, 130)))
            .permission,
        PermissionStatus::Revoked
    );
    adapter.shutdown(t(140));
    println!(
        "live reservation requirement, then permission, mode isolation and immediate revocation \
         on the offline path, verified on a host test driver"
    );
    Ok(())
}
