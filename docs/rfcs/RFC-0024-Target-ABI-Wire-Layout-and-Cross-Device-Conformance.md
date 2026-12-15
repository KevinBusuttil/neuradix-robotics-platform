# RFC-0024 — Target ABI, Wire Layout and Cross-Device Conformance

- Status: Proposed, not adopted. Drafted in M02.03 from the WP-A02 code on `main`. Section 1 says
  who can adopt it. Until then the [Gate A note](../implementation/Gate-A-Embedded-Wire-and-ABI.md)
  stays the implementation record, and this text changes no public contract.
- Owner role (proposed): Contracts/runtime. Independent reviewer role (proposed): Embedded. No
  role holder is confirmed.
- Authoritative spec: [Functional Specification v0.6](../Neuradix_Robotics_Platform_Functional_Specification_v0.6.md)
  §10.4 and §10.6; plan
  [WP-A02](../Neuradix_Implementation_Plan_v0.4.md#wp-a02-semantic-and-wire-identities)
- Crates: `neuradix-contracts` (`canonical`, `layout`, `channel`), `neuradix-embedded-codegen`,
  `neuradix-embedded-transport`, `neuradix-gateway`, `neuradix-record` (`legacy_scalar`)
- Related: [RFC-0002](RFC-0002-Contract-Format-and-Code-Generation.md) (amended on adoption, see
  section 16), [RFC-0004](RFC-0004-Transport-Neutral-Data-Plane.md),
  [RFC-0013](RFC-0013-CLI-Command-Output-and-Automation-Contract.md),
  [RFC-0014](RFC-0014-Embedded-Runtime-and-Board-Support.md),
  [RFC-0015](RFC-0015-Recording-and-Deterministic-Replay.md); plan
  [WP-B06](../Neuradix_Implementation_Plan_v0.4.md#wp-b06-serial-gateway-and-device-sessions)
- Evidence: [compact channel binding](../implementation/WP-A02-Compact-Channel-Binding.md),
  [reference gateway](../implementation/WP-A02-Reference-Gateway.md),
  [legacy recording migration](../implementation/WP-A02-Legacy-Recording-Migration.md), and the
  conformance fixtures in section 13

The key words MUST, MUST NOT, SHOULD and MAY are normative once this RFC is adopted. Each rule
names the code that implements it today. Error variant names and exit codes are informative unless
a rule says otherwise: rejection is normative, and the spelling of the rejection is not.

## 1. Status and adoption authority

| Item | Record |
|---|---|
| Drafted by | An automated Claude Code session in M02.03. Under rule 1 of the [M01 decision record](../product/M01-Decision-Record.md#7-proposed-owners-and-independent-reviews-for-the-a-packages), the person who directed that session counts as the author. |
| Who can adopt | Proposed, not settled: section 7 of the M01 decision record is "a proposal for the owners to accept or change". Its A02 row names the platform lead, through design review, and says: "RFC-0024 is adopted through design review, not by its author." If the platform lead directed this draft, the platform lead is its author under rule 1 and cannot adopt it. This RFC proposes that another platform-level owner, or an external design reviewer, then adopts it, named in the design-review record. |
| Required review | An independent review by the Embedded role, the proposed A02 reviewer, who did not write or direct this draft. If one person holds both roles, another person or an external reviewer takes the review. Under rule 2 the reviewer declares any own M02 change that touches the same files: Embedded owns M02.04 (WP-A03), which extends `crates/embedded-codegen/tests`, where several fixtures in section 13 live. If this RFC alters such a pending change, another reviewer takes the review. The reviewer records PASS, FAIL or NOT RUN against the WP-A02 acceptance and the M02.03 checks. |
| Order | This RFC proposes the independent review first, then adoption, which cites the review record. The M01 row names both but does not order them. |
| Who cannot adopt | The author, including the person who directed the automated session; the session itself; any automated review, which is recorded as a check and never as the review. |
| Blockers | No role holder is confirmed ([M01 decision record, section 5](../product/M01-Decision-Record.md#5-actual-capacity)). The repository has no written design-review procedure. |
| Until adopted | This RFC stays Proposed and WP-A02 stays open. The M02 decision records this status. |
| On adoption | Set Status to Accepted with the date, the reviewer role and a link to the review record. Apply the RFC-0002 amendment (section 16). Resolve or carry each open question (section 16). Update the [backlog row](../Neuradix_RFC_Backlog_v0.4.md#new-reserved-decision-slots). |

## 2. Problem

Before WP-A02, generated embedded codecs wrote fields in authored declaration order, with no codec
version, and identified a payload only by its semantic schema hash. That hash ignores field order.
Two endpoints generated independently from the same contract with equal-width fields authored in
another order therefore exchanged values silently. The authentic c8aa467 recording shows it:
`depth` and `uncertainty` swap when its bytes are read as v2 (test `l4` in
`crates/record/tests/legacy_migration.rs`).

WP-A02 fixed this in five crates and four implementation notes. No single normative text yet says
what a conforming endpoint, manifest, board table, gateway or migrator must do. The
[RFC backlog](../Neuradix_RFC_Backlog_v0.4.md#new-reserved-decision-slots) reserves 0024 for that
decision, required before the A02 and A03 public contracts stabilise.

## 3. Requirements

Spec §10.6 says: "Compact embedded identifiers SHALL resolve to full schema/layout/deployment
identities through a verified manifest with collision and session handling." The table splits that
sentence into three rows, because WP-A02 meets only the first.

| Source | Requirement | Where decided | Met by WP-A02 |
|---|---|---|---|
| §10.6 | Separate definitions of semantic and wire-layout identity | Sections 4, 5 | Yes |
| §10.6 | An order-independent hash does not authorise decoding | Sections 5, 7 | Yes |
| §10.6, NRX-PLAT-004 | Generated endpoints check representation and codec version | Sections 6, 7 | Yes, at build and decode time |
| §10.6, NRX-PLAT-004 | No blind binary64 copy; unsupported precision fails or is a versioned conversion | Section 6 | Fails; no conversion exists |
| §10.6 | Compact IDs resolve to full schema and layout identities through a verified manifest, with collision handling | Sections 8, 9 | Yes |
| §10.6 | ... and to a deployment identity | Sections 8, 12 | No: a manifest entry carries no deployment identity, which exists only as a configured claim; open question Q10 |
| §10.6 | ... and with session handling | Section 12 | No: WP-B06 |
| §10.6, NRX-EMB-012 | Host round trips do not prove board conformance | Section 13 | Host and compile/link evidence only |
| §10.4 | Patch versions MUST be wire compatible | Section 10 | No: conflict, open question Q1 |
| §10.4 | Minor versions MAY add optional fields and compatible enum values | Section 10 | No: conflict, Q1. A minor release also changes the wire identity, and scalar v2 has no optional fields or enum types |
| NRX-PLAT-003 | Deployment identity includes wire layouts | Section 8 | Supplies wire IDs and the manifest digest; their inclusion in a deployment identity is decided outside this RFC (Q10) |
| NRX-EMB-002 | Bounded communication buffers | Sections 8, 9 | Yes: fixed table capacity, manifest and body limits |
| NRX-EMB-004, NRX-EMB-017 | Generated C/C++ endpoints; AVR through generated C++ | Sections 6, 7 | Yes, compile and link only on AVR |
| NRX-EMB-005 | Nodes expose contract identities | Section 12 | Compiled constants only; board-reported identity is WP-B06 |
| WP-A02 acceptance | Reordered equal-width endpoints decode identically or reject; mixed codecs and ID collisions cannot silently decode; a migration fixture is preserved | Section 13 | Yes, with the limits in section 12 |

## 4. Semantic identity

`schema_identity` (`crates/contracts/src/canonical.rs`) is the semantic identity of a contract.

- The preimage is compact JSON (no whitespace) with the keys of every object sorted, of this
  shape: `{"apiVersion", "kind", "metadata": {"name", "namespace", "version"}, "payload":
  {"fields": [{"name", "type", "unit"}]}, "semantics": {"authoritativeTimestamp", "clockDomain",
  "frame", "maximumAgeNanos"}}`. The field list is nested under `payload.fields` and sorted by
  name; `unit` is omitted when the contract gives none. `version` is the SemVer string,
  `maximumAgeNanos` the normalised maximum age in nanoseconds as a decimal string, and every other
  value the contract's string. Escaping is not yet pinned (Q2).
- `spec.description` and `spec.delivery` are not part of it.
- For `vehicle-depth@1.0.0` the preimage is:

  ```text
  {"apiVersion":"contracts.neuradix.io/v1alpha1","kind":"StreamContract","metadata":{"name":"vehicle-depth","namespace":"io.neuradix.navigation","version":"1.0.0"},"payload":{"fields":[{"name":"depth","type":"float64","unit":"m"},{"name":"uncertainty","type":"float64","unit":"m"}]},"semantics":{"authoritativeTimestamp":"measurement","clockDomain":"monotonic","frame":"vehicle/base","maximumAgeNanos":"100000000"}}
  ```

- `schema_id` is `sha256:` followed by 64 lowercase hex digits of SHA-256 of the preimage. For
  `vehicle-depth@1.0.0` it is
  `sha256:4c9c5d9381658f7779ef0d3ef11eda3f29006f7e751d06dba40a12d6f4ce2a73`.
- It is independent of field order. It MUST NOT authorise decoding. Generated decoders compare only
  the wire identity, and both languages refuse a schema ID offered as the peer identity.

## 5. Ordered wire identity and the scalar v2 layout

`WireLayout::for_contract` (`crates/contracts/src/layout.rs`) defines the only layout used by both
generators and by the golden vectors.

1. The codec is `neuradix.scalar-le.v2`. It replaces the unversioned declaration-order codec.
2. Fields are sorted by name (byte-wise; names are ASCII). Offsets start at 0 and are cumulative,
   with no header, alignment or padding. `wire_len` is the sum of the field widths; the sum is
   checked for overflow.
3. The descriptor is the compact JSON of `{codec_id, schema_id, wire_len, fields: [{name, ty,
   offset, size}]}` in that order. `wire_id` is `sha256:` followed by the hex SHA-256 of the
   descriptor. For `vehicle-depth@1.0.0` it is
   `sha256:4780f56bd7e4780987152907da8156c19dd2946470bc550c35abb16285d7b11d`, 16 bytes, `depth` at
   offset 0 and `uncertainty` at 8, from this descriptor:

   ```text
   {"codec_id":"neuradix.scalar-le.v2","schema_id":"sha256:4c9c5d9381658f7779ef0d3ef11eda3f29006f7e751d06dba40a12d6f4ce2a73","wire_len":16,"fields":[{"name":"depth","ty":"float64","offset":0,"size":8},{"name":"uncertainty","ty":"float64","offset":8,"size":8}]}
   ```

4. Because the descriptor embeds `schema_id`, any semantic change changes `wire_id`, even when every
   offset is unchanged: a unit, a frame, or a version, including a patch or minor release. Section
   10 states the consequence.
5. Equal-width authored reordering changes neither identity. Host `generate_rust` structs keep
   declaration order for presentation and carry no codec; they are not a wire format.
6. A receiver MUST NOT infer a wire layout from a schema ID, a name or a length.

## 6. Scalar representation, precision and target ABI

| Contract type | Width | Encoding |
|---|---|---|
| `float64`, `int64`, `uint64` | 8 | Little-endian. IEEE-754 binary64 for `float64`. Two's complement for signed integers. |
| `float32`, `int32`, `uint32` | 4 | As above, with binary32 for `float32`. |
| `bool` | 1 | Encoders write 0 or 1. Decoders refuse any other byte. |
| `string` | — | Refused by the layout (`LayoutError::UnsupportedType`). |

- Floating-point values are moved bit for bit: signed zero, infinities, NaN payloads and subnormals
  survive both languages. No canonicalisation is applied, and a finite-value policy is a contract
  or component concern, not a codec one.
- A value is never narrowed implicitly. The `avr-uno` C++ target refuses any `float64` field
  before emitting code (`CodegenError::UnsupportedTargetType`; the CLI exits 3, reports the error
  and creates no output directory or file). A conversion would be a separate, explicitly versioned
  component.
- Every generated C++ header asserts its ABI at compile time: `CHAR_BIT == 8`; for binary64,
  `sizeof(double) == 8`, `FLT_RADIX == 2`, `DBL_MANT_DIG == 53` and `DBL_MAX_EXP == 1024`; the
  binary32 analogues when `float32` is used; and matching float and integer byte order where the
  compiler defines both macros. A portable binary64 header does not compile with `avr-g++`.
- The in-memory struct is not the wire. Encoders and decoders work field by field with shifts, so
  integer values do not depend on host byte order or struct padding.
- Assumptions: C++11 is the minimum dialect. Signed decode converts `uintN_t` to `intN_t`, which is
  implementation-defined before C++20 and two's complement on every supported compiler.

## 7. Generated endpoint contract

| | Rust (`no_std`) | C++ |
|---|---|---|
| Encode | `encode(&self, out: &mut [u8]) -> Option<usize>`; `None` if `out` is shorter than `WIRE_LEN` | `size_t encode(uint8_t* out, size_t cap) const`; 0 on a null pointer or short buffer |
| Decode | `decode(input: &[u8], peer_wire_id: &str) -> Option<Self>` | `static bool decode(const uint8_t* in, size_t len, T& out, const char* peer_wire_id)` |
| Refuses | A peer identity other than `WIRE_ID`, a length other than `WIRE_LEN`, a bool byte above 1 | The same, plus null pointers. Every check runs before `out` is written. |
| Exposes | `WIRE_LEN`, `SCHEMA_ID`, `CODEC_ID`, `WIRE_ID` | The same, as `static constexpr` members |

- A decoder has no codec input. A codec mismatch is refused through `wire_id`, which covers the
  codec name.
- `peer_wire_id` MUST come from the verified binding for the channel that carried the bytes. It
  MUST NOT be the receiver's own constant. Before WP-B06 it is the receiver's configured claim about
  the producer, not a value the producer sends (section 12).

## 8. Compact channel manifest, digest and collisions

A channel manifest (`crates/contracts/src/channel.rs`, `neuradix.channel-manifest.v2`) binds
explicit compact IDs to full identities.

1. Each entry is `{compact_id: u16, name, codec_id, schema_id, wire_id, wire_len}`. Unknown fields
   are refused at both levels of the JSON document.
2. A compact ID is an explicit assignment. It MUST NOT be derived from, or truncated from, a hash.
   One layout on two IDs is two channels.
3. Compact ID 0 is reserved for future link control (WP-B06). Names are 1 to 128 bytes with no
   control characters. `codec_id` MUST be `neuradix.scalar-le.v2`. Identities MUST be `sha256:`
   followed by 64 lowercase hex digits. `wire_len` is 1 to 65,527 (65,535 less the 8-byte envelope
   header).
4. A compact ID bound twice MUST be refused, as MUST a name declared twice. The whole manifest is
   refused; no partial table exists.
5. The digest is SHA-256 of a binary preimage: `str(manifest_version) | count: u16 LE` and then,
   per entry in ascending compact ID, `compact_id: u16 LE | wire_len: u16 LE | str(name) |
   str(codec_id) | str(schema_id) | str(wire_id)`, where `str` is a u16 LE byte length followed by
   UTF-8. The version string is the domain tag. Hosts use the text form `sha256:` plus hex; boards
   use the 32 raw bytes. The reference manifest digest is
   `sha256:4a8cf8f6ba9d3479fad842b80b177e0d90b93bcf259f070fd37e4ac9a00d97fb`.
6. A parsed manifest whose declared digest differs from the recomputed one MUST be refused. The
   digest names a manifest; it does not authenticate a peer.
7. `verify_layout(compact_id, layout)` resolves an entry and requires it to carry exactly the
   receiver's layout. An equal length is never sufficient.
8. The board table (`ChannelTable::new` in `crates/embedded-transport/src/channel.rs`) enforces the
   same rules on generated bindings and recomputes the same digest. It also requires strictly
   ascending IDs, so it reports a non-adjacent duplicate as an order error where the host reports a
   collision. Both refuse; test `t7` pins the shared constants, limits and this difference.

## 9. Envelope, board table, gateway and foreign routes

**Frame.** Unchanged since c8aa467 and unversioned: `0xAA 0x55 | seq: u16 LE | len: u16 LE |
payload | crc32: u32 LE`, with standard CRC-32 over `seq`, `len` and `payload`.

**Envelope.** Inside the frame payload: `0x4E | version 1 | compact_id: u16 LE | tag | body`, where
`tag` is the first four bytes of the manifest digest and `body` is exactly `wire_len` bytes. The
receiver checks, in order: truncated header, magic, version, tag, compact ID (unknown or 0), then
length. Envelope mode is configured per link, because the frame cannot say what its payload is.

**Gateway.** `RoutingTable::new` (`crates/gateway/src/routing.rs`) verifies the configured manifest,
the expected routes, each decoder registration and the compiled board table together, before any
traffic. Any error leaves no gateway, so no handler can run. At runtime a frame is delivered only if
the CRC, the envelope and the generated decoder all accept it; otherwise it is counted as rejected.

**Foreign routes.** A foreign route is any of:

| Case | Refused by |
|---|---|
| (a) A compact ID or route the verified manifest does not bind | Envelope `UnknownChannel`; init `UnknownRouteChannel` or `UnroutedChannel` |
| (b) A bound channel whose layout is not the receiver's | Init `ContractMismatch`; at runtime the decoder refuses the peer identity |
| (c) A peer provisioned from another manifest | Envelope `ManifestMismatch` (tag) |
| (d) A peer that copies the tag and sends equal-width foreign bytes | **Accepted** until WP-B06 (test `r9`) |

**CLI contract.** `cargo run --locked -p neuradix-gateway --example reference_gateway -- <manifest>`
exits 0 when every outcome is as expected, 1 when the manifest is unreadable or an outcome is
unexpected, and 2 when initialisation fails. For the foreign manifest
(`crates/gateway/fixtures/foreign-manifest.json`) it exits 2, prints only its banner on stdout, and
ends stderr with this line. CI checks all three.

```text
error: gateway not started, no traffic processed: compact ID 1 (`vehicle-depth`) does not carry the expected contract layout
```

## 10. Compatibility and versioning

- Version labels are independent: codec `neuradix.scalar-le.v2`, manifest
  `neuradix.channel-manifest.v2`, envelope version 1, provenance
  `neuradix.legacy-scalar-provenance.v1`, and the native recording format version.
- An unknown or older version MUST be refused, never reinterpreted. Manifest v1 is refused with
  `UnsupportedVersion`.
- A legacy stream MUST NOT be relabelled as v2, even when its bytes happen to match. Upgrade both
  endpoints and their bindings together, or migrate (section 11).
- Any change to `schema_id` changes `wire_id`, so unchanged decoders refuse the new producer. This
  includes a patch or minor release with identical fields. Spec §10.4 says patch versions MUST be
  wire compatible and minor versions MAY add optional fields and compatible enum values. Scalar v2
  has neither optional fields nor enum types: every field is present at a fixed offset. Today the
  implementation fails closed on both; Q1 asks the owners to amend the spec, to require explicit
  adapters, or to define a versioned codec that can carry optional fields.

## 11. Legacy migration and provenance

`migrate_legacy_scalar` (`crates/record/src/legacy_scalar.rs`) converts recordings from the one
supported legacy producer.

- Supported producer: revision `c8aa4671bcee8739354beb7880551db7f64314fa`, generator `nostd-rust`:
  authored declaration order, little-endian, no header or padding. C++ output from that revision is
  refused, because its `double` width depended on the target ABI.
- Migration never infers a layout. A provenance document
  (`neuradix.legacy-scalar-provenance.v1`) names, per channel, the schema ID, the contract source
  and the legacy field order, which must equal the authored order. It refuses unknown fields and is
  bounded: 1 MiB per document, 64 KiB per contract, 256 channels.
- Decoding is stricter than the historical decoder: exact length and canonical booleans. The
  conversion is a bit-exact move into v2 order. Channels without provenance are copied unchanged as
  opaque bytes. Any error aborts the whole request.
- The output records `{codec_id, wire_id}` per migrated channel and the migration software, with
  its version and source revision. The audit report and CLI also carry the legacy codec label and
  the source and migrated digests. The label never appeared on a wire.
- Every payload of the authentic c8aa467 recording, carried unenveloped in the frame layer, is
  refused at the envelope (test `c6`). That is a property of these payloads, not a guarantee: the
  magic and version bytes cannot prove that arbitrary legacy bytes are not an envelope, so only the
  tag, compact ID and length checks would stop such bytes. A link that carries legacy traffic MUST NOT be
  configured for envelopes. The gateway cannot detect an unmigrated legacy payload that a
  configured producer seals on a bound channel: it decodes with equal-width fields exchanged (test
  `c7`). Legacy data MUST therefore be migrated, with provenance, before it is transmitted again.
- The fixture is authentic: `generate.sh --check` reproduces it byte for byte from c8aa467. That
  check is not in CI (Q8).

## 12. Configured claims versus a board-reported session

Everything WP-A02 provides is a configured or compiled claim: the manifest JSON, the compiled
`MANIFEST_DIGEST` and `CHANNELS`, the generated `WIRE_ID` constants, and the `IdentityClaims` a
caller supplies. Only the four-byte tag of a peer's manifest digest is observed on the wire, and
only for equality. The gateway's `IdentitySource` has three values, `ConfiguredArtifact`,
`GeneratedBuild` and `SimulatedFixture`, and its stated limitation is "no peer attestation".

| Topic | Before WP-B06 (this RFC) | Reserved for WP-B06 |
|---|---|---|
| Which manifest the peer holds | A four-byte tag: detects misconfiguration, with a 2^-32 chance that two manifests share a tag; forgeable by anyone who can write the link | Full digest exchange, or a reviewed identity proof, at attach |
| Peer identities (`peer_wire_id`, firmware, topology) | Configured by the receiver; attributed as configured, generated or simulated | Reported by the board and attributed separately from configured values; NRX-EMB-005 cannot be met before this |
| Link control | Compact ID 0 reserved, refused today | Session messages on compact ID 0 |
| Sequence, duplicates, reconnect, reboot | Sequence status observed and counted, never enforced | Defined and enforced |
| Trust boundary | CRC and tag do not authenticate | Authenticate capable endpoints; declare the physical-link trust boundary |

A WP-B06 session MUST NOT weaken a rule in sections 4 to 9. It adds evidence about the peer; it does
not replace configuration-time verification.

When a board reports an identity, the configured value stays authoritative. A board-reported
manifest digest that differs from the configured one MUST refuse the link, and a board-reported
wire identity that differs from the configured binding MUST refuse that channel, in both cases
before any delivery on it and with the mismatch reported. A reported value MUST NOT replace the
configured one: a different configuration is a new, fully verified gateway instance (section 9).
WP-B06 defines the messages, when they are exchanged and how a refusal is reported (Q6).

## 13. Conformance fixtures and test plan

Expected bytes in conformance fixtures MUST be independent of the codec under test: written by
hand, or derived with the standard library. Host round trips are not board conformance.

Fixture files are under each crate's `tests/` directory: `channel_manifest.rs` in
`neuradix-contracts`; `declaration_order.rs`, `wire_compatibility.rs`, `cross_language.rs`,
`channel_binding.rs`, `conformance.rs` and `avr.rs` in `neuradix-embedded-codegen`; `channel.rs`
(tests `t1` to `t7`) in `neuradix-embedded-transport`; `init.rs` (`i1` to `i7`), `routing.rs` (`r1`
to `r12`) and `conformance.rs` (`c1` to `c8`) in `neuradix-gateway`; `legacy_migration.rs` in
`neuradix-record`.

| Case (M02.03) | Fixtures | Expected outcome |
|---|---|---|
| Equal-width reordering | `declaration_order.rs`; `wire_compatibility.rs` (C++ sender, reordered Rust receiver); `cross_language.rs` `rust_sender_and_reordered_cpp_receiver_agree_on_literal_bytes`; `legacy_migration.rs` `l4` | Same identities, identical literal bytes, identical values in both directions; legacy bytes read as v2 swap |
| Forged digest and table pair | `channel_manifest.rs` `m4`; transport `t6`; `channel_binding.rs` `e6`; gateway `i2`, `i6`, `c3` | Every mismatched pair is refused. A self-consistent table for another manifest is accepted by the transport alone and refused by the gateway (`c3`). |
| Wrong codec | `channel_manifest.rs` `m3`; transport `t2`; `channel_binding.rs` `e4`; `cross_language.rs` `both_languages_refuse_foreign_peer_identities`; gateway `c1` | Refused in the manifest, the board table, the decoder registration, and by both generated decoders |
| Decoder registered for another layout | gateway `c1` (codec), `c8` (schema ID, wire ID, or both, as a decoder generated from the equal-width `range` contract claims), `init.rs` `i5` (length) | Refused at registration, before traffic |
| Compact-ID collision | `channel_manifest.rs` `m2`; transport `t2`, `t7`; `channel_binding.rs` `e4`; gateway `c2` | Refused before traffic on every surface; board and host disagree only on the variant |
| Foreign route | gateway `i3`, `r7`, `r8`, `c3`; the example CLI in CI | Refused per section 9, cases (a) to (c); case (d) accepted and stated in `r9` |
| Authentic legacy fixture | `legacy_migration.rs` `l1` to `l10`; gateway `c6`, `c7` | The authentic payloads, framed without an envelope, are refused at the envelope; migrated records decode to the recorded values |
| Rust and C++ agree or reject | codegen `conformance.rs` (golden vectors: values encoded with the standard library's `to_le_bytes` in the field order of the shared `WireLayout`, which the generated C++ must reproduce; the hand-written bytes in the other two files are independent of that layout code); `wire_compatibility.rs`; `cross_language.rs` | Literal bytes agree in both directions; binary64 and binary32 special values, quiet and signalling NaNs included, cross bit for bit; both refuse eight foreign peer identities, and C++ leaves its output unchanged |
| Semantic versus ordered identity | `cross_language.rs` `semantic_edits_with_identical_offsets_change_identity_and_are_refused` | A unit change or patch release changes both identities with identical offsets; description and delivery change neither |
| Independent frame vector | gateway `c5` | A frame assembled by hand, with a bitwise CRC-32, equals the producer's and reaches the handler |
| Target ABI | `wire_compatibility.rs` `avr_profile_rejects_binary64_before_generation`; `avr.rs` in the AVR job | `avr-uno` refuses binary64 before generation; AVR compile and link within Uno budgets |

Regression commands:

```text
cargo test --locked -p neuradix-contracts --test channel_manifest
cargo test --locked -p neuradix-embedded-codegen --test channel_binding --test wire_compatibility --test cross_language --test declaration_order --test conformance
cargo test --locked -p neuradix-embedded-transport --test channel
cargo test --locked -p neuradix-gateway
cargo test --locked -p neuradix-record --test legacy_migration
```

The C++ fixtures require `g++`, `c++` or `clang++` and fail if none is present. Physical vectors on
the Uno (WP-B05) and a native MCU (WP-B04) are not part of this RFC's evidence.

## 14. Alternatives considered

| Alternative | Decision |
|---|---|
| Keep declaration order and fix the hash | Rejected: existing data would be reinterpreted silently, the primary risk named in WP-A02 |
| A board table that stores the digest and the bindings side by side without recomputing the digest | Rejected in the compact channel binding note: it would accept an inconsistent pair |
| Compact IDs as truncated hashes of the wire ID | Rejected: collisions become probabilistic and silent; explicit assignment makes them a refusal |
| Authenticate with the four-byte tag | Rejected: it is a misconfiguration detector only; authentication belongs to WP-B06 |
| Relabel legacy streams as v2 when the bytes match | Rejected: equal-width reordering makes matching bytes meaningless |
| Narrow binary64 to binary32 on AVR | Rejected: implicit precision loss; a conversion must be explicit and versioned |

## 15. Security, safety, failure and timing assumptions

- Configuration artifacts (manifests, generated tables) are trusted inputs to the deployer; nothing
  here signs them. All verification happens before traffic, and a failure leaves nothing running.
- Neither the CRC nor the tag authenticates. Anyone who can write the link can forge both.
- Telemetry only: no command travels on compact channels. The 87-byte A04 command payload is
  refused as an envelope by its first byte, and moving commands onto compact channels needs its own
  decision (Q5).
- Routing is allocation-free and bounded by compile-time capacities. This RFC makes no timing
  claim; no measurement exists.

## 16. Amendments on adoption, and open questions

On adoption, amend RFC-0002 so that "declaration order preserved for code generation" applies only
to host `generate_rust` presentation types, and point its embedded codec statements to this RFC.

| ID | Open question | Owner role |
|---|---|---|
| Q1 | Spec §10.4 says patch versions MUST be wire compatible and minor versions MAY add optional fields and compatible enum values; the v2 identity changes on any version, and scalar v2 has no optional fields or enums. Amend the spec, require explicit adapters, or define a versioned codec that can carry optional fields. | Contracts/runtime, with the platform lead |
| Q2 | Pin the canonical JSON escaping, so another implementation can reproduce `schema_id` and `wire_id`. | Contracts/runtime |
| Q3 | Add explicit domain tags to `schema_id` and `wire_id` preimages (the manifest digest has one). | Contracts/runtime |
| Q4 | Normalise exit codes: the gateway example uses 2, `channel verify` and `record migrate` 4, `contract generate` for `avr-uno` binary64 3, against the RFC-0013 vocabulary. | Contracts/runtime |
| Q5 | Whether commands move onto compact channels, and the C++ envelope and table scope for Tiny and AVR boards. | Embedded |
| Q6 | Tag width versus full-digest exchange at attach (WP-B06). | Embedded/data plane |
| Q7 | Bind migration provenance to a specific source recording digest, and validate recorded wire metadata. | Data/recording |
| Q8 | Run the legacy fixture's `generate.sh --check` in CI. | Data/recording |
| Q9 | Graph-level target ABI admission (WP-B01, WP-B02). | Contracts/runtime |
| Q10 | Spec §10.6 requires compact IDs to resolve to a deployment identity. Decide whether a manifest entry or the manifest carries one, and which package owns it: WP-A08 and WP-B02, which carry NRX-PLAT-003, or WP-B06 for the board side. | Contracts/runtime, with the platform lead |
