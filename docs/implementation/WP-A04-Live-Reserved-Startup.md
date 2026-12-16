# WP-A04: Reserved permissions from the first live grant

**Status:** built in milestone step M02.05, based on `main` at `01ea453` (the PR #45 merge), and
integrated on `main` at `da84f66` ([PR #46](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/46));
`main` CI run 49768808183 passed. The independent Embedded review is pending. Software only: no board, store hardware
or physical response is involved. WP-A04 stays partial. Proposed owner: Safety/runtime. Proposed
independent reviewer: Embedded ([M01 decision record, section
7](../product/M01-Decision-Record.md#7-proposed-owners-and-independent-reviews-for-the-a-packages)).
No role holder is confirmed.

**Rule 2 overlap.** The Embedded role's own M02 change, M02.04, also changed five files that this
step changes: `docs/Neuradix_Implementation_Plan_v0.4.md`, `docs/implementation/Delivery-Status.md`,
`docs/implementation/WP-A03-Device-Conformance-Vectors.md`,
`docs/implementation/Gate-A-Embedded-Wire-and-ABI.md` and
`docs/implementation/WP-A01-Tool-Prerequisites.md`. In M02.04's text this step only changes its
status to integrated at `01ea453` (PR #45), records its CI and review runs and replaces the
next-step paragraph; it changes no M02.04 code, fixture or technical claim. Its other edits to the
plan and Delivery-Status add M02.05's own entries. M02.04 is integrated, so this step alters no
pending change of the reviewer's, although M02.04's own independent review is still open. The
Embedded reviewer declares the overlap and, on this reading of rule 2, can still take the review;
the platform lead can assign another reviewer if they read it otherwise.

Plan reference: [WP-A04](../Neuradix_Implementation_Plan_v0.4.md#wp-a04-trusted-command-evaluation-and-finite-limits).
Acceptance traced: "Tests cover reboot/lease epoch" and ACC-05 "old leases cannot be resurrected",
at software level only. [WP-A04.4](WP-A04.4-Generation-Reservation.md) built the durable generation
reservation and made it opt-in; this step makes it mandatory for live adapters, which WP-A04.4
deferred.

## The gap this step closes

On `main` at `01ea453`, `ActuatorAdapter::new` set `reservations_required` to `false` in every
mode, on both the host adapter (`crates/safety/src/actuator.rs`) and the embedded adapter
(`crates/embedded-core/src/actuator.rs`). A live adapter therefore accepted an unreserved
permission (`DriverPermission::new`) as its first grant, wrote the safe output, and then drove the
driver with commanded values. Only a later reserved grant latched the adapter to reserved
permissions, and the latch lived in memory only. The consequences, each reproduced at `01ea453`:

- **First grant.** A live adapter granted generation 1 without a reservation and wrote `[0.0, 0.05]`
  (host) and `[0.0, 0.4]` (embedded) to the driver; `requires_reserved_generations()` stayed false.
- **Restart downgrade.** A reconstructed `new()` adapter had no latch, so after a reserved boot it
  accepted a lower, unreserved generation and drove the driver; a replayed command from an earlier
  boot with the same generation was accepted (the ACC-05 hazard).
- **Squatting.** An unreserved grant at exactly the first value a provisioned reserver issues made
  that reserved grant fail with `ReusedGeneration` and used up its token; under the WP-A04.4
  fail-closed startup routing that boot stopped. An unreserved grant at `u128::MAX` made every later
  reserved grant on that adapter fail.

## Rule

`ExecutionMode::requires_reserved_generations()` in `neuradix-command-core` states the rule once
for both adapters. It is an exhaustive match, so a new mode must choose its rule there:

| Mode | `ActuatorAdapter::new` on host and embedded |
|---|---|
| `Live` | Strict from construction. Every grant, including the first, must carry a permission made by `DriverPermission::reserved` from a `ReservedGeneration` token. Anything else is refused with `ReservationRequired`, before the control-time and generation checks, with no state change and no driver call. There is no unreserved live path. |
| `Simulation`, `Replay` | The offline compatibility path, unchanged. Unreserved permissions are accepted until the first successful reserved grant, which latches the adapter to reserved permissions for its lifetime. |

`ActuatorAdapter::new_reserved` is unchanged: strict in every mode. For a live binding it now
behaves exactly like `new`; for an offline binding it opts out of the compatibility path.

The grant check order is unchanged on both adapters: shutdown or driver fault, binding, mode,
reservation requirement, control time, generation. A failed grant changes no state and makes no
driver call. Construction still performs no I/O, and a tick before any grant still writes the safe
output, so the local fallback before and after a refused grant is preserved. Renewal needs no token,
because it cannot change the generation.

## Public paths

Every public path that can install authority or reach a driver, after this step. "Live" means an
adapter whose binding and driver declare `ExecutionMode::Live`.

| Path | Host `neuradix_safety::actuator` | Embedded `neuradix_embedded_core` | Reaches a live driver without a reservation? |
|---|---|---|---|
| Binding and configuration | `ActuatorBinding::new`, `ActuatorConfig::new` | `ActuatorBinding::new`, `Limits` | No: describe a binding, grant nothing |
| Construction | `ActuatorAdapter::new`, `new_reserved` | `ActuatorAdapter::new`, `new_reserved` | No: no I/O; live adapters are strict from here |
| Unreserved permission | `DriverPermission::new` | `DriverPermission::new` | No: a live adapter refuses it at `grant` (`ReservationRequired`) |
| Reserved permission | `DriverPermission::reserved` | `DriverPermission::reserved` | Not applicable: requires a token whose key matches the binding (mode included) and whose generation equals the lease's, otherwise `ReservationMismatch` |
| Installation | `ActuatorAdapter::grant` | `ActuatorAdapter::grant` | No: the reservation check precedes control time, generation and every driver call |
| Renewal, revocation, shutdown | `renew`, `revoke`, `shutdown` | `renew`, `revoke`, `shutdown` | No: renew extends the installed (reserved) lease only; revoke and shutdown write the safe output |
| Ingress | `port(mode, now).tick(input)` | `port(mode, now).tick(input)` | No: without an installed grant a tick writes the safe output only |
| Reservation | `neuradix_safety::reservation` re-exports `neuradix_command_core::reservation`: `GenerationReserver::{open, reserve, reserve_from_window, status, into_store}`, `ReservedGeneration` (not `Clone` or `Copy`, consumed by one permission), `provision` behind the non-default `provisioning` feature, and the Unix `FileReservationStore` | The same re-export, without a host store | Tokens come only from a reserver over a provisioned store |

Surfaces below the adapters own no driver and are not enforced, as before: `SafetyGate`,
`LeaseTable`, `CommandGate`, `PropulsionNode`, `AuthorityLease::new` and `Generation::new`. A caller
that forwards their selected scalars to a raw driver bypasses reservation entirely; WP-A08 already
requires such integrations to migrate to the owned adapters.

## Migration

The API change is additive (`ExecutionMode::requires_reserved_generations`); no signature changes
and no error variant is added. The behaviour change is for live adapters built with `new`:

| Caller | Before | After | Migration |
|---|---|---|---|
| Live, `new` with `DriverPermission::new` | Accepted until a reserved grant | `grant` returns `ReservationRequired`; the driver is not called | Follow the reserved startup routing in [WP-A04.4](WP-A04.4-Generation-Reservation.md#normative-rules) ("Startup error routing"): construct, tick with `None`, `open`, `reserve`, `DriverPermission::reserved`, `grant`, then enable ingress. `crates/safety/examples/reserved_startup.rs` shows the host calls |
| Live, `new_reserved` | Strict | Strict | None |
| Live, `new` with reserved permissions only | Accepted; latched after the first | Accepted; strict from construction | None, except that `requires_reserved_generations()` is now true before the first grant |
| Simulation or Replay, `new` | Unreserved accepted until the first reserved grant | Unchanged | None |
| Storage-less or remote live receivers | Stayed on legacy `new()` with the WP-A04.2 obligation documented as theirs | Unsupported in Live | Supply a store meeting contract C1 to C8 on the receiver, or run in Simulation or Replay. Adding an unreserved live path needs design review |
| Deployments with earlier unreserved live history | Not applicable | Reserved values could equal a generation activated earlier | Provision with `ProvisionGuards::prior_high_water` above the legacy maximum and open the first reserved boot with `RollbackDefense::Witness(legacy_max)`, as the WP-A04.4 provisioner protocol requires |

In-repository callers changed by this step:

- `examples/embedded-actuator-target`: the firmware harness drops `setup` and `install`, the
  unreserved live path; `setup_reserved`, `open_reserver`, `reserve_and_install` and
  `replace_from_window` remain. `tools/ci/mcu_actuator.sh` lists symbol sizes without them.
- `crates/safety/examples/guarded_actuator.rs`: shows a live adapter refusing an unreserved
  permission before any driver call, then runs its walkthrough on the offline path.
- Test fixtures that used unreserved live grants now use reserved tokens on live adapters, so the
  freshness, watchdog, slew, fallback, fault and shutdown regressions still run in Live mode.
  Tests of the offline latch moved to Simulation adapters. See [Tests](#tests).

## Trust assumptions and residuals

- "Live" is a trusted descriptor: the binding's mode and the driver's declared `mode()`, checked
  equal at construction. It is not hardware attestation. A live output wrapped in a driver that
  declares `Simulation` bypasses the rule; this needs Simulation-domain leases and control times,
  and remains a trusted-composition obligation.
- The first grant on a fresh adapter has no earlier generation to compare with, so a stale spare
  token is accepted there (E18, characterised). Drop older spares on every activation.
- Tokens do not carry a receiver identity check in the adapter (E23, characterised).
- A token proves that the reserver committed the value, not that the store is durable: the
  example's `VolatileTestSlots` are not durable, and `RollbackDefense::Unprotected` for Live
  needs C8 controls.
- Direct gate users listed under [Public paths](#public-paths) are not enforced.
- A `FileReservationStore` handle locks its directory, and a child process forked while the handle
  is open keeps that lock until it execs. A host process that spawns children while it opens its
  store can therefore see a transient `Locked` on a later open, which fails closed. This is an
  availability effect of WP-A04.4's store, not an authority path; the M02.05 review found it
  through the host test harness, which now serialises store handles with child spawns.

## Tests

Every scenario runs on `ActuatorAdapter::new` with a live binding unless stated. Each refusal
asserts zero driver calls from the refused call and, where the API shows it, unchanged status,
generation and latch. Two pairs check that a refusal leaves the gate alone. Before any lease is
installed, H15 and E24 refuse a grant at a later control time and then grant at an earlier one. With
a lease installed, H17 and E26 refuse at a time later than the next idle tick, which must still hold
the accepted output and acceptance time. A refusal that inhibited the gate or advanced its
evaluation clock, before or after a lease is installed, therefore fails a test on each adapter. Host
tests are in `crates/safety/tests/reservation.rs` and embedded tests in
`crates/embedded-core/tests/reservation.rs`, unless another file is named.

| Scenario in the brief | Host | Embedded |
|---|---|---|
| Ordinary first grant (generation 1, the first value an epoch-1 reserver issues, and `u128::MAX`) is refused; the refused value can still be reserved and granted afterwards | H15; `tests/actuator.rs` `configuration_and_capacity` | E24; the MCU harness test `live_new_refuses_unreserved_first_grant` |
| Valid reserved grant: one safe write, then a command accepted and written | H16 | E25; the harness `target_shaped_sequence` |
| Later downgrade: an unreserved grant after a reserved one, and after revoke; renewal needs no token | H17 | E26 |
| Reused or stale generation; a token for another binding, for Simulation, or for another generation than the lease | H18 | E27 |
| Failed persistence: a store write fault, no token, the adapter stays without permission and an unreserved fallback is refused | H19 | E28 |
| Restart over the same store: unreserved regrant and replayed commands refused; a newer reserved grant succeeds | H20 (two processes, `FileReservationStore`), with H10 | E29 (`FaultStore::reboot`), with E11 |
| Clock rollover and reconstruction | H21 (H13 run on `new`) | E22 on `new` and `new_reserved` |
| Non-finite commands (NaN, +inf, -inf): never reach the driver | H22 | E30 |
| Offline compatibility path: Simulation and Replay accept unreserved grants until a reserved grant latches them; `new_reserved` is strict offline | H23; H11's latch sections on a Simulation adapter; `guarded_actuator` | E31; E6, E7, E20 and E21 on a Simulation adapter, each with a live counterpart |
| Shutdown, driver fault, binding and mode precede the reservation requirement | H24 (H11's precedence checks run on `new`) | E19 on `new` and `new_reserved` |

The existing regressions now run on reserved tokens in Live mode, keeping every assertion:
freshness, watchdog, slew, fallback, faults, renewal, revocation and shutdown in both
`tests/actuator.rs` files (9 host scenarios, 14 embedded tests). The embedded allocation test
counts three runs with zero allocations: a live refusal followed by reserved grants, the offline
path, and the unchanged strict run. Its pinned counts are unchanged (10 driver calls, store calls
(18, 6)), and it adds exact counts for the new runs.

The `tests/actuator.rs` fixtures mint each token from its own freshly provisioned in-memory store.
That lets a test present an equal or lower reserved generation to reach the adapter's
`ReusedGeneration` check. Several store objects for one key are what contract C5 forbids in
production; the effect is that of restoring an old store image (C8). Both helpers say so. The
restart and reservation suites use one reserver per store.

## Verification

Checks ran on the working tree based on `01ea453`, on Linux with Rust 1.94.1, `RUSTFLAGS="-D
warnings"` as in CI, and Python 3.13.18.

| Check | Command or method | Expected | Result |
|---|---|---|---|
| Reproduce the gap | Two scratch tests, not committed: a live `new` adapter, `DriverPermission::new` with generation 1, `grant`, then a command | On `01ea453`: accepted. After the change: refused | PASS: on `01ea453` both adapters accepted and wrote `[0.0, 0.05]` (host) and `[0.0, 0.4]` (embedded). With the change both stop at their first assertion, because the adapter is strict from construction |
| Before migration | The existing suites with the source change only | The unreserved live fixtures fail | As expected: host `actuator` 9 of 9 scenarios and H11 failed; embedded `actuator` 12 of 14, `actuator_alloc`, E6, E20 and E21 failed; `guarded_actuator` exited with `ReservationRequired`; the harness `target_shaped_sequence` failed |
| Brief's regression commands | `cargo test --locked -p neuradix-safety --test actuator --test reservation --test freshness`; `cargo test --locked -p neuradix-embedded-core --test actuator --test actuator_alloc --test reservation`; `cargo run --locked -p neuradix-safety --example reserved_startup` | Pass | PASS: 10, 25 and 17; 14, 1 and 31; the example ends "reserved startup verified" |
| CI steps for these crates | Guarded actuator, embedded actuator, generation reservation and trusted command steps of `rust.yml`; `guarded_actuator`, `embedded-propulsion`, `minimal-depth-stream` and `auv-depth-sim` examples | Pass | PASS |
| MCU build | `tools/ci/mcu_actuator.sh` (thumbv6m, thumbv7em, riscv32imc) | Pass | PASS: no `provisioning` feature, heap allocator or provisioning symbol on any target. Compile evidence only |
| no_std | The six `cargo check --no-default-features` lines of `rust.yml` | Pass | PASS |
| Release fault sweeps | `cargo test --locked --release -p neuradix-command-core --test reservation_faults -- --ignored --nocapture` | Pass | PASS: F6 344,736 cases, F7 4,273 cases, F8 100,000 boots |
| Source mutations | Each change made in the working tree, the suites of the changed crates, the MCU harness and the examples run, the file restored and compared byte for byte. Counts are distinct tests, doctests included; a helper test re-run in a child process is not counted again | Each fails tests | PASS, eleven of eleven. Live `new` not strict on the host: 7 tests fail and `guarded_actuator` exits with an error. On the embedded adapter: 15 tests fail, 2 of them in the harness. Simulation and Replay made strict: 10 tests fail, one a doctest, and both offline examples (`guarded_actuator`, `embedded-propulsion`) exit with an error. The reservation check moved after the lease installation: on the embedded adapter 11 tests fail, 2 of them in the harness; on the host 9 tests fail and `guarded_actuator` exits with an error. A refusal that inhibits the gate, which also advances its clock, or on the embedded adapter before a lease is installed advances the pending clock, found by the final review: H15, H17, E24 and E26 fail; before those four tests were extended it failed nothing. Five narrower variants: the host clock advanced on every refusal fails H15 and H17, and only with a lease installed fails H17; on the embedded adapter the installed gate's clock advanced fails E26, the pending clock advanced fails E24, and the installed gate inhibited fails E26. The review agents ran 24 more mutations in scratch copies (5 on the host grant path, 10 on the embedded adapter, 9 through the MCU harness); each failed at least one suite. Three were missed by one place and caught by another: a lease installed before the refusal passed `guarded_actuator`, which now checks that no lease is installed; a renewal that does nothing passed the harness but failed 2 embedded tests; a refusal that clears the latch passed the harness's `t1` test, which now checks the latch after each refusal |

The workspace checks, the independent review and CI are recorded in
[Delivery Status](Delivery-Status.md#m0205--wp-a04--require-reserved-permissions-at-live-startup).
