//! Declared command edges into actuator components, as evidence for trusted setup.
//!
//! A [`DeclaredActuatorPath`] names one connection `source -> target` whose
//! target has the manifest role `actuator`, in a deployment that validated
//! against a contract registry. It carries the facts that the deployment's
//! resolved identity covers: the destination component and the node it is
//! placed on, the resolved contract on the edge (its port), the direction and
//! the declared delay.
//!
//! These are declarations, not authority. Roles are manifest labels, a valid
//! graph only proves the one-hop `actuator-authority-bypass` adjacency check,
//! and nothing here names a driver, hardware identity or execution mode. Trusted
//! setup compares a path with a reviewed deployment before it builds any
//! actuator binding; see `neuradix-actuator-binding`.

use crate::{ConnectionDelay, ResolvedContract};

/// One declared command edge into a component with the manifest role
/// `actuator`, from a valid deployment with a resolved identity.
///
/// Only validation builds it, and only when the report has a resolved
/// identity: the fields are private and there is no public constructor. Each
/// example below compiles only if that changes.
///
/// ```compile_fail
/// fn relabel(path: &mut neuradix_graph::DeclaredActuatorPath) {
///     path.source = String::from("Safety");
/// }
/// ```
///
/// ```compile_fail
/// use neuradix_graph::DeclaredActuatorPath;
/// fn forge(path: &DeclaredActuatorPath) -> DeclaredActuatorPath {
///     DeclaredActuatorPath::new(
///         path.resolved_identity(),
///         "Safety",
///         path.target(),
///         (path.node(), path.node_target()),
///         path.port().clone(),
///         path.delay(),
///     )
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredActuatorPath {
    resolved_identity: String,
    source: String,
    target: String,
    node: String,
    node_target: String,
    port: ResolvedContract,
    delay: ConnectionDelay,
}

impl DeclaredActuatorPath {
    pub(crate) fn new(
        resolved_identity: &str,
        source: &str,
        target: &str,
        node: (&str, &str),
        port: ResolvedContract,
        delay: ConnectionDelay,
    ) -> Self {
        Self {
            resolved_identity: resolved_identity.to_owned(),
            source: source.to_owned(),
            target: target.to_owned(),
            node: node.0.to_owned(),
            node_target: node.1.to_owned(),
            port,
            delay,
        }
    }
    /// The resolved identity of the deployment this edge belongs to.
    pub fn resolved_identity(&self) -> &str {
        &self.resolved_identity
    }
    /// The producing component (`from`). On a valid graph its manifest role is
    /// `safety`; that label is a declaration, not an authenticated authority.
    pub fn source(&self) -> &str {
        &self.source
    }
    /// The destination component (`to`), whose manifest role is `actuator`.
    pub fn target(&self) -> &str {
        &self.target
    }
    /// The node the destination component is placed on.
    pub fn node(&self) -> &str {
        &self.node
    }
    /// That node's declared compute target, such as `linux-aarch64`. A compute
    /// target, not a hardware identity.
    pub fn node_target(&self) -> &str {
        &self.node_target
    }
    /// The resolved contract the edge carries: the destination's command port.
    pub fn port(&self) -> &ResolvedContract {
        &self.port
    }
    /// The declared delay. Offline only: no scheduler enforces it (WP-B07).
    pub fn delay(&self) -> ConnectionDelay {
        self.delay
    }
}
