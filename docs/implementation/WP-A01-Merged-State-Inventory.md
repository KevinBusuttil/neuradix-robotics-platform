# WP-A01: Merged-state claim inventory

**Status:** recorded on 15 December 2026 against `main` at
[`41bc653`](https://github.com/KevinBusuttil/neuradix-robotics-platform/commit/41bc65341db523328b28d0ff41e00d58b2501064)
(the PR #36 merge), as milestone step M02.01. It is checked in CI by
`tools/ci/check_claim_inventory.py`. WP-A01 stays partial, because the
optional-tool audit is not done. Gate A stays open.

This inventory records what has actually merged on `main`. Each active
implementation claim gets one row naming its merge commit, source paths,
runnable example, cargo test targets, evidence document and evidence class.
The [Capability Status](../Neuradix_Capability_Status.md) register remains the
status record and owns the evidence vocabulary; this document does not restate
its scope tables. Requirements and future work live in the
[Implementation Plan v0.4](../Neuradix_Implementation_Plan_v0.4.md).

## Method and sources

- **Merged pull requests.** Every pull request from #1 to #36 was read through
  the GitHub API for its state, merge date and merge commit, and compared with
  `git log --first-parent` on `main`. `main` also has direct commits outside
  any pull request: on 2 and 17 July 2026, before PR #2, document uploads
  plus a documentation build script and workflow
  (`tools/docs/build_functional_spec_v05.py`,
  `.github/workflows/build-functional-spec-v05.yml`); and `2624b59` and
  `8699d14` on 14 December 2026, which add and revise `Neuradix_Claude_Code.md`.
  None of them changes a crate, and none makes a capability claim.
- **Workspace.** `cargo metadata --locked --no-deps --format-version 1` at
  `41bc653` gave the packages and their example and test targets.
- **CI.** Every run cited in this document was read through the Actions API
  on 15 December 2026. Each run cited in a row is the post-merge push run on
  `main` for that row's merge commit, and every one of those concluded
  `success`. The current run for all rows
  is [main CI 49534770143](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49534770143)
  on `41bc653`, which passed all four jobs. Post-merge `main` CI failed three
  times, and no row cites those runs:
  [36524973547](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36524973547) on `df6e999`
  (PR #25, step *Bounded Python worker regressions*), and
  [49403994274](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49403994274) on `2624b59` and
  [49405377585](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/49405377585) on `8699d14` (step
  *Independent MCAP fixtures and bounded import*, fixed by PR #36's Python
  3.13 pin).
- **Gateway.** `cargo run --locked -p neuradix-gateway --example reference_gateway`
  exits 0 at `41bc653` with `result: all outcomes as expected`. It prints the
  banner `host simulation: no board, no link session`, delivers 5 frames and
  rejects 8. With `crates/gateway/fixtures/foreign-manifest.json` it exits 2.
- **Test targets.** The Tests column names the cargo test targets that
  exercise each claim at `41bc653`. Some of these targets were added after the
  merge they are listed under. CI's `build-test` job runs all of them, with two
  exceptions: the two `neuradix-embedded-codegen:avr` tests are ignored there
  and run only in the *Arduino Uno codec ABI* job with `--ignored`, and the
  release sweeps F6 to F8 in `neuradix-command-core:reservation_faults` are
  ignored there and run only in the *Generation reservation fault campaign
  (release)* job. CI's `build-test` job also runs evidence that has no target
  name of its own:
  - unit tests inside library and binary sources, such as the
    `crates/cli/src/app/publish.rs` tests, run by
    `cargo test --locked -p neuradix-cli --bin neuradix publish`;
  - `compile_fail` doctests, which check that misuse does not compile: for
    example building or changing a validated type without its checks, forging
    a permission, or reusing a single-use reservation token;
  - other doctests, which are usage examples;
  - the Python SDK `unittest` suite in `python/tests`, which row `A05.1` names.

  Each row's *Not established* cell names every Rust source file under its
  paths that holds unit tests or `compile_fail` doctests, itself or in a file
  it pulls in. Files in a package's `tests/`, `examples/` and `benches/`
  directories belong to named targets or are their support files and
  fixtures, so they are not listed in their own right. The check enforces
  this, within the limits described below. Usage doctests are not listed.

## What the check enforces

`python3 tools/ci/check_claim_inventory.py docs/implementation/WP-A01-Merged-State-Inventory.md --self-test`
fails if any of the following is untrue:

- every non-blank line between the inventory markers is a `|`-delimited table
  row, and the number of rows matches the inventory-rows marker;
- every row names at least one source path, and each is relative to the
  repository and tracked;
- every example is a runnable example package (under `examples/`, with a bin
  target) or a `package:example` target, or the cell says `none`;
- every row names at least one test, and each is a `package:test` target in
  `cargo metadata`;
- each row names exactly one full 40-character merge commit. It must be
  present, must be a two-parent merge on the first-parent history of `HEAD`,
  and its subject must read `Merge pull request #N` for one pull request the
  row names. Every other pull request the row names must have merged in that
  commit's history, and every pull-request link must point at its number. A
  merge into another branch, such as PR #6's, is refused. A missing commit is a
  failure, never a skip; the CI job checks out the full history;
- each row links at least one tracked Markdown evidence document, with any
  anchor present, and at least one CI run;
- each row's *Not established* cell names every Rust source file under its
  paths, outside a package's `tests/`, `examples/` and `benches/` directories,
  that holds unit tests or a `compile_fail` doctest. A source includes the
  files it pulls in, to any depth: modules loaded with `#[path]` (every
  alternative, and the default file too when each alternative is
  conditional), Rust text pulled in with `include!`, text pulled in with `include_str!` (for doctests
  only) and, except in a crate root, the module files it declares with `mod`.
  A crate root's own modules are checked where a row names them, and a file
  under the row's paths is checked in its own right. A source that pulls in a
  file the check cannot resolve, such as one named through `concat!` or
  `env!`, counts too. Unit tests are recognised by an attribute, read across
  line breaks and outside comments and string literals, that is `#[test]`,
  `#[rstest]`, `#[test_case]`, `#[quickcheck]` or `#[wasm_bindgen_test]`,
  plain or path-qualified, a `#[cfg]` whose predicate names `test` outside a
  `not`, or a `#[cfg_attr]` that applies one of these; and by `test` imported
  under another name in the same file. Doctests are recognised by a backtick or
  tilde fence that names `compile_fail`, anywhere in the text. Not recognised:
  a test generated by a macro defined in another file or crate, a module
  declared through a macro, a renamed `include!` or `include_str!`, and the
  sources of a workspace member nested in another package's `tests/`,
  `examples/` or `benches/` directory;
- the class is one of those described under *Claim inventory*, and the
  register's evidence vocabulary still defines its base states;
- the workspace counts below match `cargo metadata`, and no package falls
  outside `crates/` and `examples/`.

If the check passes, `--self-test` then applies 30 mutations in memory and requires each one to be
rejected with its own expected problem. Twenty-five change one table row. One of
these replaces a row's merge commit with a merge, off the first-parent line, of a
pull request that the row names. If no row names such a pull request, the
self-test fails instead of leaving that mutation out. Four
change the markers or the whole table: the row count, the workspace counts, an
empty table and a missing marker. One removes a base state from the register's
vocabulary. It also requires 31 small in-memory source trees to be classified
as expected: at least one for each attribute, form and pull-in route named above, and one for the
comments, strings and negated `cfg` predicates that must not count. CI runs the
check in the *Merged-state claim inventory* job.

The check proves that each row points at something real. It does not prove
that a claim is complete or correct: that needs a reviewer to compare the
claim with its tests. It does not check which revision each CI run tested;
that was checked once through the Actions API and is recorded in
[Delivery Status](Delivery-Status.md).

## Workspace at `41bc653`

<!-- workspace-counts packages=23 crates=18 runnable-examples=4 cross-build-harnesses=1 -->

The workspace has 22 packages, version 0.0.1:

- **17 library or tooling crates** under `crates/`. `command-core` arrived in
  PR #9 and `gateway` in PR #34.
- **Four runnable example packages:** `minimal-depth-stream`,
  `python-worker`, `auv-depth-sim` and `embedded-propulsion`.
- **One cross-build harness library,** `examples/embedded-actuator-target`,
  from PR #22.

`examples/delayed-feedback` and `examples/reference-auv` are data
directories holding `deployment.yaml` files; they are not packages. The member
list is unchanged since `af4e59f` (the PR #35 merge), so the expected count at
`af4e59f` holds.

The counts marker above states the current tree, which the CI check compares with `cargo
metadata`: 23 packages and 18 crates, because milestone step M02.06 adds `crates/actuator-binding`
([WP-A08 graph-bound authority](WP-A08-Graph-Bound-Authority.md)). The prose and the rows stay at
`41bc653`, so the crate, integrated at `5d616ce` (PR #47), has no claim row here, like the other merges since then.

## Merged pull requests

| PRs | Merged | Into | Kind | Rows |
|---|---|---|---|---|
| #1 | 2 Jul 2026 | `main` | Plan v0.1 document | none |
| #2–#4 | 18 Jul 2026 | `main` (`669a2a6`, `1a2ac6c`, `e39da5e`) | Foundation crates | `BASE.CT`, `BASE.RT`, `BASE.REC`, `BASE.SAFE`, `BASE.PY`, `BASE.GRAPH`, `BASE.CLI`, `BASE.TESTKIT` |
| #5 | 8 Sep 2026 | `main` | Arduino-to-enterprise alignment document | none |
| #6 | 8 Sep 2026 | development branch `claude/gifted-albattani-i7t2wc` (`e893bfe`) | Gate A codec fixes; reached `main` through PR #7 | `BASE.CODEC`, `BASE.AVR` |
| #7 | 8 Sep 2026 | `main` (`d5fbd69`) | Six development increments and the PR #6 fixes | `BASE.REC`, `BASE.SIM`, `BASE.STUDIO`, `BASE.EMB`, `BASE.CODEC`, `BASE.AVR`, `BASE.CLI` |
| #8–#10, #24 | 8 Sep and 29 Sep 2026 | `main` | WP-A04.1 to A04.4 | `A04.1` to `A04.4` |
| #11–#13 | 9 Sep 2026 | `main` | WP-A05 | `A05.1` to `A05.3` |
| #14, #15 | 9 Sep 2026 | `main` | WP-A06 | `A06.1`, `A06.2` |
| #16 | 9 Sep 2026 | `main` | WP-A07 | `A07` |
| #17, #18, #20, #22 | 9 Sep to 28 Sep 2026 | `main` | WP-A08 | `A08.1` to `A08.4` |
| #26, #27, #31–#34 | 29 Sep 2026 | `main` | WP-A02.1 to A02.5 | `A02.1` to `A02.5` |
| #19, #21, #23, #25, #28 | 27 Sep to 29 Sep 2026 | `main` | Manufacturing note and status reconciliations | none |
| #29, #30 | 29 Sep 2026 | `main` | Test-oracle fixes in `crates/python/tests` | none |
| #35 | 6 Nov 2026 | `main` (`af4e59f`) | Gazebo-independent simulation required at Milestone 5, qualification at Milestone 7 | none |
| #36 | 15 Dec 2026 | `main` (`41bc653`) | M01 product documents, delivery record, CI Python pin and kill-safe fixture counters | none |

Pull requests with no row make no capability claim. Their changes are
documents, or test fixtures that change no runtime behaviour.

The six development increments reached `main` together through PR #7:

| Increment | Content | Rows |
|---|---|---|
| `bada5bc` | Deterministic vehicle simulation and closed-loop AUV example | `BASE.SIM` |
| `d653866` | MCAP recording backend | `BASE.REC`, `BASE.CLI` |
| `72d9e38` | Headless Studio inspection model | `BASE.STUDIO`, `BASE.CLI` |
| `a08f758` | `no_std` embedded core and `no_std` time | `BASE.EMB` |
| `c6978b4` | `no_std` embedded transport with CRC framing | `BASE.EMB` |
| `c8aa467` | Embedded contract code generation (`no_std` Rust and C++) | `BASE.CODEC`, `BASE.CLI` |

## Claim inventory

The base states (Implemented, Hardware-demonstrated, Supported) are the
register's. This inventory qualifies Implemented in two ways:

- *Implemented, compiler-checked*: CI runs a real target compiler over the
  claimed code, either AVR GCC 7.3.0 or release builds for thumbv6m, thumbv7em
  and riscv32imc with symbol scans. This is build evidence only; it never shows
  execution on a board.
- *Implemented, independently interoperable*: the register's *Independently
  interoperable*, which requires external fixtures or tools. It is used only
  for MCAP checked with the official Python `mcap` 1.3.1 package. The generated
  C++ to reordered Rust exchange is not, because both ends come from the same
  generator.

No row is Hardware-demonstrated or Supported.

<!-- inventory-rows 33 -->

<!-- inventory:begin -->
| ID | Claim | WP | PR and merge commit | Paths | Examples | Tests | Evidence | Class | Not established |
|---|---|---|---|---|---|---|---|---|---|
| `BASE.CT` | Scalar contracts are validated, given a semantic schema hash and projected to Rust source; neuradix-time provides tagged clock domains; neuradix-transport-api provides a bounded in-process stream behind a transport-neutral publisher/subscriber API. | WP-A01 (foundation increments 1-2) | [#2](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/2); `669a2a6f76843f9fd3f9bc9b4929f8bf00e4007f` | `crates/contracts`, `crates/time`, `crates/transport-api`, `examples/minimal-depth-stream`, `contracts/standard/navigation/vehicle-depth.yaml` | `neuradix-example-minimal-depth-stream` | `neuradix-contracts:golden`, `neuradix-contracts:validation`, `neuradix-time:time`, `neuradix-example-minimal-depth-stream:generated_matches` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [29647236658](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/29647236658) | Implemented | In-process queues only; no network/shared-memory transport (D03) or B01/B03 unit/frame conformance; transport-api has no named test target: its bounded stream is covered by in-crate unit tests in `crates/transport-api/src/stream.rs` and a doctest. Merged before PR #7. |
| `BASE.RT` | neuradix-runtime provides component lifecycle and a deterministic, input-driven lockstep executor, exercised by an in-process lockstep replay test. | WP-A01 (foundation increments 1 and 3) | [#2](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/2), [#3](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/3); `1a2ac6c2b31cbada807dd90c36b0938cffe92b80` | `crates/runtime/src/lifecycle.rs`, `crates/runtime/src/executor.rs`, `crates/runtime/src/component.rs` | `neuradix-example-minimal-depth-stream` | `neuradix-runtime:lockstep_replay` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [29650829481](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/29650829481) | Implemented | Single-process host executor; no graph execution, periodic scheduler or deployed supervisor (A08/B07). Reusable program replay is row A07. The in-crate unit tests in `crates/runtime/src/lifecycle.rs` (lifecycle transitions) and `crates/runtime/src/executor.rs` (lockstep determinism, clock positions, clock-domain mismatch) are not a named target; the minimal-depth-stream example also exercises the lifecycle. |
| `BASE.REC` | The native NRXREC recording container has a deterministic replay digest. `record inspect`, `record export` and `replay run` report it for native recordings and for MCAP that projects losslessly onto the legacy recording, which requires a header naming the historical Neuradix profile and this version of neuradix-record; for other MCAP, `record inspect` reports a null digest and `record export` and `replay run` reject the file. `replay run --expect-digest` compares the digest with a caller-supplied one and exits 9 on a mismatch; the historical MCAP profile from development increment d653866 is kept behind the shared Recording surface. | WP-A01 (foundation increment 2; development increment d653866) | [#2](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/2), [#7](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/7); `d5fbd69b7b901ad8899b9c911ad09e265ff76636` | `crates/record/src/native.rs`, `crates/record/src/digest.rs`, `crates/record/src/recording.rs`, `crates/record/src/mcap.rs`, `crates/cli/src/app/record.rs` | none | `neuradix-record:roundtrip`, `neuradix-record:mcap`, `neuradix-cli:record` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [34250954853](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34250954853) | Implemented | The native format carries no checksum, so a native file's integrity is verified only against a caller-supplied `--expect-digest`; MCAP input gets the bounded importer's CRC checks (row A06.1); no named target runs `record export` on MCAP input (`neuradix-cli:record` covers the null inspect digest and the replay rejection for foreign MCAP); `record inspect`, `replay run` and `record export` read native files with no size cap; `replay run` checks integrity only and does not re-execute the program; MCAP import/write is now A06. |
| `BASE.SAFE` | The host scalar safety authority and constraint gate, command lineage with `neuradix explain command`, and an FDIR fault-mode state machine are implemented. | WP-A01 (foundation increments 4-6) | [#3](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/3); `1a2ac6c2b31cbada807dd90c36b0938cffe92b80` | `crates/safety/src/gate.rs`, `crates/safety/src/authority.rs`, `crates/safety/src/constraint.rs`, `crates/safety/src/lineage.rs`, `crates/safety/src/fdir.rs`, `crates/cli/src/app/explain.rs` | `neuradix-example-minimal-depth-stream` | `neuradix-safety:gate`, `neuradix-safety:fdir`, `neuradix-cli:explain` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [29650829481](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/29650829481) | Implemented | Host-only; the original sender-time defect was corrected by A04.1-A04.3; no rig safe response, board integration or certification. Not a named target: unit tests in `crates/safety/src/lineage.rs`; `compile_fail` doctests in `crates/safety/src/authority.rs` and `crates/safety/src/constraint.rs`. |
| `BASE.PY` | An isolated Python worker SDK and supervisor run a Python extension process over a line protocol. | WP-A01 (foundation increment 7) | [#3](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/3); `1a2ac6c2b31cbada807dd90c36b0938cffe92b80` | `crates/python/src/supervisor.rs`, `crates/python/src/worker.rs`, `python/neuradix_worker.py`, `examples/python-worker` | `neuradix-example-python-worker` | `neuradix-python:worker` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [29650829481](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/29650829481) | Implemented | Bounds, heartbeat and resource limits come only from the A05 rows; process separation is not a security sandbox. Not a named target: unit tests in `crates/python/src/worker.rs`. |
| `BASE.GRAPH` | neuradix-graph compiles deployment graphs offline and `neuradix graph validate` resolves contract references to real schema identities. | WP-A01 (foundation graph increment) | [#4](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/4); `e39da5e31709259b3fd876a9ed2fd350263c2bb3` | `crates/graph/src/registry.rs`, `crates/graph/src/validate.rs`, `crates/graph/src/model.rs`, `crates/cli/src/app/graph.rs`, `examples/reference-auv/deployment.yaml`, `contracts/standard` | none | `neuradix-graph:registry`, `neuradix-graph:validate`, `neuradix-cli:graph` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [29661906798](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/29661906798) | Implemented | Offline validation only; no graph execution, supervisor launch or actuator-path enforcement. Resolved identity and delays are rows A08.1 and A08.2. |
| `BASE.SIM` | neuradix-sim provides a deterministic fixed-step one-dimensional AUV depth plant/sensor/controller model with a closed-loop example. | WP-A01 (development increment bada5bc) | [#7](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/7); `d5fbd69b7b901ad8899b9c911ad09e265ff76636` | `crates/sim`, `examples/auv-depth-sim` | `neuradix-example-auv-depth-sim` | `neuradix-sim:simulation` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [34250954853](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34250954853) | Implemented | Not the Milestone 5 Gazebo-independent reference simulator (C01/C02); no physics/scene, Studio integration, HIL or replay qualification (C05/C06, ACC-06/07/10). |
| `BASE.STUDIO` | neuradix-studio provides a headless timeline and scalar-series inspection model over recordings, exposed as `neuradix studio timeline` and `neuradix studio series`. | WP-A01 (development increment 72d9e38) | [#7](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/7); `d5fbd69b7b901ad8899b9c911ad09e265ff76636` | `crates/studio`, `crates/cli/src/app/studio.rs` | none | `neuradix-studio:inspection`, `neuradix-cli:studio` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [34250954853](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34250954853) | Implemented | Headless library and CLI only; no graphical Studio, authoring, diagnosis or shared services (C03/C04). |
| `BASE.EMB` | A no_std embedded core with a local safe state, gate, lease and watchdog primitives, no_std time, and a no_std CRC-framed serial link with sequence tracking are host-tested. | WP-A01 (development increments a08f758, c6978b4) | [#7](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/7); `d5fbd69b7b901ad8899b9c911ad09e265ff76636` | `crates/embedded-core/src/gate.rs`, `crates/embedded-core/src/lease.rs`, `crates/embedded-core/src/watchdog.rs`, `crates/embedded-core/src/node.rs`, `crates/embedded-transport/src/frame.rs`, `crates/embedded-transport/src/crc.rs`, `crates/embedded-transport/src/sequence.rs`, `crates/time`, `examples/embedded-propulsion` | `neuradix-example-embedded-propulsion` | `neuradix-embedded-core:behaviour`, `neuradix-embedded-transport:framing`, `neuradix-embedded-transport:link` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [34250954853](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34250954853) | Implemented | Host tests and host-target no_std checks; since rows A08.4 and A02.1, CI also release-cross-compiles these crates for thumbv6m, thumbv7em and riscv32imc (compilation only). No serial port, link session, manifest exchange or peer authentication (WP-B06), firmware, flash/monitor, board execution, stack or timing (B04/B05/B06). The example exercises the core through the A08.4 adapter, not PropulsionNode or the framing, which `behaviour`, `framing` and `link` cover. Not a named target: `compile_fail` doctests in `crates/embedded-core/src/gate.rs`. |
| `BASE.CODEC` | Embedded codegen emits no_std Rust and C++ for the canonical name-sorted neuradix.scalar-le.v2 layout with a full wire identity and JSON wire manifest; decoders require the peer wire ID; a generated C++ producer exchanges bytes with an independently generated Rust consumer from a reordered contract. | WP-A01, WP-A02 (development increment c8aa467; fixes 7a30679, b05baed) | [#6](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/6), [#7](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/7); `d5fbd69b7b901ad8899b9c911ad09e265ff76636` | `crates/contracts/src/layout.rs`, `crates/embedded-codegen/src/layout.rs`, `crates/embedded-codegen/src/wire.rs`, `crates/embedded-codegen/src/rust_gen.rs`, `crates/embedded-codegen/src/cpp_gen.rs`, `crates/cli/src/app/contract.rs` | none | `neuradix-embedded-codegen:wire_compatibility`, `neuradix-embedded-codegen:conformance`, `neuradix-embedded-codegen:declaration_order`, `neuradix-embedded-codegen:golden`, `neuradix-embedded-codegen:rust_projection`, `neuradix-cli:cli` | [Gate-A-Embedded-Wire-and-ABI](Gate-A-Embedded-Wire-and-ABI.md); main CI [34250954853](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34250954853) | Implemented | Cross-language self-consistency only: producer, consumer and golden vectors all come from the WireLayout that neuradix-contracts defines and neuradix-embedded-codegen re-exports, so there is no independent implementation and the exchange is not independently interoperable; not ROS or general MCAP interoperability; a wire hash does not authenticate a peer; RFC-0024 is open. |
| `BASE.AVR` | `--cpp-target avr-uno` rejects binary64 before output, and generated C++ ABI guards are checked by real AVR GCC 7.3.0, which compiles and links the supported ATmega328P scalar harness and rejects the portable binary64 header. | WP-A03 (PR #6 codec fixes) | [#6](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/6), [#7](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/7); `d5fbd69b7b901ad8899b9c911ad09e265ff76636` | `crates/embedded-codegen/src/cpp_gen.rs`, `crates/cli/src/app/contract.rs`, `crates/embedded-codegen/tests/avr.rs`, `crates/embedded-codegen/tests/fixtures/tiny-telemetry.yaml`, `.github/workflows/rust.yml` | none | `neuradix-embedded-codegen:avr`, `neuradix-cli:cli`, `neuradix-embedded-codegen:wire_compatibility` | [Gate-A-Embedded-Wire-and-ABI](Gate-A-Embedded-Wire-and-ABI.md); main CI [34250954853](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34250954853) | Implemented, compiler-checked | Compile/link only (3,100 B flash, 328 B static SRAM); no physical Uno vectors, stack or timing; not a board support pack or firmware; no AVR Rust build. The two `avr` tests are ignored in ordinary `cargo test` and run only in the Arduino Uno codec ABI job with `--ignored`; `cli` and `wire_compatibility` cover the binary64 rejection. |
| `BASE.CLI` | The baseline neuradix CLI provides version, doctor, contract validate, inspect, hash and generate, record inspect and export, replay run (integrity only), explain command, graph validate and studio timeline and series. | WP-A01 | [#2](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/2), [#3](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/3), [#4](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/4), [#7](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/7); `d5fbd69b7b901ad8899b9c911ad09e265ff76636` | `crates/cli/src/cli.rs`, `crates/cli/src/app/contract.rs`, `crates/cli/src/app/record.rs`, `crates/cli/src/app/explain.rs`, `crates/cli/src/app/graph.rs`, `crates/cli/src/app/studio.rs`, `crates/cli/src/app/doctor.rs`, `crates/cli/src/app/version.rs` | none | `neuradix-cli:cli`, `neuradix-cli:record`, `neuradix-cli:explain`, `neuradix-cli:graph`, `neuradix-cli:studio` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [34250954853](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34250954853) | Implemented | Native record reads are unbounded; `record migrate` and `channel` came later (rows A02.3 and A02.4); no flash/monitor or device commands. `doctor` and `contract inspect` have no automated test. |
| `BASE.TESTKIT` | neuradix-testkit's architecture test checks the `[dependencies]` table of 16 of the 17 crates under crates/ against an allow-list: contracts depends on no internal crate, none of the 16 depends on cli or testkit, and host-runtime crates stay off the embedded path. | WP-A01 | [#2](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/2); `669a2a6f76843f9fd3f9bc9b4929f8bf00e4007f` | `crates/testkit` | none | `neuradix-testkit:architecture` | [Neuradix Capability Status](../Neuradix_Capability_Status.md); main CI [29647236658](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/29647236658) | Implemented | Checks Cargo.toml dependency directions only; not a runtime isolation check. At `41bc653` the test walks a hand-written list that omits neuradix-gateway (PR #34), so the gateway is unchecked; the example packages are not checked; and only lines that start with `neuradix-` in a table headed exactly `[dependencies]` are read, so target-specific, dotted, build and dev tables, quoted keys and renamed (`package =`) dependencies are not. M02.01 changes the test in PR #37, so the change is not part of `41bc653` and this row does not claim it: see *Documents reconciled in M02.01*. Not a named target: unit tests in `crates/testkit/src/cli_output.rs`, `crates/testkit/src/golden.rs`, `crates/testkit/src/hashing.rs`, `crates/testkit/src/lifecycle.rs` and `crates/testkit/src/stream.rs`. |
| `A04.1` | Host SafetyGate and embedded CommandGate authorize using trusted runtime evaluation time with private validated numeric configuration, explicit safe-output rejection and final hard-bound output checks. | WP-A04 | [#8](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/8); `b4aae73979c620e3b7c674af1623a2b014eae612` | `crates/safety/src/gate.rs`, `crates/safety/src/authority.rs`, `crates/safety/src/constraint.rs`, `crates/embedded-core/src/gate.rs` | `neuradix-example-minimal-depth-stream`, `neuradix-example-auv-depth-sim`, `neuradix-example-embedded-propulsion` | `neuradix-safety:gate`, `neuradix-embedded-core:behaviour` | [WP-A04.1-Trusted-Evaluation](WP-A04.1-Trusted-Evaluation.md); main CI [34283480925](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34283480925) | Implemented | At the merge, host tests and host-target no_std checks only; since PR #22 (row A08.4) the MCU actuator job also release-builds the embedded CommandGate for thumbv6m, thumbv7em and riscv32imc, compilation only with no MCU execution; AVR checks cover the codec, not the gate; no rig safe response, board timing or certification; WP-A04/ACC-05 partial. Not a named target: `compile_fail` doctests in `crates/embedded-core/src/gate.rs`, `crates/safety/src/authority.rs` and `crates/safety/src/constraint.rs`. |
| `A04.2` | Shared host and no_std command-core validity enforces source age and future skew, deadlines, sequences, lease generations and accepted-command watchdog expiry, including on idle ticks, and keeps non-finite markers in CLI explanations. | WP-A04 | [#9](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/9); `c127c7d433b8e5a07f7a7df4b5a96cf6e6ed7a03` | `crates/command-core/src/lib.rs`, `crates/safety/src/authority.rs`, `crates/safety/src/lineage.rs`, `crates/embedded-core/src/lease.rs`, `crates/embedded-transport/src/command.rs`, `crates/cli/src/app/explain.rs` | `neuradix-example-minimal-depth-stream`, `neuradix-example-auv-depth-sim`, `neuradix-example-embedded-propulsion` | `neuradix-safety:freshness`, `neuradix-command-core:configuration`, `neuradix-embedded-core:behaviour`, `neuradix-embedded-transport:link`, `neuradix-cli:explain` | [WP-A04.2-Command-Freshness](WP-A04.2-Command-Freshness.md); main CI [34289072587](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34289072587) | Implemented | Not authentication; a shared timeline and periodic evaluation are deployment obligations; no board, reset or watchdog-timing trials. The no_std command-core validity and embedded lease code are release-built for the MCU targets since PR #22 (row A08.4), and the embedded-transport command binding since PR #26 (row A02.1); compilation only; the host safety and CLI paths are host-only. Not a named target: unit tests in `crates/safety/src/lineage.rs`; `compile_fail` doctests in `crates/safety/src/authority.rs`. |
| `A04.3` | Host and MCU slew share units-per-second semantics computed from runtime evaluation time, with explicit rate units, inward output rounding and changing-period conformance across both actual gates. | WP-A04 | [#10](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/10); `9dafdb7e3fd692c229bf12db5a0f39202bcf957e` | `crates/command-core/src/slew.rs`, `crates/safety/src/constraint.rs`, `crates/embedded-core/src/gate.rs` | `neuradix-example-minimal-depth-stream`, `neuradix-example-auv-depth-sim`, `neuradix-example-embedded-propulsion` | `neuradix-command-core:slew`, `neuradix-safety:slew_conformance` | [WP-A04.3-Slew-Alignment](WP-A04.3-Slew-Alignment.md); main CI [34291207700](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34291207700) | Implemented | Software conformance only; no measured rig response, board timer rollover, hardware watchdog or timing/stack evidence. Command-core slew and the embedded gate are release-built for the MCU targets since PR #22 (row A08.4); compilation only. Not a named target: `compile_fail` doctests in `crates/command-core/src/slew.rs`, `crates/embedded-core/src/gate.rs` and `crates/safety/src/constraint.rs`. |
| `A04.4` | neuradix_command_core::reservation is a portable no_std, allocation-free durable generation allocator over a two-slot store contract (C1-C8); provisioning is trusted-only behind a non-default feature; both actuator boundaries can require strict reserved grants (`new_reserved`, or a one-way latch after the first reserved grant); and neuradix-safety supplies a Linux host file store. | WP-A04, WP-A08 | [#24](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/24); `afe056d30d90254bb741f90b53f3efd42c772564` | `crates/command-core/src/reservation`, `crates/safety/src/reservation.rs`, `crates/safety/src/actuator.rs`, `crates/embedded-core/src/actuator.rs`, `crates/safety/examples/reserved_startup.rs`, `examples/embedded-actuator-target`, `tools/ci/mcu_actuator.sh` | `neuradix-safety:reserved_startup` | `neuradix-command-core:reservation`, `neuradix-command-core:reservation_alloc`, `neuradix-command-core:reservation_faults`, `neuradix-embedded-core:reservation`, `neuradix-embedded-core:actuator_alloc`, `neuradix-safety:reservation` | [WP-A04.4-Generation-Reservation](WP-A04.4-Generation-Reservation.md); main CI [36523583284](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36523583284) | Implemented, compiler-checked | MCU cross-compilation only; no board store, power-cut rig, epoch registry or provisioning tool; enforcement is opt-in: legacy `new` adapters and direct SafetyGate, LeaseTable, CommandGate and PropulsionNode users are not enforced, and mandatory enforcement for ExecutionMode::Live is deferred; ACC-05 reboot/epoch evidence is software-level only. The release fault sweeps F6-F8 in `reservation_faults` are ignored in build-test and run only in the Generation reservation fault campaign (release) job. Not a named target: unit tests in `crates/command-core/src/reservation/mod.rs`, `crates/safety/src/reservation.rs` and `examples/embedded-actuator-target/src/lib.rs`; `compile_fail` doctests in `crates/command-core/src/reservation/mod.rs`, `crates/embedded-core/src/actuator.rs` and `crates/safety/src/actuator.rs`. |
| `A05.1` | Python workers have validated line, queue and storage limits, one operation deadline with a cleanup reserve, nonblocking Linux stdio, process-group cleanup and bounded deferred reaping, and failed launches consume the restart budget. | WP-A05 | [#11](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/11); `e12420aed4886c35f41c3034646282e4b1dba49a` | `crates/python/src/config.rs`, `crates/python/src/process.rs`, `crates/python/src/protocol.rs`, `crates/python/src/worker.rs`, `python/neuradix_worker.py`, `python/tests` | `neuradix-example-python-worker` | `neuradix-python:bounded`, `neuradix-python:platform`, `neuradix-python:worker` | [WP-A05-Bounded-Worker-IO](WP-A05-Bounded-Worker-IO.md); main CI [34318755055](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34318755055) | Implemented | Linux only; not full containment or a security sandbox; the SDK unittest suite in python/tests is not a cargo target; WP-A05/ACC-09 partial. Not a named target: unit tests in `crates/python/src/config.rs`, `crates/python/src/process.rs`, `crates/python/src/protocol.rs` and `crates/python/src/worker.rs`; `compile_fail` doctests in `crates/python/src/config.rs`. |
| `A05.2` | Python worker health uses validated monotonic due/expiry windows, idle ping/pong probes, matching-reply health, latched failure reasons and bounded replacement with restart accounting. | WP-A05 | [#12](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/12); `5cda65a93375899ac148f372b246f36f965857cd` | `crates/python/src/heartbeat.rs`, `crates/python/src/supervisor.rs`, `crates/python/src/worker.rs` | `neuradix-example-python-worker` | `neuradix-python:heartbeat` | [WP-A05-Worker-Heartbeat](WP-A05-Worker-Heartbeat.md); main CI [34321345046](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34321345046) | Implemented | Health inside one supervisor process; no deployed periodic supervision, aggregate resources or other-OS qualification. Not a named target: unit tests in `crates/python/src/heartbeat.rs` and `crates/python/src/worker.rs`. |
| `A05.3` | A required trusted native Linux launcher installs and verifies equal soft and hard per-process CPU-time and address-space limits before Python executes, with explicit setup and exit results. | WP-A05 | [#13](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/13); `741b5bc53ddf293c7d809497018dbc36f8a60b78` | `crates/python/src/resource.rs`, `crates/python/src/bin/neuradix-python-launcher.rs` | `neuradix-example-python-worker` | `neuradix-python:resources` | [WP-A05-Worker-Resource-Limits](WP-A05-Worker-Resource-Limits.md); main CI [34327790906](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34327790906) | Implemented | Per-process only; no aggregate process-tree CPU/RSS, GPU limits, escaped-session containment or non-Linux backends. Not a named target: unit tests in `crates/python/src/resource.rs`; `compile_fail` doctests in `crates/python/src/resource.rs`. |
| `A06.1` | Bounded MCAP import through a pinned maintained parser with private validated limits accepts uncompressed records, uncompressed chunks and LZ4 chunks, rejects or retains unsupported data explicitly, and is checked against fixtures from the independent Python mcap 1.3.1 producer and against memory budgets. | WP-A06 | [#14](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/14); `79286d1e16280fc3ecadb7fa94dc3e8f98af9fa3` | `crates/record/src/mcap_import`, `crates/record/examples/mcap_import_memory.rs`, `crates/record/tests/fixtures/generate.py`, `crates/record/tests/fixtures/memory.py`, `crates/cli/src/app/record.rs` | `neuradix-record:mcap_import_memory` | `neuradix-record:import`, `neuradix-cli:record` | [WP-A06-Bounded-MCAP-Import](WP-A06-Bounded-MCAP-Import.md); main CI [34334529747](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34334529747) | Implemented, independently interoperable | Container-level only; zstd and other compression rejected; no ROS payload decoding, seeking or indexes; broader interchange/scale qualification pending (ACC-08 partial). Not a named target: `compile_fail` doctests in `crates/record/src/mcap_import/limits.rs`, and, since M02.09, unit tests in `crates/record/src/mcap_import/chunk.rs`. |
| `A06.2` | A bounded synchronous uncompressed MCAP streaming writer with validated budgets, latched errors, CRCs and a Statistics-only summary produces exports that the official Python mcap 1.3.1 reader decodes; `neuradix record export` streams through it into a create-new provisional file beside the destination, renamed only after a successful finish, so a failed export leaves an existing destination unchanged. | WP-A06 | [#15](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/15); `3e47e7f973445d381473b3d35c1c9ee14452187a` | `crates/record/src/mcap_write`, `crates/record/examples/mcap_export.rs`, `crates/record/tests/fixtures/verify_export.py`, `crates/cli/src/app/record.rs` | `neuradix-record:mcap_export` | `neuradix-record:writer`, `neuradix-record:mcap`, `neuradix-cli:record` | [WP-A06-Bounded-MCAP-Writer](WP-A06-Bounded-MCAP-Writer.md); main CI [34350022456](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34350022456) | Implemented, independently interoperable | Uncompressed output only; no compressed writing, indexes, attachments, live recording or ROS/viewer interoperability. Not a named target: unit tests in `crates/record/src/mcap_write/limits.rs`; `compile_fail` doctests in `crates/record/src/mcap_write/limits.rs`. |
| `A07` | neuradix-runtime::replay runs one selected processor from a fresh-instance factory over an admitted immutable case with a private evaluation clock, compares ordered outputs exactly per tick and produces bounded reports, while `replay run` stays integrity-only. | WP-A07 | [#16](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/16); `88c8eb1015a96d5314b1314b623758c7d43100f1` | `crates/runtime/src/replay.rs`, `crates/runtime/examples/program_replay.rs` | `neuradix-runtime:program_replay` | `neuradix-runtime:program_replay`, `neuradix-runtime:lockstep_replay` | [WP-A07-Program-Replay-Runner](WP-A07-Program-Replay-Runner.md); main CI [34382971652](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34382971652) | Implemented | Single processor only; no arbitrary graph or closed-loop replay (ACC-07 partial); labels and type names are not binary attestation. Not a named target: `compile_fail` doctests in `crates/runtime/src/replay.rs`. |
| `A08.1` | Versioned declared and resolved deployment identities include bounded canonical configuration and resolved scalar schema/layout identities, so changing a resolved schema changes deployment identity. | WP-A08 | [#17](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/17); `11847e60010d67df636be067ece30ba19fff7da8` | `crates/graph/src/configuration.rs`, `crates/graph/src/identity.rs`, `crates/contracts/src/layout.rs`, `crates/graph/examples/resolved_identity.rs`, `examples/reference-auv/deployment.yaml` | `neuradix-graph:resolved_identity` | `neuradix-graph:resolved_identity`, `neuradix-graph:registry`, `neuradix-graph:validate`, `neuradix-cli:graph` | [WP-A08-Resolved-Deployment-Identity](WP-A08-Resolved-Deployment-Identity.md); main CI [34390070855](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/34390070855) | Implemented | Offline identity only; no graph execution or deployment. Not a named target: `compile_fail` doctests in `crates/graph/src/configuration.rs`. |
| `A08.2` | Offline graph validation accepts explicit 1..=1024 evaluation-tick delayed feedback edges with required seed history under a 65536-slot limit, deterministically rejects instantaneous cycles, and uses v3 identities for delayed graphs while keeping v2 for all-instantaneous graphs. | WP-A08 | [#18](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/18); `b35de66a16df27af4187c0479ed6c8965d3c0239` | `crates/graph/src/delay.rs`, `crates/graph/src/validate.rs`, `crates/graph/examples/delayed_feedback.rs`, `examples/delayed-feedback/deployment.yaml` | `neuradix-graph:delayed_feedback` | `neuradix-graph:delayed_feedback`, `neuradix-cli:graph` | [WP-A08-Delayed-Feedback-Validation](WP-A08-Delayed-Feedback-Validation.md); main CI [35144276426](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/35144276426) | Implemented | Topology validation only; no runtime delay buffering, scheduling or actuator authority. Not a named target: `compile_fail` doctests in `crates/graph/src/delay.rs`. |
| `A08.3` | The host scalar actuator adapter owns one driver and dispatches only through internal SafetyGate evaluation under an explicit trusted lease and endpoint permission, using single-use fixed-mode command ports with revocation, immediate safing and latched driver faults. | WP-A08 | [#20](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/20); `7b2be979f94c9fdf7c9192c4a85f11cef1993340` | `crates/safety/src/actuator.rs`, `crates/safety/examples/guarded_actuator.rs` | `neuradix-safety:guarded_actuator` | `neuradix-safety:actuator` | [WP-A08-Actuator-Permission-Binding](WP-A08-Actuator-Permission-Binding.md); main CI [36361418592](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36361418592) | Implemented | Host adapter only; no graph-to-binding path, physical driver qualification, authentication or Manufacturing adapter. The ownership and single-use-port `compile_fail` doctests in `crates/safety/src/actuator.rs` are not a named target. |
| `A08.4` | The no_std, allocation-free embedded actuator adapter owns one driver and the CommandGate, installs trusted holder/capability/endpoint/mode permissions, issues single-use ports and latches driver faults with one safe fallback, and builds in release for thumbv6m, thumbv7em and riscv32imc with no allocator symbols. | WP-A08 | [#22](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/22); `ecc510e4f2581bd82ee551bf1e3a802c009b00ed` | `crates/embedded-core/src/actuator.rs`, `examples/embedded-actuator-target`, `examples/embedded-propulsion`, `tools/ci/mcu_actuator.sh` | `neuradix-example-embedded-propulsion` | `neuradix-embedded-core:actuator`, `neuradix-embedded-core:actuator_alloc` | [WP-A08-Embedded-Actuator-Permission](WP-A08-Embedded-Actuator-Permission.md); main CI [36478100811](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36478100811) | Implemented, compiler-checked | Compilation only; no MCU execution, board driver, AVR Rust build or physical safety evidence. The ownership `compile_fail` doctests in `crates/embedded-core/src/actuator.rs` and the harness unit tests in `examples/embedded-actuator-target/src/lib.rs` (target-shaped sequences, footprint) are not named targets. |
| `A02.1` | A host channel manifest binds explicit u16 compact IDs to full codec, schema and wire identities and rejects the whole manifest on any collision or rule violation; a no_std envelope and ChannelTable resolve compact IDs before generated decoding. | WP-A02 | [#26](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/26); `d25344ca8389e1de0bc2e864576c05cd1759bfe6` | `crates/contracts/src/channel.rs`, `crates/embedded-transport/src/channel.rs`, `tools/ci/mcu_actuator.sh` | none | `neuradix-contracts:channel_manifest`, `neuradix-embedded-transport:channel`, `neuradix-embedded-codegen:channel_binding` | [WP-A02-Compact-Channel-Binding](WP-A02-Compact-Channel-Binding.md); main CI [36525272234](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36525272234) | Implemented, compiler-checked | The ChannelTable digest P1 defect existed from d25344c to df37afc (fixed in row A02.1-fix); the 4-byte tag only detects misconfiguration; no link session or manifest exchange (WP-B06). |
| `A02.1-fix` | ChannelTable::new recomputes the v2 manifest digest over its exact, complete bindings without allocation and refuses any mismatch, and generate_channel_table emits board tables from one verified manifest. | WP-A02 | [#27](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/27); `df37afc670f5f7d7e88f5f8ca96466b122254651` | `crates/embedded-transport/src/channel.rs`, `crates/contracts/src/channel.rs`, `crates/embedded-codegen/src/channel_table.rs`, `crates/embedded-codegen/tests/golden/channel_table.rs`, `tools/ci/mcu_actuator.sh` | none | `neuradix-embedded-transport:channel`, `neuradix-embedded-codegen:channel_binding`, `neuradix-embedded-codegen:golden`, `neuradix-contracts:channel_manifest` | [WP-A02-Compact-Channel-Binding](WP-A02-Compact-Channel-Binding.md); main CI [36528239753](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36528239753) | Implemented, compiler-checked | Proves the table is self-consistent, not which manifest the peer holds; no authentication; MCU check is compilation and symbol presence only. |
| `A02.2` | Explicit, provenance-checked migration converts c8aa467 declaration-order scalar recordings to neuradix.scalar-le.v2 using a pinned legacy decoder and a fixture produced by the historical code, and adds optional recording wire metadata. | WP-A02 | [#31](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/31); `fdefa3dda9911858240b29525f311cb91f9fb4e9` | `crates/record/src/legacy_scalar.rs`, `crates/record/src/model.rs`, `crates/record/tests/fixtures/legacy-scalar-c8aa467` | none | `neuradix-record:legacy_migration`, `neuradix-cli:record` | [WP-A02-Legacy-Recording-Migration](WP-A02-Legacy-Recording-Migration.md); main CI [36557513776](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36557513776) | Implemented | Only the nostd-rust c8aa467 producer is supported (C++/AVR legacy rejected); library output memory is proportional to the input. |
| `A02.3` | `neuradix record migrate` performs bounded native-to-native legacy migration (default caps 256 MiB and 1,048,576 records) and publishes with no-overwrite link(2). | WP-A02 | [#32](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/32); `520c8e959df5a2cd66e1c805f0c8226a2c4a2cfa` | `crates/cli/src/app/migrate.rs`, `crates/record/src/native.rs`, `crates/cli/src/app/publish.rs` | none | `neuradix-cli:migrate`, `neuradix-record:bounded_native` | [WP-A02-Legacy-Recording-Migration](WP-A02-Legacy-Recording-Migration.md); main CI [36564383664](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36564383664) | Implemented | Directory not fsynced (no power-loss durability claim); other native readers stay unbounded. At `41bc653` no-overwrite publication goes through `crates/cli/src/app/publish.rs` (added in PR #33), whose unit tests are not a named target. |
| `A02.4` | `neuradix channel manifest, verify and table` derives manifests and board tables from explicit binding specifications, reports self-consistent and matches-bindings verification separately, and uses bounded reads with no-overwrite publication. | WP-A02 | [#33](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/33); `981e7509efa1bc2801aaef5d125fdda914bdc422` | `crates/cli/src/app/channel.rs`, `crates/cli/src/app/publish.rs`, `crates/cli/tests/fixtures/channels` | none | `neuradix-cli:channel` | [WP-A02-Compact-Channel-Binding](WP-A02-Compact-Channel-Binding.md); main CI [36572617715](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36572617715) | Implemented | Host tooling only; no graph-derived compact-ID allocation; neither verification level authenticates a peer or opens a session. No-overwrite and concurrent-destination publication is also covered by the unit tests in `crates/cli/src/app/publish.rs`, not a named target. |
| `A02.5` | The host reference gateway verifies the complete configured compact-channel mapping (manifest, routes, decoders, board table) before any traffic and routes framed telemetry to generated decoders and typed handlers; a simulated in-process producer demonstrates it. | WP-A02 | [#34](https://github.com/KevinBusuttil/neuradix-robotics-platform/pull/34); `ffa65108151593bfe2c9cc718f21d2727de8b32e` | `crates/gateway`, `crates/gateway/fixtures/reference-manifest.json`, `crates/gateway/fixtures/foreign-manifest.json` | `neuradix-gateway:reference_gateway` | `neuradix-gateway:init`, `neuradix-gateway:routing`, `neuradix-gateway:bounded`, `neuradix-gateway:generated` | [WP-A02-Reference-Gateway](WP-A02-Reference-Gateway.md); main CI [36576646285](https://github.com/KevinBusuttil/neuradix-robotics-platform/actions/runs/36576646285) | Implemented | Telemetry only, no command path; simulated producer, no board or serial port; no link session, manifest exchange, authentication or replay protection (WP-B06); identities are configured, not attested. Not a named target: unit tests in `crates/gateway/src/decoder.rs`. |
<!-- inventory:end -->

## Pending, kept distinct

None of the following is established by any row above:

- **Wire sessions (WP-B06).** The gateway is telemetry only and runs a
  simulated producer in one host process. It has no link session, manifest
  exchange, authentication, peer attestation, reconnect or reboot handling,
  and no replay or duplicate protection. Compact-ID tables and digests detect
  misconfiguration; they do not authenticate a peer. RFC-0024 is open.
- **Hardware.** Nothing has run on a physical board, rig or HIL bench. The
  MCU evidence is release cross-compilation with symbol scans. The AVR
  evidence is compile and link with AVR GCC 7.3.0. Physical Uno vectors, a
  board generation store, the physical safe response, and stack and timing
  measurements are open (WP-A03, WP-A04, B04 and B05).
- **Graphical Studio (C03, C04).** Only the headless inspection library and
  `neuradix studio timeline` and `series` exist (`BASE.STUDIO`).
- **Gazebo-independent simulation (Milestone 5).** PR #35 made it mandatory.
  It is not implemented; the repository has only the one-dimensional fixture
  (`BASE.SIM`). See the
  [acceptance contract](Gazebo-Independent-Simulation-Acceptance.md).
- **Deployment and execution.** There is no graph execution, deployed
  supervisor, graph-to-binding path or periodic supervision (A08, B02, B07).

## Documents reconciled in M02.01

These documents still described WP-A02.5 (PR #34) as proposed or not merged,
or gave stale counts or present-tense status that later merges had overtaken.
Dated history in them was kept and, where needed, pinned to its revision.

- `README.md`: the gateway is integrated and telemetry only; the counts are
  17, 4 and 1; the 191-test result is pinned to `b05baed`; the examples
  layout is complete; the Gazebo-independent simulator is named as pending.
- `docs/README.md`: the gateway rows are integrated; the Studio plan row is
  marked as planned; this inventory is listed.
- `docs/Neuradix_Capability_Status.md`: the header names `41bc653`; there is a
  current baseline row; a WP-A02 integration section gives merge commits and
  post-merge CI; the gateway is integrated; PR #35 is cited; the test-only
  fixes and the Python 3.13 fixture pin are recorded under WP-A05 and WP-A06;
  the WP-A01 and WP-A08 sentences from earlier PRs are pinned to them.
- `docs/Neuradix_Implementation_Plan_v0.4.md`: the gateway is integrated; the
  WP-A01 progress line links this inventory; the A04.4 and A08 wording, the
  WP-A01 and WP-A08 sentences from earlier PRs and the static-review sentence
  are corrected or pinned.
- `docs/Neuradix_Embedded_Profile_Implementation_Plan_v0.2.md`: the gateway
  and the A04.1 to A04.4 increments are integrated.
- `docs/Neuradix_CLI_Command_Specification_v0.2.md`: the implemented subset is
  complete; `channel` is in the command tree.
- `docs/implementation/Gate-A-Embedded-Wire-and-ABI.md`,
  `WP-A02-Compact-Channel-Binding.md`, `WP-A02-Legacy-Recording-Migration.md`
  and `WP-A02-Reference-Gateway.md`: the gateway is integrated; the merge and CI
  are recorded; the command-on-channel deferral, the CI step name and the
  WP-A01 remaining work are corrected.
- `docs/product/M01-Reference-System-Specification.md`: one sentence that
  would otherwise contradict the reconciled register. M01 stays open, and the
  M01 decision record is unchanged.

One regression check no longer fully applied, so M02.01 also corrects it. At
`41bc653`, `crates/testkit/tests/architecture.rs` (row `BASE.TESTKIT`) walks a
hand-written list of 16 crates that omits `neuradix-gateway`, so the gateway's
dependencies go unchecked. It parses manifests line by line, so it misses
dependencies in other manifest forms. M02.01 changes the test in PR #37, so
the change is not part of `41bc653` and row `BASE.TESTKIT` does not claim it.
The test now takes the packages and their normal dependencies from
`cargo metadata`, so target-specific and dotted tables, quoted keys, and
inherited, optional and renamed dependencies are all read by their real
package name. Every workspace package under `crates/`, at any depth and
whether or not a symbolic link leads there, needs a rule. Every manifest under
`crates/` must belong to a workspace member, a symbolic link under `crates/`
fails, and every workspace package must be under `crates/` or `examples/`.
A dependency is internal when it names any workspace package, whatever its
name and wherever cargo takes it from, so a crate cannot reach a forbidden
crate through a package under `examples/` either. Every local path package
that `Cargo.lock` records must be a workspace member, so an excluded or
outside package cannot stand in between, whether a path dependency, a dev
dependency, an example package or a `[patch]` entry brings it in. Every rule
must name workspace packages. A test builds a throwaway workspace that uses
each of these dependency forms, a nested member, a member without the
`neuradix-` prefix and an excluded path dependency, and requires them to be
read or reported. Dev and build dependencies and the dependencies of example
packages are still not checked against the rules, and neither are
dependencies that arrive through registry or git packages.
