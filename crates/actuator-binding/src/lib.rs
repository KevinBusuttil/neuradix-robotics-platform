//! # neuradix-actuator-binding
//!
//! The narrow trusted path from a validated deployment graph to a host actuator
//! adapter (WP-A08, step M02.06). It joins three inputs, none of which confers
//! access on its own:
//!
//! 1. **The graph**, validated against a contract registry: a [`GraphReport`]
//!    with a resolved identity and its [`DeclaredActuatorPath`]s. The resolved
//!    identity covers every node and its compute target, every component with
//!    its configuration and role, every connection and delay, and every resolved
//!    schema and wire layout.
//! 2. **The reviewed deployment**, supplied by trusted setup: a
//!    [`ReviewedDeployment`] holding the resolved identity a reviewer pinned and,
//!    for each actuator the reviewer approved, a [`ReviewedActuator`]. It names
//!    the edge (source, target and port, which fix the direction), the execution
//!    mode, the [`PermittedDriver`] (endpoint, hardware identity and reservation
//!    receiver) and the output limits.
//! 3. **The driver**, whose fixed descriptor (endpoint, mode and
//!    [hardware identity](IdentifiedDriver::hardware_identity)) must equal the
//!    reviewed values before it is admitted.
//!
//! [`ReviewedDeployment::bind`] refuses the whole review unless the report's
//! resolved identity equals the pinned one and every reviewed actuator names a
//! declared actuator path. [`BoundDeployment::take`] hands out one
//! [`DeploymentBinding`] per reviewed actuator, once. [`BoundActuator::new`]
//! admits a driver only when its descriptor matches, and owns an
//! [`ActuatorAdapter`] built with `new_reserved`. [`BoundActuator::grant`]
//! takes a lease and a reservation token, refuses a token reserved for another
//! receiver, and installs the A04 grant [`DriverPermission::reserved`] for
//! exactly the bound binding, in every mode.
//!
//! # What confers access
//!
//! Nothing in the graph does. A manifest role (`safety`, `actuator`) or a
//! component called `Safety` is a declaration that the resolved identity
//! covers, never a grant: an edge the reviewer did not list stays unbound, and
//! another source cannot hold the bound actuator's lease. An unlisted edge that
//! would share the bound holder and capability (the same source and target on
//! another version or spelling of the same contract) makes the whole review
//! fail with [`BindingError::AmbiguousPath`]. Access still comes only from a
//! trusted grant of a reserved generation whose holder, capability, driver,
//! mode and receiver equal the binding's.
//!
//! # Simulated and replayed inputs
//!
//! A reviewed actuator's mode must equal its driver's mode, so a simulation or
//! replay review cannot be bound to a live driver, and a live review cannot be
//! bound to a simulation driver. On a live bound actuator, a simulation or
//! replay port, a lease on another timeline, a token reserved for another mode
//! and a command timestamped in another clock domain are all refused; the
//! driver then receives only the reviewed safe output, never the requested
//! value. The workspace architecture test refuses any package, examples
//! included, that depends on this crate by any dependency kind, and keeps the
//! simulation, recording, runtime and studio crates from reaching
//! `neuradix-safety`. The CLI, which hosts the replay commands, and the example
//! packages may use `neuradix-safety` directly: the `auv-depth-sim`,
//! `minimal-depth-stream` (record and replay) and `python-worker` examples do,
//! and the rules check no other example dependency. For them the mode and reservation checks, not the dependency
//! rules, keep simulated and replayed inputs off a live driver.
//!
//! # Limits
//!
//! - The review is a trusted-setup input, not a signature or an approval
//!   record, and this crate does not authenticate it. Its stored format belongs
//!   to the WP-B02 lock manifest and is not fixed here.
//! - Endpoint, mode and hardware identity are trusted driver descriptors,
//!   checked once at construction, and the receiver is the identity trusted
//!   setup opened the reservation store with. None is hardware attestation, and
//!   no physical device is qualified (WP-B04/B05).
//! - The A04 reservation key is unchanged: it names holder, capability, driver
//!   and mode, not the deployment identity.
//! - No scheduler instantiates the graph or enforces its delays (WP-B07), and
//!   there is no process-wide registry of bound endpoints: trusted setup must
//!   not bind one physical endpoint twice.
//! - The embedded adapter is not bound to a graph here.
//!
//! # Example
//!
//! ```
//! use std::path::Path;
//! use neuradix_actuator_binding::{
//!     BindingError, ExecutionMode, OutputLimits, PermittedDriver, ReviewedActuator,
//!     ReviewedDeployment,
//! };
//! use neuradix_graph::{ContractRegistry, from_yaml_str, validate_with_registry};
//! use neuradix_safety::reservation::ReceiverId;
//!
//! let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
//! let registry = ContractRegistry::load_dir(&root.join("contracts/standard")).unwrap();
//! let manifest = std::fs::read_to_string(root.join("examples/reference-auv/deployment.yaml"))
//!     .unwrap();
//! let raw = from_yaml_str(&manifest, Path::new("deployment.yaml")).unwrap();
//! let report = validate_with_registry(&raw, &registry);
//! // The reviewer pinned this identity and approved one actuator edge.
//! let pinned = report.resolved_identity().unwrap().to_owned();
//! let driver = PermittedDriver::new(
//!     "driver/vertical-thruster",
//!     "board/thruster-0",
//!     ReceiverId::new(*b"thruster-board-0").unwrap(),
//! )
//! .unwrap();
//! let thruster = ReviewedActuator::new(
//!     "safety",
//!     "thruster",
//!     "io.neuradix.actuation/thrust-command@1.0.0",
//!     ExecutionMode::Live,
//!     driver,
//!     OutputLimits::new(-1.0, 1.0, 10.0, 0.0).unwrap(),
//! )
//! .unwrap();
//! let review = ReviewedDeployment::new(&pinned, vec![thruster]).unwrap();
//! let mut bound = review.bind(&report).unwrap();
//! let binding = bound.take("thruster").unwrap();
//! assert_eq!(binding.actuator_binding().holder().as_str(), "safety");
//! assert_eq!(binding.path().node_target(), "linux-aarch64");
//! // The label alone gives nothing: no other component is bound.
//! assert_eq!(bound.take("safety").unwrap_err(), BindingError::NotReviewed);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::HashSet;

use neuradix_graph::{DeclaredActuatorPath, GraphReport};
use neuradix_safety::AuthorityLease;
use neuradix_safety::actuator::{
    ActuatorAdapter, ActuatorBinding, ActuatorConfig, ActuatorDriver, ActuatorPort, DispatchReport,
    DriverError, DriverPermission, PermissionError,
};
use neuradix_safety::reservation::{ReceiverId, ReservationKey, ReservedGeneration};
use neuradix_time::Timestamp;

pub use neuradix_safety::actuator::{ExecutionMode, MAX_BINDING_NAME_BYTES};

/// Maximum reviewed actuators in one [`ReviewedDeployment`], inclusive.
pub const MAX_REVIEWED_ACTUATORS: usize = 64;
/// Maximum UTF-8 bytes in a reviewed port (contract reference), inclusive.
pub const MAX_PORT_BYTES: usize = 256;

/// Why a review, a bind, a bound actuator or a bound grant was refused. A
/// refusal changes no adapter state and makes no driver call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingError {
    /// A source, target, endpoint or hardware identity is empty, longer than
    /// [`MAX_BINDING_NAME_BYTES`] or outside ASCII `[A-Za-z0-9_./:-]`, the
    /// grammar of `ActuatorBinding` names, checked without trimming.
    InvalidName,
    /// A reviewed port is empty, longer than [`MAX_PORT_BYTES`] or contains a
    /// control character.
    InvalidPort,
    /// Output limits are not finite and ordered, the rate is negative or the
    /// safe output lies outside the limits.
    InvalidOutputConfig,
    /// The reviewed identity is not a resolved deployment identity
    /// (`neuradix.deployment.resolved.v2` or `.v3`, then `:sha256:` and 64
    /// lowercase hexadecimal digits). A declared identity does not cover
    /// schemas or layouts and is refused.
    InvalidIdentity,
    /// More than [`MAX_REVIEWED_ACTUATORS`] reviewed actuators.
    TooManyActuators,
    /// Two reviewed actuators name the same target component.
    DuplicateTarget,
    /// Two reviewed actuators name the same driver endpoint.
    DuplicateDriver,
    /// Two reviewed actuators name the same hardware identity.
    DuplicateHardware,
    /// The report has no resolved identity: the graph is invalid or was not
    /// validated against a contract registry.
    NotResolved,
    /// The report's resolved identity differs from the pinned one: some node,
    /// component, configuration, role, connection, delay or resolved schema
    /// changed since review.
    DeploymentChanged,
    /// A reviewed actuator names no declared actuator path: no connection from
    /// that source to that target carrying that port, or a target whose manifest
    /// role is not `actuator`. Carries the reviewed target.
    PathNotDeclared(String),
    /// Another declared actuator path has the reviewed path's source and
    /// target and resolves to the same contract identifier: another version, an
    /// unversioned reference or another spelling of the same contract. The A04
    /// binding names the identifier, not the version, so both edges would share
    /// one holder and capability; the graph must drop the alias before review.
    /// Carries the reviewed target.
    AmbiguousPath(String),
    /// No reviewed actuator has this target: a role, a name or a declared path
    /// alone confers no binding.
    NotReviewed,
    /// This target's binding was already taken from this bound deployment.
    AlreadyBound,
    /// The driver reports a hardware identity other than the reviewed one.
    HardwareMismatch,
    /// The reservation token was reserved for another receiver than the
    /// reviewed one. The token is consumed.
    ReceiverMismatch,
    /// The A04 permission or adapter refused: a driver with another endpoint
    /// (`BindingMismatch`) or mode (`ModeMismatch`), a lease for another holder,
    /// capability or timeline, a token for another binding key or generation
    /// (`ReservationMismatch`), a reused generation, or a grant refused by the
    /// adapter for any other reason.
    Permission(PermissionError),
}

impl std::fmt::Display for BindingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for BindingError {}

/// Names share the `ActuatorBinding` grammar, checked without trimming or case
/// folding.
fn admit_name(name: &str) -> Result<(), BindingError> {
    if name.is_empty()
        || name.len() > MAX_BINDING_NAME_BYTES
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-/.:".contains(&b))
    {
        return Err(BindingError::InvalidName);
    }
    Ok(())
}

/// The resolved identity format, versions 2 and 3.
fn admit_identity(identity: &str) -> Result<(), BindingError> {
    let digest = [
        "neuradix.deployment.resolved.v2:sha256:",
        "neuradix.deployment.resolved.v3:sha256:",
    ]
    .iter()
    .find_map(|prefix| identity.strip_prefix(prefix))
    .ok_or(BindingError::InvalidIdentity)?;
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(BindingError::InvalidIdentity);
    }
    Ok(())
}

/// Reviewed output configuration: hard range, slew rate and safe output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutputLimits {
    min: f64,
    max: f64,
    rate: f64,
    safe: f64,
}
impl OutputLimits {
    /// The rules of `ActuatorConfig::new`: finite ordered bounds, a finite
    /// nonnegative rate (units per second) and a finite safe output inside the
    /// bounds.
    pub fn new(min: f64, max: f64, rate: f64, safe: f64) -> Result<Self, BindingError> {
        if !min.is_finite()
            || !max.is_finite()
            || min > max
            || !rate.is_finite()
            || rate < 0.0
            || !safe.is_finite()
            || safe < min
            || safe > max
        {
            return Err(BindingError::InvalidOutputConfig);
        }
        Ok(Self {
            min,
            max,
            rate,
            safe,
        })
    }
    /// Lower hard bound.
    pub fn min(&self) -> f64 {
        self.min
    }
    /// Upper hard bound.
    pub fn max(&self) -> f64 {
        self.max
    }
    /// Slew rate in units per second.
    pub fn rate(&self) -> f64 {
        self.rate
    }
    /// Safe output.
    pub fn safe(&self) -> f64 {
        self.safe
    }
}

/// The driver a reviewer permitted for one actuator: the endpoint and hardware
/// identity its descriptor must report, and the receiver whose reservation
/// store issues its generations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermittedDriver {
    endpoint: String,
    hardware: String,
    receiver: ReceiverId,
}
impl PermittedDriver {
    /// Validate the endpoint and hardware identity names.
    pub fn new(endpoint: &str, hardware: &str, receiver: ReceiverId) -> Result<Self, BindingError> {
        admit_name(endpoint)?;
        admit_name(hardware)?;
        Ok(Self {
            endpoint: endpoint.to_owned(),
            hardware: hardware.to_owned(),
            receiver,
        })
    }
    /// The endpoint the driver must report.
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
    /// The hardware identity the driver must report.
    pub fn hardware(&self) -> &str {
        &self.hardware
    }
    /// The receiver every reservation token must carry.
    pub fn receiver(&self) -> ReceiverId {
        self.receiver
    }
}

/// One actuator edge a reviewer approved, with the values trusted setup must
/// find on the graph, on the driver and on each reservation token.
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewedActuator {
    source: String,
    target: String,
    port: String,
    mode: ExecutionMode,
    driver: PermittedDriver,
    limits: OutputLimits,
}
impl ReviewedActuator {
    /// Describe the reviewed edge `source -> target` carrying `port` (the
    /// contract reference exactly as the manifest writes it), its execution
    /// mode, its permitted driver and its output limits. Validates the names and
    /// the port only; [`ReviewedDeployment::bind`] checks them against the graph.
    pub fn new(
        source: &str,
        target: &str,
        port: &str,
        mode: ExecutionMode,
        driver: PermittedDriver,
        limits: OutputLimits,
    ) -> Result<Self, BindingError> {
        admit_name(source)?;
        admit_name(target)?;
        if port.is_empty() || port.len() > MAX_PORT_BYTES || port.chars().any(char::is_control) {
            return Err(BindingError::InvalidPort);
        }
        Ok(Self {
            source: source.to_owned(),
            target: target.to_owned(),
            port: port.to_owned(),
            mode,
            driver,
            limits,
        })
    }
    /// The commanding component (the edge's `from`).
    pub fn source(&self) -> &str {
        &self.source
    }
    /// The actuator component (the edge's `to`).
    pub fn target(&self) -> &str {
        &self.target
    }
    /// The contract reference the edge carries.
    pub fn port(&self) -> &str {
        &self.port
    }
    /// The execution mode the adapter, driver, leases, tokens and ports share.
    pub fn mode(&self) -> ExecutionMode {
        self.mode
    }
    /// The permitted driver.
    pub fn driver(&self) -> &PermittedDriver {
        &self.driver
    }
    /// The reviewed output limits.
    pub fn limits(&self) -> OutputLimits {
        self.limits
    }
}

/// A resolved deployment identity pinned by a reviewer, and the actuator edges
/// the reviewer approved. Built by trusted setup from its reviewed record; not
/// `Clone`, and [`bind`](Self::bind) consumes it.
#[derive(Debug)]
pub struct ReviewedDeployment {
    identity: String,
    actuators: Vec<ReviewedActuator>,
}
impl ReviewedDeployment {
    /// Check the identity format, the bound on the number of actuators and that
    /// no target, driver endpoint or hardware identity appears twice. Several
    /// actuators may share a receiver: each binding has its own store (C5).
    pub fn new(
        resolved_identity: &str,
        actuators: Vec<ReviewedActuator>,
    ) -> Result<Self, BindingError> {
        admit_identity(resolved_identity)?;
        if actuators.len() > MAX_REVIEWED_ACTUATORS {
            return Err(BindingError::TooManyActuators);
        }
        let mut targets = HashSet::new();
        let mut endpoints = HashSet::new();
        let mut hardware = HashSet::new();
        for actuator in &actuators {
            if !targets.insert(actuator.target.as_str()) {
                return Err(BindingError::DuplicateTarget);
            }
            if !endpoints.insert(actuator.driver.endpoint.as_str()) {
                return Err(BindingError::DuplicateDriver);
            }
            if !hardware.insert(actuator.driver.hardware.as_str()) {
                return Err(BindingError::DuplicateHardware);
            }
        }
        Ok(Self {
            identity: resolved_identity.to_owned(),
            actuators,
        })
    }
    /// The pinned resolved identity.
    pub fn identity(&self) -> &str {
        &self.identity
    }
    /// The reviewed actuators, in the order given.
    pub fn actuators(&self) -> &[ReviewedActuator] {
        &self.actuators
    }
    /// Compare the review with a validated report, all or nothing.
    ///
    /// Refuses with [`BindingError::NotResolved`] when the report has no
    /// resolved identity, [`BindingError::DeploymentChanged`] when it differs
    /// from the pinned one, and [`BindingError::PathNotDeclared`] when a
    /// reviewed actuator matches no declared actuator path (same source, target
    /// and port reference), and [`BindingError::AmbiguousPath`] when another
    /// declared path has the same source, target and resolved identifier. Each
    /// binding's holder is the source component and its capability the port's
    /// resolved `namespace/name` identifier.
    pub fn bind(self, report: &GraphReport) -> Result<BoundDeployment, BindingError> {
        let Some(identity) = report.resolved_identity() else {
            return Err(BindingError::NotResolved);
        };
        if identity != self.identity {
            return Err(BindingError::DeploymentChanged);
        }
        let paths = report.actuator_paths();
        let declared = |reviewed: &ReviewedActuator, path: &DeclaredActuatorPath| {
            path.source() == reviewed.source
                && path.target() == reviewed.target
                && path.port().reference == reviewed.port
        };
        let mut slots = Vec::with_capacity(self.actuators.len());
        for reviewed in &self.actuators {
            // A valid graph has at most one connection per (source, target, port).
            let Some(path) = paths.iter().find(|p| declared(reviewed, p)) else {
                return Err(BindingError::PathNotDeclared(reviewed.target.clone()));
            };
            // The binding below names the identifier, not the reference: no
            // other edge may resolve to the same holder, target and capability.
            let aliases = paths.iter().filter(|p| {
                p.source() == path.source()
                    && p.target() == path.target()
                    && p.port().identifier == path.port().identifier
            });
            if aliases.count() > 1 {
                return Err(BindingError::AmbiguousPath(reviewed.target.clone()));
            }
            let binding = ActuatorBinding::new(
                &reviewed.source,
                &path.port().identifier,
                &reviewed.driver.endpoint,
                reviewed.mode,
            )
            .map_err(BindingError::Permission)?;
            slots.push((
                reviewed.target.clone(),
                Some(DeploymentBinding {
                    path: path.clone(),
                    binding,
                    driver: reviewed.driver.clone(),
                    limits: reviewed.limits,
                }),
            ));
        }
        let unreviewed = paths
            .iter()
            .filter(|p| !self.actuators.iter().any(|r| declared(r, p)))
            .cloned()
            .collect();
        Ok(BoundDeployment {
            identity: self.identity,
            slots,
            unreviewed,
        })
    }
}

/// A review that matched its graph: one [`DeploymentBinding`] per reviewed
/// actuator, each handed out once.
#[derive(Debug)]
pub struct BoundDeployment {
    identity: String,
    slots: Vec<(String, Option<DeploymentBinding>)>,
    unreviewed: Vec<DeclaredActuatorPath>,
}
impl BoundDeployment {
    /// The pinned resolved identity, equal to the report's.
    pub fn identity(&self) -> &str {
        &self.identity
    }
    /// Take the binding for a reviewed target. [`BindingError::NotReviewed`]
    /// for any other component, whatever its role or name;
    /// [`BindingError::AlreadyBound`] on a second call.
    pub fn take(&mut self, target: &str) -> Result<DeploymentBinding, BindingError> {
        let (_, slot) = self
            .slots
            .iter_mut()
            .find(|(t, _)| t == target)
            .ok_or(BindingError::NotReviewed)?;
        slot.take().ok_or(BindingError::AlreadyBound)
    }
    /// Declared actuator paths that no reviewed actuator names, for
    /// diagnostics. No binding is made for them; one into a reviewed target
    /// has another source or another contract identifier than its binding.
    pub fn unreviewed_paths(&self) -> &[DeclaredActuatorPath] {
        &self.unreviewed
    }
}

/// One reviewed actuator edge matched to its declared path. Not `Clone`; only
/// [`BoundDeployment::take`] produces it, and [`BoundActuator::new`] consumes it.
///
/// ```compile_fail
/// use neuradix_actuator_binding::DeploymentBinding;
/// fn copy(binding: &DeploymentBinding) -> DeploymentBinding {
///     <DeploymentBinding as Clone>::clone(binding)
/// }
/// ```
///
/// ```compile_fail
/// use neuradix_actuator_binding::DeploymentBinding;
/// fn forge(other: DeploymentBinding) -> DeploymentBinding {
///     DeploymentBinding { limits: other.limits(), ..other }
/// }
/// ```
#[derive(Debug)]
pub struct DeploymentBinding {
    path: DeclaredActuatorPath,
    binding: ActuatorBinding,
    driver: PermittedDriver,
    limits: OutputLimits,
}
impl DeploymentBinding {
    /// The declared path: deployment identity, source, target, node and its
    /// compute target, resolved port and delay.
    pub fn path(&self) -> &DeclaredActuatorPath {
        &self.path
    }
    /// The A04 binding: holder (the source component), capability (the port's
    /// contract identifier), driver endpoint and mode. Leases name its holder
    /// and capability.
    pub fn actuator_binding(&self) -> &ActuatorBinding {
        &self.binding
    }
    /// The key to open the reservation store with: the reviewed receiver and
    /// the A04 binding key.
    pub fn reservation_key(&self) -> ReservationKey {
        ReservationKey::new(self.driver.receiver, self.binding.reservation_key())
    }
    /// The permitted driver.
    pub fn driver(&self) -> &PermittedDriver {
        &self.driver
    }
    /// The reviewed output limits.
    pub fn limits(&self) -> OutputLimits {
        self.limits
    }
}

/// A driver that also reports a fixed hardware identity, such as a board serial
/// or a device path the deployment owns. Checked once at construction, like the
/// endpoint and mode: a trusted descriptor, not attestation.
pub trait IdentifiedDriver: ActuatorDriver {
    /// The hardware identity this driver writes to.
    fn hardware_identity(&self) -> &str;
}

/// A host actuator adapter built from a [`DeploymentBinding`]. Strict in every
/// mode: it installs only reserved generations from the reviewed receiver.
/// Exposes the trusted control plane and single-use ports, never the adapter or
/// the driver.
///
/// ```compile_fail
/// use neuradix_actuator_binding::{BoundActuator, IdentifiedDriver};
/// fn escape<D: IdentifiedDriver>(bound: BoundActuator<D>) {
///     let _adapter = bound.adapter;
/// }
/// ```
///
/// There is no grant of a ready-made permission:
///
/// ```compile_fail
/// use neuradix_actuator_binding::{BoundActuator, IdentifiedDriver};
/// use neuradix_safety::actuator::DriverPermission;
/// use neuradix_time::Timestamp;
/// fn install<D: IdentifiedDriver>(bound: &mut BoundActuator<D>, p: DriverPermission, t: Timestamp) {
///     let _ = bound.grant(p, t);
/// }
/// ```
pub struct BoundActuator<D: IdentifiedDriver> {
    adapter: ActuatorAdapter<D>,
    binding: DeploymentBinding,
}
impl<D: IdentifiedDriver> BoundActuator<D> {
    /// Admit `driver` for `binding`: its hardware identity must equal the
    /// reviewed one ([`BindingError::HardwareMismatch`]), and its endpoint and
    /// mode the binding's (`Permission(BindingMismatch)`,
    /// `Permission(ModeMismatch)`). No I/O; a refusal drops the binding and the
    /// driver unused. Setup must grant or tick to establish the safe output.
    pub fn new(binding: DeploymentBinding, driver: D) -> Result<Self, BindingError> {
        if driver.hardware_identity() != binding.driver.hardware {
            return Err(BindingError::HardwareMismatch);
        }
        let limits = binding.limits;
        let config = ActuatorConfig::new(
            binding.binding.clone(),
            limits.min,
            limits.max,
            limits.rate,
            limits.safe,
        )
        .map_err(BindingError::Permission)?;
        let adapter =
            ActuatorAdapter::new_reserved(config, driver).map_err(BindingError::Permission)?;
        Ok(Self { adapter, binding })
    }
    /// The deployment binding this actuator was built from.
    pub fn binding(&self) -> &DeploymentBinding {
        &self.binding
    }
    /// Install the A04 grant for this binding: `reservation` must carry the
    /// reviewed receiver ([`BindingError::ReceiverMismatch`]), then
    /// [`DriverPermission::reserved`] checks the lease's holder, capability and
    /// timeline and the token's binding key and generation, and
    /// [`ActuatorAdapter::grant`] checks control time and a strictly greater
    /// generation. A refusal consumes the token, changes no state and makes no
    /// driver call; success writes the safe output at once.
    pub fn grant(
        &mut self,
        lease: AuthorityLease,
        reservation: ReservedGeneration,
        now: Timestamp,
    ) -> Result<DispatchReport, BindingError> {
        if reservation.key().receiver() != self.binding.driver.receiver {
            return Err(BindingError::ReceiverMismatch);
        }
        let permission =
            DriverPermission::reserved(self.binding.binding.clone(), lease, reservation)
                .map_err(BindingError::Permission)?;
        self.adapter
            .grant(permission, now)
            .map_err(BindingError::Permission)
    }
    /// [`ActuatorAdapter::renew`].
    pub fn renew(&mut self, expires: Timestamp, now: Timestamp) -> Result<(), PermissionError> {
        self.adapter.renew(expires, now)
    }
    /// [`ActuatorAdapter::revoke`]: writes the safe output at once; a later
    /// grant needs a strictly greater generation.
    pub fn revoke(&mut self, now: Timestamp) -> DispatchReport {
        self.adapter.revoke(now)
    }
    /// [`ActuatorAdapter::shutdown`]: terminal.
    pub fn shutdown(&mut self, now: Timestamp) -> DispatchReport {
        self.adapter.shutdown(now)
    }
    /// [`ActuatorAdapter::port`]: `mode` is where the input comes from, set by
    /// trusted composition. A port whose mode differs from the binding's
    /// dispatches only the safe output.
    pub fn port(&mut self, mode: ExecutionMode, now: Timestamp) -> ActuatorPort<'_, D> {
        self.adapter.port(mode, now)
    }
    /// [`ActuatorAdapter::last_accepted_at`].
    pub fn last_accepted_at(&self) -> Option<Timestamp> {
        self.adapter.last_accepted_at()
    }
    /// [`ActuatorAdapter::driver_fault`].
    pub fn driver_fault(&self) -> Option<DriverError> {
        self.adapter.driver_fault()
    }
}
