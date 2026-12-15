//! RFC-0024 cross-language conformance: generated Rust and C++ endpoints agree
//! on the same bytes in both directions, or both reject.
//!
//! Expected bytes are written out by hand from IEEE-754 binary64 and the v2
//! rules (fields in name order, little-endian, no padding), or derived with the
//! standard library's `to_le_bytes`; none comes from the code under test.
//! Identities a receiver must refuse are derived from the host contracts, not
//! from the receiver's generated constants. A host C++ compiler is a required
//! prerequisite, as in `wire_compatibility.rs`.
mod common;

use std::path::PathBuf;

use neuradix_contracts::{
    ChannelEntry, ChannelManifest, ChannelManifestError, Contract, load_file, schema_identity,
};
use neuradix_embedded_codegen::{WireLayout, generate_cpp, generate_nostd_rust};
use sha2::{Digest, Sha256};

use common::{TempDir, depth, run_cpp, run_rust};

/// The pinned v2 wire identity of `vehicle-depth@1.0.0`.
const DEPTH_WIRE_ID: &str =
    "sha256:4780f56bd7e4780987152907da8156c19dd2946470bc550c35abb16285d7b11d";

/// `{depth: 12.5, uncertainty: 0.125}`: 12.5 is 0x4029_0000_0000_0000 and
/// 0.125 is 0x3FC0_0000_0000_0000, each little-endian, `depth` first by name.
const DEPTH_BYTES: [u8; 16] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x29, 0x40, //
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc0, 0x3f,
];

/// Binary64 bit patterns that must cross both languages bit for bit. The
/// signalling NaNs (quiet bit 51 clear) catch a decoder that quietens NaNs,
/// as a pass through x87 registers would.
const SPECIALS: [u64; 11] = [
    0x8000_0000_0000_0000, // -0.0
    0x7ff0_0000_0000_0000, // +infinity
    0xfff0_0000_0000_0000, // -infinity
    0x7ff8_0000_0000_0001, // quiet NaN with a payload
    0xfff8_0000_0000_0000, // negative quiet NaN
    0x7ff0_0000_0000_0001, // signalling NaN, smallest payload
    0xfff4_0000_0000_0000, // negative signalling NaN
    0x0000_0000_0000_0001, // smallest subnormal
    0x000f_ffff_ffff_ffff, // largest subnormal
    0x0010_0000_0000_0000, // smallest normal
    0x7fef_ffff_ffff_ffff, // largest finite
];

fn range() -> Contract {
    load_file(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../cli/tests/fixtures/channels/range.yaml"),
    )
    .unwrap()
}

fn byte_list(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:#04x}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The wire ID the same layout would have under another codec name.
fn relabelled(layout: &WireLayout, codec_id: &str) -> String {
    let mut other = layout.clone();
    other.codec_id = codec_id.to_owned();
    format!("sha256:{:x}", Sha256::digest(other.descriptor_bytes()))
}

/// `vehicle-depth` with the `depth` field's unit changed: a semantic edit
/// that leaves every name, type, offset and the length unchanged.
fn depth_in_centimetres() -> Contract {
    let mut c = depth();
    let field = c
        .spec
        .payload
        .fields
        .iter_mut()
        .find(|f| f.name == "depth")
        .unwrap();
    field.unit = Some("cm".to_owned());
    c
}

/// `vehicle-depth` released as 1.0.1 with no other change.
fn depth_patch_release() -> Contract {
    let mut c = depth();
    c.metadata.version.patch += 1;
    c
}

/// Peer wire identities a `vehicle-depth` receiver must refuse for the same
/// 16 bytes, with the reason each is foreign.
fn foreign_peer_ids() -> Vec<(&'static str, String)> {
    let layout = WireLayout::for_contract(&depth()).unwrap();
    assert_eq!(layout.wire_id, DEPTH_WIRE_ID);
    let ids = vec![
        (
            "schema identity, not a wire identity",
            layout.schema_id.clone(),
        ),
        (
            "same layout under the codec label v1",
            relabelled(&layout, "neuradix.scalar-le.v1"),
        ),
        (
            "same layout under a codec this build lacks",
            relabelled(&layout, "neuradix.scalar-be.v2"),
        ),
        (
            "equal-width foreign contract (range)",
            WireLayout::for_contract(&range()).unwrap().wire_id,
        ),
        (
            "unit of depth changed from m to cm",
            WireLayout::for_contract(&depth_in_centimetres())
                .unwrap()
                .wire_id,
        ),
        (
            "patch release 1.0.1",
            WireLayout::for_contract(&depth_patch_release())
                .unwrap()
                .wire_id,
        ),
        ("unversioned legacy label", "legacy-unversioned".to_owned()),
        ("empty", String::new()),
    ];
    for (why, id) in &ids {
        assert_ne!(id, DEPTH_WIRE_ID, "{why}");
    }
    ids
}

/// The direction `wire_compatibility.rs` does not cover: a Rust sender built
/// from the authored contract and a C++ receiver built from the same contract
/// with its fields authored in reverse. The bytes on the wire must equal the
/// hand-written vector, and the C++ side must reproduce them exactly.
#[test]
fn rust_sender_and_reordered_cpp_receiver_agree_on_literal_bytes() {
    let dir = TempDir::new("rust-to-cpp");
    let original = depth();
    let mut reordered = original.clone();
    reordered.spec.payload.fields.reverse();
    assert_eq!(
        reordered.spec.payload.fields[0].name, "uncertainty",
        "the receiver really is authored in the other order"
    );
    let sender = generate_nostd_rust(&original).unwrap();
    let receiver = generate_cpp(&reordered).unwrap();
    std::fs::write(dir.0.join("sender.rs"), sender.code).unwrap();
    std::fs::write(
        dir.0.join(format!("{}.h", receiver.header_name)),
        receiver.code,
    )
    .unwrap();
    let expected = byte_list(&DEPTH_BYTES);
    // The sender writes its own identity and bytes; the receiver reads both.
    run_rust(
        &dir,
        &format!(
            r#"
mod sender {{ include!("sender.rs"); }}
use sender::VehicleDepth;
fn main() {{
    let v = VehicleDepth {{ depth: 12.5, uncertainty: 0.125 }};
    let mut bytes = [0u8; 16];
    assert_eq!(v.encode(&mut bytes), Some(16));
    assert_eq!(bytes, [{expected}]);
    assert_eq!(VehicleDepth::WIRE_ID.len(), 71);
    let mut peer = VehicleDepth::WIRE_ID.as_bytes().to_vec();
    peer.extend_from_slice(&bytes);
    std::fs::write("peer.bin", peer).unwrap();
}}
"#
        ),
    );
    run_cpp(
        &dir,
        &format!(
            r#"
#include "{header}.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>
using T = neuradix::VehicleDepth;
int main() {{
  uint8_t peer[71 + 16];
  FILE* f = fopen("peer.bin", "rb");
  assert(f != nullptr);
  size_t n = fread(peer, 1, sizeof(peer), f);
  int extra = fgetc(f);
  fclose(f);
  assert(n == sizeof(peer) && extra == EOF);
  char peer_id[72];
  memcpy(peer_id, peer, 71);
  peer_id[71] = '\0';
  const uint8_t expected[16] = {{{expected}}};
  const uint8_t* body = peer + 71;
  assert(memcmp(body, expected, sizeof(expected)) == 0);
  T v = {{-1.0, -2.0}};
  assert(T::decode(body, 16, v, peer_id));
  assert(v.depth == 12.5 && v.uncertainty == 0.125);
  uint8_t again[16];
  assert(v.encode(again, sizeof(again)) == sizeof(again));
  assert(memcmp(again, expected, sizeof(expected)) == 0);
  return 0;
}}
"#,
            header = receiver.header_name
        ),
    );
}

/// Both generated decoders refuse the same bytes under every foreign peer
/// identity, including a codec mismatch (the codec is bound through the wire
/// identity: a decoder has no other codec input), and the C++ decoder leaves
/// its output untouched when it refuses.
#[test]
fn both_languages_refuse_foreign_peer_identities() {
    let dir = TempDir::new("foreign-peer");
    let c = depth();
    let cpp = generate_cpp(&c).unwrap();
    std::fs::write(dir.0.join(format!("{}.h", cpp.header_name)), cpp.code).unwrap();
    std::fs::write(dir.0.join("rx.rs"), generate_nostd_rust(&c).unwrap().code).unwrap();
    let ids = foreign_peer_ids();
    let bytes = byte_list(&DEPTH_BYTES);
    let rust_ids = ids
        .iter()
        .map(|(_, id)| format!("{id:?}"))
        .collect::<Vec<_>>()
        .join(", ");
    let cpp_ids = ids
        .iter()
        .map(|(why, id)| format!("{id:?}, // {why}"))
        .collect::<Vec<_>>()
        .join("\n    ");
    run_rust(
        &dir,
        &format!(
            r#"
mod rx {{ include!("rx.rs"); }}
use rx::VehicleDepth as T;
fn main() {{
    let bytes: [u8; 16] = [{bytes}];
    for id in [{rust_ids}] {{
        assert!(T::decode(&bytes, id).is_none(), "{{id}}");
    }}
    let v = T::decode(&bytes, "{DEPTH_WIRE_ID}").unwrap();
    assert_eq!((v.depth, v.uncertainty), (12.5, 0.125));
}}
"#
        ),
    );
    run_cpp(
        &dir,
        &format!(
            r#"
#include "{header}.h"
#include <assert.h>
using T = neuradix::VehicleDepth;
int main() {{
  const uint8_t bytes[16] = {{{bytes}}};
  const char* foreign[] = {{
    {cpp_ids}
  }};
  for (const char* id : foreign) {{
    T out = {{-1.0, -2.0}};
    assert(!T::decode(bytes, sizeof(bytes), out, id));
    assert(out.depth == -1.0 && out.uncertainty == -2.0);
  }}
  T out = {{-1.0, -2.0}};
  assert(T::decode(bytes, sizeof(bytes), out, "{DEPTH_WIRE_ID}"));
  assert(out.depth == 12.5 && out.uncertainty == 0.125);
  return 0;
}}
"#,
            header = cpp.header_name
        ),
    );
}

/// Binary64 signed zero, infinities, quiet and signalling NaN payloads,
/// subnormals and the finite extremes decode and re-encode bit for bit in both
/// languages.
#[test]
fn binary64_special_values_cross_both_languages_bit_exactly() {
    let dir = TempDir::new("binary64-specials");
    let c = depth();
    let cpp = generate_cpp(&c).unwrap();
    std::fs::write(dir.0.join(format!("{}.h", cpp.header_name)), cpp.code).unwrap();
    std::fs::write(dir.0.join("rx.rs"), generate_nostd_rust(&c).unwrap().code).unwrap();
    // Pair each pattern (as `depth`) with the list reversed (as `uncertainty`).
    let cases: Vec<(u64, u64, [u8; 16])> = SPECIALS
        .iter()
        .zip(SPECIALS.iter().rev())
        .map(|(&d, &u)| {
            let mut bytes = [0u8; 16];
            bytes[..8].copy_from_slice(&d.to_le_bytes());
            bytes[8..].copy_from_slice(&u.to_le_bytes());
            (d, u, bytes)
        })
        .collect();
    let rust_cases = cases
        .iter()
        .map(|(d, u, b)| format!("({d:#018x}u64, {u:#018x}u64, [{}])", byte_list(b)))
        .collect::<Vec<_>>()
        .join(",\n        ");
    let cpp_cases = cases
        .iter()
        .map(|(d, u, b)| format!("{{{d:#018x}ull, {u:#018x}ull, {{{}}}}}", byte_list(b)))
        .collect::<Vec<_>>()
        .join(",\n    ");
    run_rust(
        &dir,
        &format!(
            r#"
mod rx {{ include!("rx.rs"); }}
use rx::VehicleDepth as T;
fn main() {{
    let cases = [
        {rust_cases}
    ];
    for (d, u, bytes) in cases {{
        let v = T::decode(&bytes, "{DEPTH_WIRE_ID}").unwrap();
        assert_eq!((v.depth.to_bits(), v.uncertainty.to_bits()), (d, u));
        let mut again = [0u8; 16];
        assert_eq!(v.encode(&mut again), Some(16));
        assert_eq!(again, bytes);
    }}
}}
"#
        ),
    );
    run_cpp(
        &dir,
        &format!(
            r#"
#include "{header}.h"
#include <assert.h>
using T = neuradix::VehicleDepth;
struct Case {{ uint64_t depth; uint64_t uncertainty; uint8_t bytes[16]; }};
int main() {{
  const Case cases[] = {{
    {cpp_cases}
  }};
  for (const Case& c : cases) {{
    T v = {{0.0, 0.0}};
    assert(T::decode(c.bytes, sizeof(c.bytes), v, "{DEPTH_WIRE_ID}"));
    uint64_t d, u;
    memcpy(&d, &v.depth, sizeof(d));
    memcpy(&u, &v.uncertainty, sizeof(u));
    assert(d == c.depth && u == c.uncertainty);
    uint8_t again[16];
    assert(v.encode(again, sizeof(again)) == sizeof(again));
    assert(memcmp(again, c.bytes, sizeof(again)) == 0);
  }}
  return 0;
}}
"#,
            header = cpp.header_name
        ),
    );
}

/// Semantic and ordered identity are separate. A semantic edit that keeps
/// every offset (a unit, or a patch release) changes both identities, so a
/// manifest bound to the edited contract does not carry the receiver's
/// layout; non-identity edits (description, delivery) change neither.
///
/// The patch-release case pins current behaviour that conflicts with spec
/// §10.4 ("patch versions MUST be wire compatible"); RFC-0024 records it as
/// an open question rather than resolving it here.
#[test]
fn semantic_edits_with_identical_offsets_change_identity_and_are_refused() {
    let original = depth();
    let layout = WireLayout::for_contract(&original).unwrap();
    for (why, edited) in [
        ("unit", depth_in_centimetres()),
        ("patch", depth_patch_release()),
    ] {
        let changed = WireLayout::for_contract(&edited).unwrap();
        assert_eq!(changed.fields, layout.fields, "{why}: same offsets");
        assert_eq!(changed.wire_len, layout.wire_len, "{why}");
        assert_eq!(changed.codec_id, layout.codec_id, "{why}");
        assert_ne!(
            schema_identity(&edited),
            schema_identity(&original),
            "{why}"
        );
        assert_ne!(changed.wire_id, layout.wire_id, "{why}");
        let manifest =
            ChannelManifest::new(vec![ChannelEntry::for_layout(1, "vehicle-depth", &changed)])
                .unwrap();
        assert_eq!(
            manifest.verify_layout(1, &layout).map(|_| ()),
            Err(ChannelManifestError::LayoutMismatch {
                name: "vehicle-depth".to_owned()
            }),
            "{why}"
        );
        assert!(manifest.verify_layout(1, &changed).is_ok(), "{why}");
    }
    let mut cosmetic = original.clone();
    cosmetic.spec.description = Some("edited prose".to_owned());
    cosmetic.spec.delivery.capacity = std::num::NonZeroU32::new(1).unwrap();
    assert_eq!(WireLayout::for_contract(&cosmetic).unwrap(), layout);
}
