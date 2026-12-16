# WP-A03: Independent device conformance vectors and board result format

**Status:** built in milestone step M02.04 on branch `claude/modest-clarke-leqhcd`, based on `main`
at `8ad6f45` (the PR #44 merge), and integrated on `main` at `01ea453` through PR #45. The
independent review is pending. WP-A03 stays open: physical board
vectors, measured stack and timing, and the native MCU profile remain. Proposed owner: Embedded.
Proposed independent reviewer: Contracts/runtime ([M01 decision record, section
7](../product/M01-Decision-Record.md#7-proposed-owners-and-independent-reviews-for-the-a-packages)).
No role holder is confirmed.

**Rule 2 overlap.** This step changes `crates/embedded-codegen/tests/avr.rs` and
`crates/embedded-codegen/tests/common/mod.rs`. `avr.rs` is a conformance fixture of
[RFC-0024](../rfcs/RFC-0024-Target-ABI-Wire-Layout-and-Cross-Device-Conformance.md) section 13,
which the Embedded role is proposed to review. The change adds a test and narrows the binary64
assertion; it removes nothing. The RFC text is unchanged. The RFC reviewer declares this change
under rule 2.

Plan reference: [WP-A03](../Neuradix_Implementation_Plan_v0.4.md#wp-a03-target-aware-numeric-projections).
Acceptance traced: "Actual Uno-toolchain builds reject unsupported binary64 safely. Board-generated
supported payloads match host golden vectors, including boundaries, non-finite values where allowed
and endianness. No eight-byte copy targets a four-byte double." This step supplies the vectors, the
harness and the result format. It does not run a board.

## What the step adds

| Item | Location |
|---|---|
| Hand-written vector set, format `neuradix.device-vectors.v1` | `crates/embedded-codegen/tests/fixtures/tiny-telemetry.vectors.json` |
| Set parser, harness emitters, transcript checker and report | `crates/embedded-codegen/src/device_vectors.rs` |
| Host runs, checker tests, coverage guard | `crates/embedded-codegen/tests/device_vectors.rs` (10 tests) |
| Independent check of the set, standard-library Python only | `crates/embedded-codegen/tests/fixtures/check_device_vectors.py` (CI build-test job) |
| AVR build of the same harness; stricter binary64 refusal | `crates/embedded-codegen/tests/avr.rs` (3 ignored tests in the AVR job, and a test of the symbol-scan logic that needs no AVR tool) |
| Bare-metal Rust build of the codec and harness | `crates/embedded-codegen/tests/mcu_nostd.rs` (1 ignored test, MCU job) |

The set covers the `tiny-telemetry` fixture contract: `bool`, `float32`, `int32`, `int64`,
`uint32` and `uint64`, 29 bytes. It has 15 vectors and 14 malformed cases.

- **Integers:** minimum, minimum + 1, −1, 0, maximum − 1 and maximum for both signed types; 0, 1,
  the sign bit, maximum − 1 and maximum for both unsigned types.
- **binary32:** ±0, the smallest and largest subnormal, the smallest normal, the largest finite of
  each sign, ±infinity, a quiet NaN with payload, a negative quiet NaN, and two signalling NaNs.
- **Byte order:** two vectors in which every multi-byte field has distinct octets: one where each
  field's most significant octet is below 0x80, and one where each is 0x80 or above. The coverage
  test requires both.
- **Malformed:** `bool` octets 2, 0x80 and 0xff; lengths 28, 30 and 0; and eight peer identities:
  the schema ID, the scalar-v1 wire ID of the same layout, a foreign wire ID of the same width, the
  wire ID less its last digit, the wire ID plus a digit, the wire ID in upper case, the unversioned
  legacy label and an empty string. The parser checks that each case shows exactly its declared
  cause and no other, including a `bool` octet inside a short or long payload. It also requires at
  least one case for each cause the layout allows: `length` and `peer` always, `bool-range` when
  the layout has a `bool`.

binary64 has no vectors: the AVR profile refuses it. The host binary64 special values stay in
`cross_language.rs`.

## Why the vectors are independent

The set states each value as a decimal integer or a float bit pattern, and each expected payload as
hex written by hand, one group per field. No Neuradix codec wrote them.

`check_device_vectors.py` checks the set without Neuradix code, using the Python standard library.
It first reproduces the RFC-0024 worked schema ID and wire ID for `vehicle-depth@1.0.0`, so its
hashing rules follow the RFC text. It then reads `tiny-telemetry.yaml` with a deliberately narrow
reader, derives the schema ID under RFC-0024 section 4 and the scalar v2 and v1 wire IDs under
section 5, and compares them with the set. It re-derives every vector's bytes with `struct`, checks
every malformed case's cause, and prints `NRXV_INDEPENDENT_CHECK=` with all four identities: the set
digest, the schema ID and both wire IDs. Like the Rust parser, it refuses a set file with unknown or
repeated keys, no vector, or malformed or repeated case names, and it refuses non-ASCII contract
text, because RFC-0024 does not yet pin the identity's JSON escaping. CI runs it in the build-test
job. Before this script was committed, the first checks of
the set used scratch scripts that took the schema ID from generator output; the committed script
replaces them and derives it from the contract.

In Rust, the test `hand_written_bytes_rederive_from_values_without_the_codec` repeats the
value-to-byte check from the raw JSON with the standard library's `to_le_bytes`, without the library
parser. The parser itself refuses a set whose values and bytes disagree.
`set_digest_and_identity_are_pinned_independently` pins the file's SHA-256, so a fixture change has
to update the pin in the same commit.

The harness never compares its output with expected values, and the codec under test produces no
expected value or byte string. It builds each value from its bit pattern with `memcpy` in C++, or
`from_bits` and casts in Rust, so no decimal or float literal stands between the set and the
projection. It encodes those values and reports the bytes. It gives the hand-written bytes to the
decoder as input and reports the decoded bit patterns. For malformed cases the C++ harness compares
its own output struct before and after the decode, only to report whether a refusal changed it.
Only the host checker compares the report with the set.

The generator's own `golden_vectors` and `cpp_conformance_main` stay as regression checks. They
encode with the standard library in the generator's field order and decode with the receiver's own
wire ID, so they are not independent evidence.

## Harness

`cpp_device_harness(contract, set)` emits one C++11 source for the header from
`generate_cpp_for_target`. It compiles unchanged on a host and for AVR. On AVR its tables move to
program memory and are copied out with `memcpy_P`. The decoder receives the set's producer wire ID
as data, never the receiver's `WIRE_ID` constant (RFC-0024 section 7). Before each encode the
output buffer is filled with `0xa5`. Before each malformed decode the output struct is filled with
`0xa5` and compared afterwards, so C++ reports whether a refusal left its output unchanged.

The caller supplies one function and calls one:

```cpp
extern "C" void nrxv_line(const char* line);  // write one transcript line
extern "C" unsigned long nrxv_run(void);      // run every case once; returns case records
```

On a board, `nrxv_line` would write to the serial port. The sketch, its serial settings and the
capture belong to M04.05 and M04.07; this step provides no board wrapper.

`rust_device_harness(contract, set)` emits a module that uses only `core` and a fixed line buffer.
Include the generated codec as a sibling module named `codec`, then call `nrxv::run(&mut sink)`.

## Transcript format `NRXV1`

One record per line, in ASCII, each line ending in `\n` or `\r\n`:

```text
NRXV1 BEGIN <set-digest> <reported-wire-id> <cpp|rust>
NRXV1 TOOL <key> <value>                     zero or more, before any case
NRXV1 ENC <vector> <length> <hex>            encode of the vector's values
NRXV1 DEC <vector> <field-hex>... | refused  decode of the hand-written bytes
NRXV1 BAD <case> <outcome>                   one per malformed case
NRXV1 END <case-records>
```

- Each vector reports `ENC` and then `DEC`, in set order, followed by every `BAD` case.
- `<reported-wire-id>` is the `WIRE_ID` constant compiled into the device's projection. It is
  reported, not attested.
- `DEC` prints each field's bit pattern as big-endian hex, two digits per wire octet, in layout
  order. `bool` prints its stored octet.
- A C++ `BAD` outcome is `refused-unchanged`, `refused-changed` or `accepted`. Rust has no output
  parameter and reports `refused` or `accepted`.
- A harness that cannot fit a line in its buffer reports `NRXV1 OVERFLOW`.

An excerpt of the host C++ run, from GCC 13.3.0:

```text
NRXV1 BEGIN sha256:570465ff7af898b7a8b7875a64a9a62c715279dc8417ee51b23792bb01169057 sha256:886b194151a1034392cdfbb37692f44a756ad9841dae889a5c84b23de39e207a cpp
NRXV1 TOOL compiler 13.3.0
NRXV1 TOOL cplusplus 201103L
NRXV1 TOOL abi char-bit=8 float=4 double=8 long=8 pointer=8 endian=little
NRXV1 ENC byte-order 29 01db0f4940010203040102030405060708111213141112131415161718
NRXV1 DEC byte-order 01 40490fdb 04030201 0807060504030201 14131211 1817161514131211
NRXV1 BAD peer-empty refused-unchanged
NRXV1 END 44
```

`check_transcript(set, transcript, execution)` counts and ignores other lines before `BEGIN`, such
as boot output, and after `END`. It fails the run on any `NRXV1` record before `BEGIN` or after
`END`: the capture missed the start of a run, or the device ran again, for example after a reset or
from a sketch that calls the harness in a loop. Start the capture before the board resets. Between
`BEGIN` and `END` it fails the run on:

- any line that is not an `NRXV1` record;
- a missing, repeated, reordered or unknown record;
- a mismatched record;
- an empty token, `OVERFLOW`, or a `TOOL` record after the first case;
- a second `BEGIN`;
- a set digest or wire ID other than the set's;
- an unknown language;
- an `END` whose count differs from the case records received;
- a transcript with no `BEGIN` or no `END`.

C++ refusals must be `refused-unchanged`.

## Report format `neuradix.device-vector-report.v1`

`DeviceVectorReport::to_json` writes compact JSON with sorted keys.

| Field | Meaning |
|---|---|
| `format` | `neuradix.device-vector-report.v1` |
| `set_digest`, `contract`, `wire_id` | The set the host compared against |
| `execution` | `host-native`, `simulated` or `physical-board`, as declared by the collector. The checker cannot verify it. |
| `language`, `reported_set_digest`, `reported_wire_id` | From `BEGIN` |
| `tools` | Device-reported `TOOL` records, informative only |
| `expected`, `executed`, `matched` | Case records in the set, distinct ones received, and ones that matched |
| `verdict` | `pass` only if every expected record matched and no problem was found |
| `cases` | Every expected record in set order: `matched`, `mismatched` with expected and reported text, or `missing` |
| `problems` | Structural failures |
| `ignored_lines` | Non-record lines outside `BEGIN` .. `END` |

The report records the test identity (set and contract), expected, actual and pass or fail. It has
no not-run state: a report exists only for a transcript, and an empty or truncated transcript
fails. For a physical run, the M04.07 collector adds the remaining plan section 6 fields: the
versioned run or artifact identity; source and deployment hashes; host, board, toolchain and OS;
peripheral and firmware versions; workload, calibration, clock and transport settings; limitations;
the raw log; and the reviewer. The collector also records NOT RUN for a planned run that produced
no transcript. The checker cannot authenticate a device or tell a real transcript from a forged
one. The approved procedure and the retained raw log do that.

## Results at this step

Checks ran on Linux with Rust 1.94.1, g++ 13.3.0 and Python 3.13.18. The AVR packages are those
Ubuntu 24.04 provides, the same versions as the CI job: `gcc-avr` 1:7.3.0+Atmel3.7.0-1 (avr-g++
7.3.0), `avr-libc` 1:2.0.0+Atmel3.7.0-1 and `binutils-avr` 2.26.20160125+Atmel3.7.0-2.

| Evidence | Class | Result |
|---|---|---|
| Independent Python check of the set and identities | Executed on the host, no Neuradix code | PASS: the RFC-0024 example reproduced; schema ID, both wire IDs and the set digest equal the pins; 15 vectors and the causes of all 14 malformed cases re-derived |
| Host C++: the portable and `avr-uno` headers, each at `-O2` and under AddressSanitizer and UndefinedBehaviorSanitizer | Executed on the host | PASS: 44 of 44 records matched in each of the four runs |
| Host Rust: the generated `no_std` module with the Rust harness | Executed on the host | PASS: 44 of 44 |
| The same C++ harness built for ATmega328P with the flags of the existing AVR gate and a stub sink | Compiler-checked | PASS: builds and links with `-Werror` |
| AVR static image | Measured, from the linked ELF | text 7,334 B, data 354 B, bss 169 B: 7,688 B of flash and 523 B of static SRAM. Excludes the Arduino core and serial driver. |
| AVR stack | Estimated with `-fstack-usage` | 517 B: the sum of the 13 static frames GCC reports for the code compiled here. On AVR each figure already includes the 2 B return address. Linked libgcc and avr-libc routines, such as the 64-bit shifts, are not counted, and the call graph is not checked, so this is an estimate, not a bound. Static SRAM plus this estimate is 1,040 B of 2,048 B. |
| AVR stack | Measured at run time | NOT RUN: needs a board or simulator run |
| AVR vectors in a simulator | Simulated | NOT RUN: no simulator in the gate. Ubuntu packages `simavr`; a run there would be labelled `simulated`, not physical. |
| Physical Uno vectors | Physical board | NOT RUN: M04.07, with an authorised device, operator and procedure |
| No soft-float routine linked | Symbol check with `avr-nm` | PASS: the listing names `main`, `nrxv_run` and `nrxv_line`, so it is not blind, and has none of 22 soft-float routine names and no `__fp_` symbol |
| binary64 refusal on AVR | Compiler diagnostic | PASS: for `vehicle-depth` and for `tiny-telemetry` with a `float64` field added, the only error is the binary64 static assertion at its line in the header |
| Bare-metal Rust: codec and harness for `thumbv6m-none-eabi`, `thumbv7em-none-eabihf`, `riscv32imc-unknown-none-elf` | Cross-build only | PASS: each builds with `-Dwarnings`; nothing executed |

Identities retained:

| Item | Value |
|---|---|
| Vector set SHA-256 | `sha256:570465ff7af898b7a8b7875a64a9a62c715279dc8417ee51b23792bb01169057` |
| Producer wire ID (`neuradix.scalar-le.v2`) | `sha256:886b194151a1034392cdfbb37692f44a756ad9841dae889a5c84b23de39e207a` |
| Schema ID | `sha256:f247e1c86fd8b6361352e9d14a303ee75e578214ffbc98c1442e13be6ff560f3` |
| Wire ID of the same layout under `neuradix.scalar-le.v1` | `sha256:e0900f478cfc19037f021527b76718dd3244963fdaafbd90675e7fa454ef99db` |

`NRXV_INDEPENDENT_CHECK=` carries all four. The AVR and bare-metal tests print
`NRXV_AVR_EVIDENCE=` and `NRXV_NOSTD_EVIDENCE=` lines with the set digest, the producer wire ID and
the tool versions, and the AVR line adds the size and stack figures. They do not print the schema ID
or the scalar-v1 wire ID. The host tests print each report as `NRXV_HOST_CPP_REPORT` and
`NRXV_HOST_RUST_REPORT` lines. Those appear only with `--nocapture`, so the build-test job runs
`device_vectors` with it.

**Faults the vectors detect.** Each change was made to a generator, run, and reverted:

| Change | New records that failed |
|---|---|
| C++ and Rust encode big-endian | Every vector with a non-zero multi-byte field |
| C++ and Rust decoders accept any `bool` octet | `bool-two`, `bool-high-bit`, `bool-all-ones` |
| C++ and Rust compare the peer ID as a prefix | `peer-truncated-wire-id`, `peer-empty` |
| C++ and Rust decode floats through `+ 0.0` | `float32-negative-zero` and both signalling NaNs |
| C++ clears its output before the checks | All 14 malformed cases (`refused-changed`) |
| C++ and Rust accept a longer payload | `long-by-one` |
| C++ copies 64-bit fields through 32 bits | Every vector with a 64-bit field outside 32 bits |

The existing suites also caught each change.

The review of this step added rules to the parser, the checker and the AVR test. Each was checked
the same way. Reverting the bool check for short or long payloads, the per-cause requirement, the
failure on records outside `BEGIN` .. `END` or the float-width rule makes a test fail. The
symbol-listing guard is a helper with its own test, which needs no AVR tool: removing the guard
fails that test, and with the guard kept, stripping the ELF fails the AVR test.

## Limits and open work

- One contract. A board run of another contract needs its own hand-written set.
- The checker trusts the transcript. Device identity, firmware identity and authentication
  belong to WP-B06 and M04.07.
- The Rust harness reports no toolchain record; its runner records the toolchain. No CLI wraps the
  checker yet; M04.07's collector uses the library.
- The stub sink is not the full application. M04.05 measures the complete sketch, which also
  carries drivers, interrupts, serial handling and a stack reserve.
- WP-A03 remains open until a board run, measured stack and timing, and the native MCU profile
  exist and are independently reviewed.
