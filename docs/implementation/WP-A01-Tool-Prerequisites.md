# WP-A01: Required tools and unavailable checks

**Status:** recorded on 15 December 2026 as milestone step M02.02, against `main` at
[`7d360d0`](https://github.com/KevinBusuttil/neuradix-robotics-platform/commit/7d360d084dc9a5072f2a2e3110ca624b676083b9)
(the PR #37 merge) with this step's change to `crates/python/tests/worker.rs`. WP-A01 stays
partial until the independent Platform-lead review of M02.01 and M02.02 is done. The
follow-ups M02.02a, M02.02b and M02.02c below are fixed. Gate A stays open. M02.04 added the
device-vector tests to the C++, AVR and MCU rows, its independent Python check to the Python row,
and two ignored tests, one AVR and one MCU; it is integrated on `main` at `01ea453` through
PR #45 (see the [delivery status](Delivery-Status.md)). M02.07 adds the delegated cgroup v2 row and
24 ignored `neuradix-python` tests for the worker tree budget; it is integrated on `main` at
`40e1a4f` through PR #48. M02.08 adds no ignored test and no tool; its platform-only cases are
listed below; it is integrated on `main` at `a9ee98e` through PR #49. M02.09 adds no ignored test.
Its Python harnesses use the existing pinned Python venv (mcap 1.3.1, lz4 4.4.4, zstandard 0.23.0)
and GNU `time`. Its new Linux cargo test `neuradix-cli:mcap_memory` is the first cargo test that
needs GNU `time` at `/usr/bin/time`, and it runs `sh` for `ulimit -v`; see the recording-tools row.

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
  test that needs it. The 31 tests listed under [Ignored tests](#ignored-tests) do not run by
  default; libtest lists each as `ignored` with its reason, so they are never counted as passed.
- **Required release check:** every job in `.github/workflows/rust.yml`, run on the revision to
  be released. Every step must pass. Each job installs or checks its main tools before using
  them. Any other tool, such as GNU time or the AVR job's Rust toolchain, fails the step that
  uses it. Either way, a missing tool fails the job. No step uses `continue-on-error`. The
  workflow's only `|| true` is in a diagnostic step that runs after a failure. The exit-code
  capture in the gateway step asserts exit 2 exactly.

The two kinds of run differ only in which checks run by default. A missing tool is treated the
same way in both.

## Tools

| Toolchain | Tools | Checks that use them | Tool missing, development run | Required release check |
|---|---|---|---|---|
| Rust | Rust 1.94.1 from `rust-toolchain.toml`, with `rustfmt` and `clippy`. `rustc` also compiles the generated Rust consumers in `neuradix-embedded-codegen:wire_compatibility` and `:device_vectors`. | Every cargo command | Cargo does not run, or the test fails | Four jobs have a toolchain step that installs the pinned toolchain through `rustup show` and prints its version. The *Arduino Uno codec ABI* job has none: rustup installs the toolchain at its first cargo command. |
| Python | `python3` on `PATH` | The `neuradix-python` suites `worker`, `heartbeat`, `bounded` and `resources`; the Python SDK `unittest` suite in `python/tests`; the `python-worker` example; `crates/embedded-codegen/tests/fixtures/check_device_vectors.py`, standard library only, which is not a cargo test | Each fails. Before M02.02 the four `worker` tests returned early and reported a pass. | *Required host conformance tools* runs `python3 --version` before any test. *Independent device vectors and host projection reports*, *Bounded Python worker regressions*, *Tests (workspace)* and *Migrated command examples* then run the checks. |
| Delegated cgroup v2 (WP-A05 tree budget, M02.07) | Linux 5.14 or later with cgroup v2. `NEURADIX_TEST_CGROUP_PARENT` names an absolute cgroup v2 directory in which an unprivileged user may create directories, and the tests run as that user inside the same delegated subtree, so they can move processes into the leaves they create. `tree_memory` also needs `memory` in that directory's `cgroup.subtree_control` | The 24 ignored tests in `neuradix-python:tree`, `:tree_memory` and the `neuradix-python` library | Ignored by default and listed with the reason. Run with `--ignored`, a missing or relative variable, a directory that is not on cgroup v2, a kernel without `cgroup.kill` or a failed probe attachment fails every scenario with a message naming WP-A01, and a missing memory controller fails every `tree_memory` scenario. Never skipped | Job *Python worker tree budget (delegated cgroup v2)* creates the subtree with `sudo`, sets root-owned ceilings, delegates only the `workers` directory and two `cgroup.procs` files, moves its test shell into the supervisor cgroup and runs the 24 tests once as the runner user. It requires one evidence line per listed test, then fails if any process or leaf is left and removes the subtree |
| Linux launcher privilege rejection | Passwordless `sudo -n` from an unprivileged user | `neuradix-python:resources`, test `privileged_launcher_rejected` | Fails; it is never skipped | *Required host conformance tools* runs `sudo -n true`. The runner user has passwordless `sudo`. |
| C++ | `g++`, `c++` or `clang++`; `:device_vectors` also needs the AddressSanitizer and UndefinedBehaviorSanitizer runtimes | `neuradix-embedded-codegen:conformance`, `:wire_compatibility` and `:device_vectors` | Fails: `C++ conformance requires g++, c++, or clang++`, or `required test compiler missing` | *Required host conformance tools* runs `g++ --version` |
| AVR | `avr-g++`, `avr-gcc`, `avr-size` and `avr-nm`, from `gcc-avr`, `avr-libc` and `binutils-avr` | The three tests in `neuradix-embedded-codegen:avr` | Ignored by default and listed with the reason. Run with `--ignored`, a missing compiler fails all three tests, a missing `avr-size` fails both build tests, and a missing `avr-gcc` or `avr-nm` fails the device-vector test. | Job *Arduino Uno codec ABI* installs the packages, prints the compiler and `avr-size` versions and the three package versions, and runs the three tests once |
| MCU cross-builds | Rust targets `thumbv6m-none-eabi`, `thumbv7em-none-eabihf` and `riscv32imc-unknown-none-elf`; `llvm-nm` from the `llvm-tools` component, or else a system `llvm-nm` | `tools/ci/mcu_actuator.sh`, which is not a cargo test; the ignored test `neuradix-embedded-codegen:mcu_nostd`, which needs only the targets | The script uses `set -euo pipefail`. A missing target fails the build, and a missing `llvm-nm` exits 1. The allocator, manifest-digest and provisioning-symbol checks capture the `llvm-nm` listing before searching it, so a failing `llvm-nm` stops the script; an allocator listing without an undefined symbol fails as blind. The footprint check fails unless the footprint symbol is listed. Before [M02.02b](#follow-ups), a failing `llvm-nm` read as `no heap allocator references`. Run with `--ignored`, `mcu_nostd` fails with `required target missing` for a missing target. | Job *MCU actuator cross-compilation* adds the targets and the component, then runs the script and `mcu_nostd` |
| Independent recording tools | For `generate.py` and `verify_export.py`: a Python 3.13 virtual environment with `mcap` 1.3.1, `lz4` 4.4.4 and `zstandard` 0.23.0 from `crates/record/tests/fixtures/requirements.txt`. `memory.py` needs only the standard library; CI runs it with the pinned environment's Python in isolated mode (`-I`). GNU time at `/usr/bin/time` for `memory.py`, `verify_export.py` and, since M02.09, the Linux cargo test `neuradix-cli:mcap_memory`, which also runs `sh` for `ulimit -v`. | `generate.py --check`, `memory.py` and `verify_export.py` in `crates/record/tests/fixtures`, which are not cargo tests (the Rust tests read the committed hex fixtures), and `neuradix-cli:mcap_memory`. | A missing package fails the import, a different version fails the version check, and a missing `/usr/bin/time` fails the run; in `mcap_memory` a missing `/usr/bin/time` or `sh` fails the test. Every check exits non-zero when it fails, also under `python -O` or `PYTHONOPTIMIZE`. Before [M02.02c](#follow-ups) the checks were bare `assert`s, which those options remove. | Steps *Pinned Python for independent MCAP fixtures*, *Independent MCAP fixtures and bounded import*, *Independent MCAP export and bounded writer memory* and, for `mcap_memory`, *Legacy scalar recording migration regressions and bounded CLI* |

The trusted Python launcher refuses to run as root. Run as root, the `neuradix-python` suites
fail with `ResourceSetup { stage: Privileges }`. That is the intended refusal, not a missing
tool: run them as an unprivileged user.

Required checks also use tools that the table does not list: `git` and `python3` in the
*Merged-state claim inventory* job, which prints `python3 --version` first and needs the full
history; `ar` in `tools/ci/mcu_actuator.sh`; `timeout` around most CI steps; and `sleep` and
`true` in `neuradix-python` tests. Each fails the check that uses it when it is missing.

Two behaviours are not tool checks. Some suites compile only on some platforms: the four
`neuradix-python` integration suites `worker`, `heartbeat`, `bounded` and `resources`, and the two
tree-budget suites `tree` and `tree_memory`, only on Linux, and `neuradix-safety:reservation` only on
Unix. M02.08 adds `neuradix-cli:native_memory`, only on Linux, and single cases that compile only
there: in `neuradix-cli:native_bounds` the pipe, directory and MCAP-on-a-pipe cases on Linux, and in
`neuradix-record:bounded_native` the pipe case on Unix. M02.09 adds `neuradix-cli:mcap_memory`, only on
Linux; `memory.py` and `verify_export.py` already exit non-zero off Linux. Elsewhere they compile to no tests, and the
Linux CI runner runs them. Separately,
`UPDATE_GOLDEN=1` makes `neuradix-embedded-codegen:golden` rewrite its files instead of comparing
them. That is an explicit opt-in, and CI sets it only in the diagnostic step that runs after a
failure.

`neuradix doctor` reports the versions of `rustc`, `cargo` and `git`, and nothing about the other
tools. It is a diagnostic, not a check, and it does not fail when a tool is missing.

## Ignored tests

`cargo test --locked --workspace -- --ignored --list` lists 31 tests. Each runs in exactly one
required job, and no other step passes `--ignored` or `--include-ignored`.

| Target | Tests | Reason given | Run by |
|---|---|---|---|
| `neuradix-embedded-codegen:avr` | `avr_compiles_and_links_supported_scalars_within_uno_memory`, `avr_compiles_independent_device_vector_harness_within_uno_memory`, `avr_rejects_portable_binary64_header_with_explicit_diagnostic` | requires gcc-avr and avr-libc; mandatory in the AVR CI job | Job *Arduino Uno codec ABI*: `cargo test --locked -p neuradix-embedded-codegen --test avr -- --ignored --nocapture` |
| `neuradix-embedded-codegen:mcu_nostd` | `generated_codec_and_device_harness_build_for_bare_metal_targets` | requires the bare-metal Rust targets; mandatory in the MCU CI job | Job *MCU actuator cross-compilation*: `cargo test --locked -p neuradix-embedded-codegen --test mcu_nostd -- --ignored --nocapture` |
| `neuradix-command-core:reservation_faults` | `f6_single_fault_full`, `f7_double_fault_sampled`, `f8_seeded_campaign_long` | release fault sweep (CI job reservation-faults) | Job *Generation reservation fault campaign (release)*: `cargo test --locked --release -p neuradix-command-core --test reservation_faults -- --ignored --nocapture` |
| `neuradix-python:tree` | 17 delegated scenarios, from `descendant_cpu_aggregated` to `local_control_continues_under_tree_enforcement` | needs NEURADIX_TEST_CGROUP_PARENT, a delegated cgroup v2 directory (WP-A01) | Job *Python worker tree budget (delegated cgroup v2)*: `cargo test --locked -p neuradix-python --test tree -- --ignored --nocapture` |
| `neuradix-python:tree_memory` | `memory_budget_exceeded_kills_tree`, `ancestor_memory_limit_not_attributed`, `memory_within_budget_measured`, `large_tree_cleanup_measured` | needs NEURADIX_TEST_CGROUP_PARENT with the memory controller delegated (WP-A01) | The same job: `cargo test --locked -p neuradix-python --test tree_memory -- --ignored --nocapture` |
| `neuradix-python` (library) | `tree::tests::leaf_names_are_never_adopted`, `tree::tests::attach_verifies_membership`, `process::linux::tests::deferred_leaf_holds_admission_until_removed` | needs NEURADIX_TEST_CGROUP_PARENT, a delegated cgroup v2 directory (WP-A01) | The same job: `cargo test --locked -p neuradix-python --lib -- --ignored --nocapture` |

## Follow-ups

These are the gaps that M02.02 left. None is a plain missing-tool path. M02.02a is outside the
missing-tool scope altogether; it was found while verifying M02.02. M02.02a, M02.02b and
M02.02c are now fixed. M02.02 stays open until its independent review is done.

- **M02.02a · Inventory self-test mutation dropped (fixed).** The self-test of
  `tools/ci/check_claim_inventory.py` built its *merge into another branch* mutation from the
  first merge it found off the first-parent line, and added it only if a row named that merge's
  pull request. PR #37 merged the M02.01 branch into `main` as `7d360d0`. That made PR #39's
  merge `77f0f39` a second parent, and the first such merge. No row names PR #39, so the
  mutation was no longer built, and the self-test reported 29 of 29 instead of 30 of 30 without
  failing. On the branch head `77f0f39` itself, the self-test still reported 30 of 30 (push run
  49575293620). PR #37's pull-request run 49575311996, which tested the merge with `main`,
  already printed 29 of 29 before PR #37 merged. The drop went unnoticed because the self-test
  still passed. The check itself still refused a commit off the first-parent line; only its
  self-test lost that case. The self-test now takes, in pull-request order, a merge off the
  first-parent line whose pull request a row names: PR #6's `e893bfe`, named by rows
  `BASE.CODEC` and `BASE.AVR`. When there is none, it reports the case as not built and fails.
  It rejects 30 of 30 again.
- **M02.02b · MCU allocator scan (fixed).** In `tools/ci/mcu_actuator.sh`, the heap-allocator
  scan piped `llvm-nm -u`, with its errors discarded, into `grep` inside an `if` under
  `pipefail`. If `llvm-nm` failed on that pass, even after printing a matching symbol, the
  condition was false and the script reported `no heap allocator references`. An absent
  `llvm-nm` was already refused. One that failed on every call was stopped by the next check,
  with the wrong message. The scan now captures the listing first, so a failing `llvm-nm` stops
  the script with its error in the log, and a listing without an undefined symbol fails as
  blind. Verifying the fix found a second fault in that next check, the manifest-digest check.
  It piped `llvm-nm -C` into `grep -q`, which stops reading at its first match, so `llvm-nm`
  could fail on SIGPIPE: the toolchain's LLVM 21 build is killed by it, and LLVM 18's exits
  with status 74. The check then reported `manifest digest check not compiled` for objects that
  contain the function. That failed safe, but at random, at a rate that varied between rounds:
  in this step's measurements, 2 of 1,200 runs of the pipe with the toolchain's `llvm-nm` and
  131 of 200 on the riscv32imc objects with LLVM 18's; a reviewer saw 5 of 200 on the thumbv6m
  objects with the toolchain's. That listing is now captured first too.
- **M02.02c · Recording-tool checks under optimisation (fixed).** The content checks in
  `generate.py`, `verify_export.py` and `memory.py` were bare `assert`s: the version pins, the
  fixture bytes, the record structure, the RSS budgets and the growth limit. Under `python -O`
  or `PYTHONOPTIMIZE`, Python removed them, so a violation reported success. `verify_export.py`
  then still printed its `exact semantic/structure/CRC agreement` line, even for a file that
  another writer had made. The exit-status checks (`subprocess.run(..., check=True)`) still
  applied, and so did the reader's CRC validation. But `mcap` 1.3.1 checks a data-section CRC
  only when it is non-zero and never checks the footer's summary CRC, so a wrong summary CRC or
  a zero data-section CRC also passed. The workflow sets neither option. The 26 asserts are now
  29 explicit checks, each of which exits with status 1 and names what failed: the three chained
  comparisons in `verify_export.py`, for the two CRCs and the file magic, became two checks
  each.
