# WP-A08: Binding a validated graph to runtime authority

**Status:** built in milestone step M02.06 and integrated on `main` at `5d616ce`
([PR #47](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/47)); post-merge `main`
CI run 49785917447 passed. The independent Runtime review is pending. Software
only: no scheduler, board or physical driver is involved. WP-A08 stays partial. Proposed owner:
Contracts/runtime. Proposed independent reviewer: Runtime ([M01 decision record, section
7](../product/M01-Decision-Record.md#7-proposed-owners-and-independent-reviews-for-the-a-packages)).
No role holder is confirmed.

**Rule 2.** The Runtime role has no M02 change of its own, so this step alters none of the
reviewer's work.

Plan reference: [WP-A08](../Neuradix_Implementation_Plan_v0.4.md#wp-a08). Acceptance traced: "A
component labelled Safety cannot acquire actuator access from its label alone", "Changing a resolved
schema changes deployment identity" and "A legal delayed control loop validates; an unqualified
instantaneous cycle fails", for the binding path only. The primary risk the plan names,
"declarative adjacency checks being treated as actuator-path enforcement", is what this step
addresses: the graph's checks stay declarations, and authority still comes only from an A04 grant.

## The gap this step closes

Before this step the graph and the actuator adapters were separate. A valid graph proved a one-hop
adjacency check on manifest labels (`actuator-authority-bypass`: only a component with the role
`safety` may command a component with the role `actuator`) and produced a resolved identity. The
[host adapter](WP-A08-Actuator-Permission-Binding.md) took an `ActuatorBinding` of four names
(holder, capability, driver endpoint and mode) from trusted setup, which had no defined way to
derive them from a reviewed graph. Nothing tied the bound actuator to the deployment a reviewer
approved: the same names could be bound for a changed deployment, another destination or another
device.

## Design

A new host crate, `neuradix-actuator-binding`, joins three inputs. None confers access on its own.

1. **The graph.** `GraphReport::actuator_paths()` (new in `neuradix-graph`) lists every connection
   whose consumer has the manifest role `actuator`, as a `DeclaredActuatorPath`: the resolved
   identity, source, target, the target's node and its compute target, the resolved contract on the
   edge (the port) and the declared delay. Paths exist only when the report has a resolved identity,
   so only for a valid graph checked against a contract registry. They are sorted by target, source
   and contract reference. The type has private fields and no public constructor; it is
   declarations, not authority.
2. **The reviewed deployment.** Trusted setup builds a `ReviewedDeployment` from its reviewed
   record: the resolved identity the reviewer pinned and, for each approved actuator, a
   `ReviewedActuator` naming the edge (source, target and port, which fix the direction), the
   execution mode, a `PermittedDriver` (driver endpoint, hardware identity and reservation receiver)
   and the output limits.
3. **The driver.** An `IdentifiedDriver` reports a fixed endpoint, mode and hardware identity.

The trusted path is:

1. `ReviewedActuator::new` and `PermittedDriver::new` check the name grammar of `ActuatorBinding`
   for the source, target, driver endpoint and hardware identity, and `ReviewedActuator::new` the
   port bound. `ReviewedDeployment::new` then checks the identity format (a resolved `v2` or `v3`
   identity only; a declared identity does not cover schemas or layouts), at most 64 actuators and
   that no target, driver endpoint or hardware identity appears twice.
2. `ReviewedDeployment::bind(report)` is all or nothing. It refuses an unresolved report
   (`NotResolved`), a resolved identity other than the pinned one (`DeploymentChanged`) and a
   reviewed actuator that matches no declared path by source, target and contract reference
   (`PathNotDeclared`). Each binding's holder is the source component, its capability the port's
   resolved `namespace/name` identifier, its driver the reviewed endpoint and its mode the reviewed
   mode. Because the capability names the identifier and not the version, `bind` also refuses a
   review when another declared path has the same source and target and resolves to the same
   identifier: another version, an unversioned reference or another spelling of the same contract
   (`AmbiguousPath`). Declared paths that no reviewed actuator names are listed as unreviewed and get
   no binding; one into a reviewed target has another source or another contract identifier.
3. `BoundDeployment::take(target)` hands out each reviewed binding once (`NotReviewed` for any other
   component, `AlreadyBound` on a second call). A `DeploymentBinding` is neither `Clone` nor
   constructible outside the crate.
4. `BoundActuator::new(binding, driver)` refuses a driver whose hardware identity differs
   (`HardwareMismatch`), then builds `ActuatorConfig` and `ActuatorAdapter::new_reserved`, which
   refuse another endpoint (`BindingMismatch`) or mode (`ModeMismatch`). The adapter and driver stay
   private; the bound actuator exposes the control plane (grant, renew, revoke, shutdown) and
   single-use ports.
5. `BoundActuator::grant(lease, reservation, now)` is the only grant. It refuses a token reserved
   for another receiver than the reviewed one (`ReceiverMismatch`), then forms
   `DriverPermission::reserved` for exactly the bound binding (the A04 check of holder, capability,
   timeline, binding key and generation) and installs it (control time, strictly greater
   generation). It cannot take an unreserved or ready-made permission.

The receiver check closes, on this path, the gap that the embedded A04 tests record as E23:
`DriverPermission::reserved` compares the token's binding key and generation but not its receiver.
`DeploymentBinding::reservation_key()` gives trusted setup the key to open the store with.

### Alternatives considered

| Option | Why not chosen |
|---|---|
| Put the binding into `neuradix-graph` | The graph depends only on contracts (architecture rule); it would gain `safety` and `time`, and simulation and replay tools that read graphs would reach the adapter |
| Put it into `neuradix-safety` or the runtime | Safety would gain `graph`, and the runtime `graph` and `safety`, against their dependency rules; every user of the adapter would get the binding path whether reviewed or not. A separate crate keeps the path opt-in and lets the architecture test refuse every other user |
| Scope the A04 `BindingKey` or `ActuatorBinding` with the deployment identity | Changes a safety API and the pinned `BindingKey` goldens, and needs one reservation store per deployment; recorded as a residual below for design review |
| A CLI command or an example program that binds | No reviewed-deployment format exists yet (it belongs to the WP-B02 lock manifest), so neither is added |

## Refusals and the review focus

Each row of the A08 review focus in the M01 decision record maps to the refusal and the scenario in
`crates/actuator-binding/tests/binding.rs` that shows it; the first row (a valid instrumented driver,
from the step's verify list) and the last (review input) are additions to that focus. Every refusal changes no adapter state and
makes no driver write with a requested value.

| Review focus | Input | Refusal | Scenario |
|---|---|---|---|
| A valid instrumented driver | The reference deployment, reviewed and pinned; matching driver; reserved grant | Binds; the safe output on grant, then the commanded value within the reviewed range (both bounds) and slew rate | `valid_instrumented_driver` |
| A changed configuration is refused | Changed component configuration (actuator or safety), node target, added delay, moved component, changed component role, or a changed resolved schema under the same reference and version | `DeploymentChanged`; re-pinning the new identity binds | `changed_configuration_is_refused` |
| | A report without a registry, or an invalid graph | `NotResolved` | same, and `label_only_claim_confers_nothing` |
| A substituted destination is refused | A driver for another endpoint | `Permission(BindingMismatch)` | `substituted_destination_is_refused` |
| | A driver for another device, or two reviewed actuators with swapped drivers | `HardwareMismatch` | same |
| | A review naming another target, the reversed direction, another source (a component without the safety role, an undeclared name such as `Safety`, or a second component with the role `safety` and no edge into the target), another port version or spelling, or a non-actuator target | `PathNotDeclared` | same |
| | A token reserved for another actuator's binding | `Permission(ReservationMismatch)` | same |
| | A token for this binding from another receiver's store | `ReceiverMismatch` | same |
| | A second edge from the reviewed source into the reviewed target on an unversioned reference, a padded spelling or another version of the same contract | `AmbiguousPath`; an edge on another contract stays unreviewed and the reviewed edge binds | same |
| The wrong mode is refused | A live review with a simulation or replay driver, or the reverse | `Permission(ModeMismatch)` | `wrong_mode_is_refused` |
| | A lease on a simulation or replay timeline; a grant at a simulation or replay time | `Permission(ModeMismatch)` | same |
| | A token reserved for the simulation binding of the same edge | `Permission(ReservationMismatch)` | same |
| Simulated and replayed inputs cannot reach physical dispatch | A simulation or replay port on a live actuator; a live port carrying a command stamped on another clock | The port is refused, or the gate rejects with `UnsupportedClockRelationship`; only the safe output is written | `simulated_and_replayed_inputs_never_dispatch` |
| A revoked grant is refused | Commands after revocation; renewal; the same generation from another store image | The safe output; `NotGranted`; `Permission(Session(ReusedGeneration))`; only a newer reserved generation restores dispatch | `revoked_grant_is_refused` |
| A label or role confers no access | A second component called `Safety` with the role `safety` and its own edge into the thruster; a lease naming it, with its own or the bound token; its commands after the reviewed grant | Its path is unreviewed and unbound; `take` gives `NotReviewed`; `Permission(BindingMismatch)`; the gate rejects with `UnknownBinding`; only the safe output is written. Without the role the graph fails `actuator-authority-bypass` and nothing binds | `label_only_claim_confers_nothing` |
| Delayed-edge validation is kept; instantaneous cycles are rejected | A delayed loop through the safety component; the same loop undelayed; a delayed edge into the actuator | The delayed loop validates with a `v3` identity and binds; the undelayed loop fails `prohibited-cycle`, has no resolved identity and gives `NotResolved` whatever was pinned; the delayed edge binds and records its delay | `delayed_edges_bind_and_instantaneous_cycles_do_not`, and `crates/graph/tests/actuator_paths.rs` |
| Review input is validated | Malformed identities (including a declared one), names, ports, limits; duplicates; more than 64 actuators; a second `take` | `InvalidIdentity`, `InvalidName`, `InvalidPort`, `InvalidOutputConfig`, `DuplicateTarget`, `DuplicateDriver`, `DuplicateHardware`, `TooManyActuators`, `AlreadyBound` | `review_is_validated_and_bindings_are_taken_once` |

The graph tests in `crates/graph/tests/actuator_paths.rs` show that paths need a resolved identity,
list every actuator edge and nothing else in a stable order whatever the manifest order, and drop an
edge when its target loses the role; and that an actuator on an empty node name makes the graph
invalid rather than leaving its edge out of the paths.

## Compatibility

- No resolved or declared identity preimage changes; the `v2` and `v3` pins in
  `crates/graph/tests/resolved_identity.rs` and `delayed_feedback.rs` pass unchanged. The CLI
  `graph.validate` envelope and keys are unchanged; the paths are not printed.
- `GraphReport` gains a private field and an accessor; it has no public constructor, so no caller
  breaks.
- A component with `node: ""` was accepted: the unknown-node check skipped empty names, so the
  component was placed on no declared node, against RFC-0019's placement rule. It is now reported
  as `missing-field`, like an absent node. No fixture or example uses it; a manifest that did must
  name a declared node. Valid graphs and their identities are unchanged.
- `neuradix-safety`, `neuradix-command-core` and the embedded adapter are unchanged. Existing callers
  of `ActuatorAdapter` keep working; the binding path is opt-in and adds no migration.
- The workspace gains one package. The architecture test gives it a rule (`graph`, `safety`, `time`),
  refuses any package, examples included, that depends on it by any dependency kind unless listed
  (none is), and checks that the simulation, recording, runtime and studio crates cannot reach it or
  `safety` through the rules at any depth. The CLI, which hosts the replay commands, and the example
  packages may use `safety` directly: the `auv-depth-sim`, `minimal-depth-stream` (record and
  replay) and `python-worker` examples do, and the rules check no other example dependency. For them the adapter's mode and reservation
  checks, not the dependency rules, keep simulated and replayed inputs off a live driver.

## Trust assumptions and residuals

- **The review is not authenticated.** `ReviewedDeployment` is a trusted-setup input, not a
  signature or approval record. Its stored format belongs to the WP-B02 lock manifest (reserved slot
  RFC-0023) and is not fixed here.
- **Descriptors are not attestation.** Endpoint, mode and hardware identity are trusted driver
  descriptors checked once at construction, and the receiver is the identity setup opened the store
  with. No physical device is qualified (WP-B04 and WP-B05).
- **Binding keys are not scoped to the deployment.** A token or lease for the same holder,
  capability, driver and mode under another reviewed deployment fits the A04 check. Trusted setup
  must mint leases and tokens only for the bound actuator's binding and reservation key. Scoping the
  key needs a safety API change and is left to design review.
- **No endpoint registry.** Nothing stops trusted setup from binding one physical endpoint twice in
  two bound deployments; uniqueness is checked within one review only.
- **A wrong-mode port writes the safe output.** This is the adapter's existing safing: the requested
  value is never written, but the reviewed safe output is.
- **No execution.** No scheduler instantiates the graph or enforces its delays (WP-B07); the paths
  do not prove that runtime messages follow the declared edges.
- **Host only.** The embedded adapter is not bound to a graph.
- **No CLI or example.** Until the reviewed-deployment format exists there is no command that binds.

## Verification

Recorded in [Delivery-Status, M02.06](Delivery-Status.md#m0206--wp-a08--bind-a-validated-graph-to-runtime-authority).
