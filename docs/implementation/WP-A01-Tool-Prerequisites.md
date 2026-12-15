# WP-A01: Required tools and unavailable checks

**Status:** recorded on 15 December 2026 as milestone step M02.02, against `main` at
[`7d360d0`](https://github.com/KevinBusuttil/neuradix-robotics-platform/commit/7d360d084dc9a5072f2a2e3110ca624b676083b9)
(the PR #37 merge) with this step's change to `crates/python/tests/worker.rs`. WP-A01 stays
partial until the three follow-ups below are closed. Gate A stays open.

This note defines what a check does when a tool it needs is missing, for Rust, Python, C++, AVR,
the MCU cross-builds and the independent recording tools. The audit behind it read every test
helper under `crates/` and `examples/`, every step of `.github/workflows/rust.yml`,
`tools/ci/mcu_actuator.sh` and the recording scripts. Each missing-tool case was then run with
the tool removed from `PATH` or replaced by a failing stand-in; nothing was uninstalled. The
results are recorded under M02.02 in the [delivery status](Delivery-Status.md).

## Rule

A check that needs a tool reports one of three outcomes: it passed, it failed, or it did not run
and is listed by name as not run. A missing or failing tool never produces a pass.

- **Development run:** `cargo test --locked --workspace` and the other commands in the
  [README](../../README.md#build-and-test), on a contributor's machine. A missing tool fails the
  test that needs it. The five tests listed under [Ignored tests](#ignored-tests) do not run by
  default; libtest lists each as `ignored` with its reason, so they are never counted as passed.
- **Required release check:** every job in `.github/workflows/rust.yml`, run on the revision to
  be released. Every step must pass. Each job installs or checks its tools before using them, so
  a missing tool fails the job. No step uses `continue-on-error`. The workflow's only `|| true`
  is in a diagnostic step that runs after a failure. The exit-code capture in the gateway step
  asserts exit 2 exactly.

The two kinds of run differ only in which checks run by default. A missing tool is treated the
same way in both.

## Tools

| Toolchain | Tools | Checks that use them | Tool missing, development run | Required release check |
|---|---|---|---|---|
| Rust | Rust 1.94.1 from `rust-toolchain.toml`, with `rustfmt` and `clippy`. `rustc` also compiles the generated Rust consumers in `neuradix-embedded-codegen:wire_compatibility`. | Every cargo command | Cargo does not run, or the test fails | Each job's toolchain step installs the pinned toolchain and prints its version |
| Python | `python3` on `PATH` | The `neuradix-python` suites `worker`, `heartbeat`, `bounded` and `resources`; the Python SDK `unittest` suite in `python/tests`; the `python-worker` example | Each fails. Before M02.02 the four `worker` tests returned early and reported a pass. | *Required host conformance tools* runs `python3 --version` before any test. *Bounded Python worker regressions*, *Tests (workspace)* and *Migrated command examples* then run the checks. |
| Linux launcher privilege rejection | Passwordless `sudo -n` from an unprivileged user | `neuradix-python:resources`, test `privileged_launcher_rejected` | Fails; it is never skipped | *Required host conformance tools* runs `sudo -n true`. The runner user has passwordless `sudo`. |
| C++ | `g++`, `c++` or `clang++` | `neuradix-embedded-codegen:conformance` and `:wire_compatibility` | Fails: `C++ conformance requires g++, c++, or clang++`, or `required test compiler missing` | *Required host conformance tools* runs `g++ --version` |
| AVR | `avr-g++` and `avr-size`, from `gcc-avr`, `avr-libc` and `binutils-avr` | The two tests in `neuradix-embedded-codegen:avr` | Ignored by default and listed with the reason. Run with `--ignored`, a missing compiler fails both tests. | Job *Arduino Uno codec ABI* installs the packages, prints both versions and runs the two tests once |
| MCU cross-builds | Rust targets `thumbv6m-none-eabi`, `thumbv7em-none-eabihf` and `riscv32imc-unknown-none-elf`; `llvm-nm` from the `llvm-tools` component, or else a system `llvm-nm` | `tools/ci/mcu_actuator.sh`, which is not a cargo test | The script uses `set -euo pipefail`. A missing target fails the build, and a missing `llvm-nm` exits 1. Known gap: [M02.02b](#follow-ups). | Job *MCU actuator cross-compilation* adds the targets and the component, then runs the script |
| Independent recording tools | A Python 3.13 virtual environment with `mcap` 1.3.1, `lz4` 4.4.4 and `zstandard` 0.23.0 from `crates/record/tests/fixtures/requirements.txt`; GNU time at `/usr/bin/time` | `generate.py --check`, `memory.py` and `verify_export.py` in `crates/record/tests/fixtures`. These are not cargo tests; the Rust tests read the committed hex fixtures. | A missing package fails the import, a different version fails the version check, and a missing `/usr/bin/time` fails the run. Known gap: [M02.02c](#follow-ups). | Steps *Pinned Python for independent MCAP fixtures*, *Independent MCAP fixtures and bounded import* and *Independent MCAP export and bounded writer memory* |

The trusted Python launcher refuses to run as root. Run as root, the `neuradix-python` suites
fail with `ResourceSetup { stage: Privileges }`. That is the intended refusal, not a missing
tool: run them as an unprivileged user.

`neuradix doctor` reports which tools it finds. It is a diagnostic, not a check, and it does not
fail when a tool is missing.

## Ignored tests

`cargo test --locked --workspace -- --ignored --list` lists five tests. Each runs in exactly one
required job, and no other step passes `--ignored` or `--include-ignored`.

| Target | Tests | Reason given | Run by |
|---|---|---|---|
| `neuradix-embedded-codegen:avr` | `avr_compiles_and_links_supported_scalars_within_uno_memory`, `avr_rejects_portable_binary64_header_with_explicit_diagnostic` | requires gcc-avr and avr-libc; mandatory in the AVR CI job | Job *Arduino Uno codec ABI*: `cargo test --locked -p neuradix-embedded-codegen --test avr -- --ignored --nocapture` |
| `neuradix-command-core:reservation_faults` | `f6_single_fault_full`, `f7_double_fault_sampled`, `f8_seeded_campaign_long` | release fault sweep (CI job reservation-faults) | Job *Generation reservation fault campaign (release)*: `cargo test --locked --release -p neuradix-command-core --test reservation_faults -- --ignored --nocapture` |

## Follow-ups

These are the remaining gaps. None is a plain missing-tool path. M02.02 stays open until all
three are closed.

- **M02.02a · Inventory self-test mutation dropped.** The self-test of
  `tools/ci/check_claim_inventory.py` builds its *merge into another branch* mutation from the
  first merge it finds off the first-parent line, and adds it only if a row names that merge's
  pull request. Since PR #39 merged into the M02.01 branch, the first such merge is PR #39's
  `77f0f39`, which no row names, so the mutation is no longer built and the self-test reports
  29 of 29 instead of 30 of 30 without failing. PR #6's merge, which rows `BASE.CODEC` and
  `BASE.AVR` name, is still available. The check itself still refuses a commit off the
  first-parent line; only its self-test lost that case. The fix is to take a merge whose pull
  request a row names, and to fail the self-test when no such mutation can be built.
- **M02.02b · MCU allocator scan.** In `tools/ci/mcu_actuator.sh`, the heap-allocator scan pipes
  `llvm-nm -u`, with its errors discarded, into `grep` inside an `if` under `pipefail`. If
  `llvm-nm` fails on that pass, even after printing a matching symbol, the condition is false and
  the script reports `no heap allocator references`. An `llvm-nm` that is absent, or that fails
  on every call, is already caught. The fix is to capture the output first, as the script's
  later symbol checks already do.
- **M02.02c · Recording-tool checks under optimisation.** Every check in `generate.py`,
  `verify_export.py` and `memory.py` is a bare `assert`. Under `python -O` or `PYTHONOPTIMIZE`,
  Python removes them and the scripts report success. The workflow sets neither. The fix is to
  replace them with explicit checks that exit non-zero.
