//! RFC-0024 conformance at the reference gateway.
//!
//! A wrong codec, a compact-ID collision and a forged digest-and-table pair
//! are refused at configuration, before any traffic, on every surface that
//! carries them: the configured manifest, the decoder registrations and the
//! compiled board table. A decoder registered for another schema or wire
//! identity is refused the same way. Every payload of the authentic c8aa467
//! recording, carried in the frame layer of that era with no channel envelope,
//! is refused at the envelope, and the same records are accepted once
//! migrated. A hand-assembled frame, with a CRC computed here, checks the wire
//! format independently of the transport crate.
mod common;

use std::path::{Path, PathBuf};

use common::{Recorder, gateway, producer, with_digest};
use neuradix_contracts::layout::WireLayout;
use neuradix_contracts::{ChannelEntry, ChannelManifest, ChannelManifestError, validate};
use neuradix_embedded_transport::{BindError, ChannelBinding, ChannelTable, manifest_digest};
use neuradix_embedded_transport::{EnvelopeError, SeqStatus};
use neuradix_gateway::reference::{
    self, VehicleDepth,
    generated::channel_table::{CHANNELS, MANIFEST_DIGEST},
};
use neuradix_gateway::{
    BoardTable, Delivered, FrameOutcome, GeneratedDecoder, Handle, InitError, Registration,
    Rejection, Route, RoutingTable,
};
use neuradix_record::{LegacyProvenance, NativeRecording, Recording, migrate_legacy_scalar};

type Table = RoutingTable<Recorder, { reference::CHANNEL_CAPACITY }>;

fn path(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(path(rel)).unwrap()
}

fn foreign_json() -> String {
    read("fixtures/foreign-manifest.json")
}

fn layout(yaml: &str) -> WireLayout {
    WireLayout::for_contract(&validate::from_yaml_str(yaml, Path::new("<t>")).unwrap()).unwrap()
}

fn init(json: &str) -> Result<(), InitError> {
    reference::gateway::<Recorder>(json).map(|_| ())
}

fn with_board(digest: [u8; 32], channels: Vec<ChannelBinding>) -> Result<(), InitError> {
    Table::new(
        reference::MANIFEST_JSON,
        BoardTable {
            digest,
            channels: Box::leak(channels.into_boxed_slice()),
        },
        reference::expected_routes().unwrap(),
    )
    .map(|_| ())
}

/// Board bindings carrying exactly the entries of `manifest`.
fn bindings_of(manifest: &ChannelManifest) -> Vec<ChannelBinding> {
    fn leak(s: &str) -> &'static str {
        Box::leak(s.to_owned().into_boxed_str())
    }
    manifest
        .channels()
        .iter()
        .map(|e| ChannelBinding {
            compact_id: e.compact_id,
            wire_len: u16::try_from(e.wire_len).unwrap(),
            name: leak(&e.name),
            codec_id: leak(&e.codec_id),
            schema_id: leak(&e.schema_id),
            wire_id: leak(&e.wire_id),
        })
        .collect()
}

/// Push `frames` through a fresh reference gateway.
fn run(frames: &[Vec<u8>]) -> (Vec<FrameOutcome>, Recorder) {
    let mut g = gateway();
    let mut r = Recorder::default();
    let mut out = Vec::new();
    for f in frames {
        g.push_observed(f, &mut r, |o| out.push(o));
    }
    (out, r)
}

/// A hand-written decoder with `VehicleDepth`'s length that claims the given
/// codec, schema ID and wire ID. Registration must refuse it before traffic,
/// so its handler never runs.
macro_rules! decoder_claiming {
    ($name:ident, codec: $codec:expr, schema: $schema:expr, wire: $wire:expr) => {
        struct $name;
        impl GeneratedDecoder for $name {
            const TYPE_NAME: &'static str = stringify!($name);
            const WIRE_LEN: usize = VehicleDepth::WIRE_LEN;
            const SCHEMA_ID: &'static str = $schema;
            const CODEC_ID: &'static str = $codec;
            const WIRE_ID: &'static str = $wire;
            fn decode(_: &[u8], _: &str) -> Option<Self> {
                Some(Self)
            }
        }
        impl Handle<$name> for Recorder {
            fn handle(&mut self, _: &ChannelBinding, _: $name) {
                panic!("never routed");
            }
        }
    };
}

// Identical to `VehicleDepth` except for the codec it claims.
decoder_claiming!(
    OtherCodec,
    codec: "neuradix.scalar-le.v1",
    schema: VehicleDepth::SCHEMA_ID,
    wire: VehicleDepth::WIRE_ID
);

/// Identities of the equal-width `range` contract (two `float64` fields,
/// 16 bytes), pinned here and checked against its source in `c8`.
const RANGE_SCHEMA_ID: &str =
    "sha256:78e717e431fd552e32b10d22f615ae9f3d943fe4e5b3cc5025fa68b33fbb3a58";
const RANGE_WIRE_ID: &str =
    "sha256:12adfc09fd06670e5aed5ce37d0d87b89593d6e56803d17ff49fc0aac7b0e4e2";

// Right codec, schema ID and length; another wire ID.
decoder_claiming!(
    OtherWireId,
    codec: VehicleDepth::CODEC_ID,
    schema: VehicleDepth::SCHEMA_ID,
    wire: RANGE_WIRE_ID
);
// Right codec, wire ID and length; another schema ID.
decoder_claiming!(
    OtherSchema,
    codec: VehicleDepth::CODEC_ID,
    schema: RANGE_SCHEMA_ID,
    wire: VehicleDepth::WIRE_ID
);
// What a decoder generated from `range` claims: right codec and length, and
// both identities of another contract.
decoder_claiming!(
    RangeDecoder,
    codec: VehicleDepth::CODEC_ID,
    schema: RANGE_SCHEMA_ID,
    wire: RANGE_WIRE_ID
);

/// Initialise the reference gateway with decoder `T` registered on the
/// vehicle-depth route (compact ID 1) in place of `VehicleDepth`.
fn with_depth_decoder<T: GeneratedDecoder>() -> Result<(), InitError>
where
    Recorder: Handle<T>,
{
    let mut routes = reference::expected_routes::<Recorder>().unwrap();
    let depth = routes.remove(0);
    assert_eq!(depth.expected.compact_id(), 1);
    routes.insert(0, Route::new(depth.expected, Registration::of::<T>()));
    Table::new(reference::MANIFEST_JSON, reference::board_table(), routes).map(|_| ())
}

#[test]
fn c1_a_wrong_codec_is_refused_on_every_configuration_surface() {
    // Configured manifest: channel 1 declares the v1 codec.
    let json = reference::MANIFEST_JSON.replacen(
        "\"neuradix.scalar-le.v2\"",
        "\"neuradix.scalar-le.v1\"",
        1,
    );
    assert_eq!(
        init(&json),
        Err(InitError::Manifest(
            ChannelManifestError::UnsupportedCodec {
                name: "vehicle-depth".into(),
                codec_id: "neuradix.scalar-le.v1".into(),
            }
        ))
    );
    // Decoder registration: right schema, wire ID and length, other codec.
    assert_eq!(
        with_depth_decoder::<OtherCodec>(),
        Err(InitError::DecoderMismatch {
            compact_id: 1,
            decoder: "OtherCodec"
        })
    );
    // Compiled board table: a self-consistent table whose channel 1 binding
    // names another codec.
    let mut board = CHANNELS.to_vec();
    board[0].codec_id = "neuradix.scalar-le.v1";
    assert_eq!(
        with_board(manifest_digest(&board), board),
        Err(InitError::BoardTable(BindError::UnsupportedCodec {
            compact_id: 1
        }))
    );
}

#[test]
fn c2_compact_id_collisions_are_refused_before_traffic() {
    // Configured manifest: tiny-telemetry moved onto compact ID 1.
    let json = reference::MANIFEST_JSON.replacen("\"compact_id\": 2", "\"compact_id\": 1", 1);
    assert_ne!(json, reference::MANIFEST_JSON);
    assert_eq!(
        init(&json),
        Err(InitError::Manifest(
            ChannelManifestError::CompactIdCollision {
                compact_id: 1,
                first: "vehicle-depth".into(),
                second: "tiny-telemetry".into(),
            }
        ))
    );
    // Board table, adjacent duplicate: [1, 1].
    let mut adjacent = CHANNELS.to_vec();
    adjacent[1].compact_id = 1;
    assert_eq!(
        with_board(manifest_digest(&adjacent), adjacent),
        Err(InitError::BoardTable(BindError::Collision {
            compact_id: 1
        }))
    );
    // Board table, non-adjacent duplicate: [1, 2, 1]. The board reports the
    // order break; the host manifest reports the same input as a collision.
    let mut split = CHANNELS.to_vec();
    split.push(ChannelBinding {
        name: "vehicle-depth-again",
        ..CHANNELS[0]
    });
    assert_eq!(
        with_board(manifest_digest(&split), split),
        Err(InitError::BoardTable(BindError::Unordered {
            compact_id: 1
        }))
    );
}

#[test]
fn c3_forged_digest_and_table_pairs_are_refused() {
    let foreign = ChannelManifest::parse(&foreign_json()).unwrap();
    let reference_manifest = ChannelManifest::parse(reference::MANIFEST_JSON).unwrap();
    assert_eq!(reference_manifest.digest_bytes(), MANIFEST_DIGEST);
    // Foreign entries declaring the reference digest.
    assert!(matches!(
        init(&with_digest(&foreign_json(), &reference_manifest.digest())),
        Err(InitError::Manifest(
            ChannelManifestError::DigestMismatch { .. }
        ))
    ));
    // The genuine foreign manifest: refused for its contract, with the
    // message the example CLI prints.
    let refused = init(&foreign_json()).unwrap_err();
    assert_eq!(
        refused,
        InitError::ContractMismatch {
            compact_id: 1,
            name: "vehicle-depth".into()
        }
    );
    assert_eq!(
        refused.to_string(),
        "compact ID 1 (`vehicle-depth`) does not carry the expected contract layout"
    );
    // A board table compiled from the foreign manifest is self-consistent,
    // so the transport alone accepts it; the gateway does not.
    let foreign_board = bindings_of(&foreign);
    assert!(
        ChannelTable::<{ reference::CHANNEL_CAPACITY }>::new(
            foreign.digest_bytes(),
            &foreign_board
        )
        .is_ok()
    );
    assert_eq!(
        with_board(foreign.digest_bytes(), foreign_board.clone()),
        Err(InitError::BoardTableMismatch)
    );
    // Mixed pairs: either half alone is refused by the digest check.
    assert_eq!(
        with_board(MANIFEST_DIGEST, foreign_board),
        Err(InitError::BoardTable(BindError::DigestMismatch))
    );
    assert_eq!(
        with_board(foreign.digest_bytes(), CHANNELS.to_vec()),
        Err(InitError::BoardTable(BindError::DigestMismatch))
    );
}

/// The foreign fixture is what its description says: range on compact ID 1
/// under the reference name, and the reference tiny-telemetry on 2.
#[test]
fn c4_foreign_manifest_fixture_is_rebuilt_from_its_sources() {
    let range = layout(&read("../cli/tests/fixtures/channels/range.yaml"));
    let depth = layout(reference::VEHICLE_DEPTH_CONTRACT);
    assert_eq!(range.wire_len, depth.wire_len);
    assert_ne!(range.wire_id, depth.wire_id);
    let rebuilt = ChannelManifest::new(vec![
        ChannelEntry::for_layout(1, "vehicle-depth", &range),
        ChannelEntry::for_layout(
            2,
            "tiny-telemetry",
            &layout(reference::TINY_TELEMETRY_CONTRACT),
        ),
    ])
    .unwrap();
    assert_eq!(rebuilt.to_json_pretty(), foreign_json());
}

/// Bitwise CRC-32 (IEEE 802.3, reflected): an implementation independent of
/// `neuradix_embedded_transport::crc32`.
fn crc32_bitwise(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[test]
fn c5_a_hand_assembled_frame_matches_the_producer_and_reaches_the_handler() {
    assert_eq!(crc32_bitwise(b"123456789"), 0xCBF4_3926);
    // {depth: 12.5, uncertainty: 0.125}, v2 order, little-endian.
    let body = [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x29, 0x40, //
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc0, 0x3f,
    ];
    let mut frame = vec![0xAA, 0x55, 0x00, 0x00, 24, 0x00];
    // Envelope: magic, version 1, compact ID 1, the first four bytes of the
    // reference manifest digest.
    frame.extend_from_slice(&[0x4E, 0x01, 0x01, 0x00, 0x4a, 0x8c, 0xf8, 0xf6]);
    frame.extend_from_slice(&body);
    let crc = crc32_bitwise(&frame[2..]);
    frame.extend_from_slice(&crc.to_le_bytes());
    assert_eq!(frame.len(), 10 + 8 + 16);

    let mut p = producer();
    assert_eq!(p.channel(1, &body).unwrap(), frame);

    let (out, r) = run(&[frame]);
    assert_eq!(
        out,
        [FrameOutcome::Delivered {
            seq: 0,
            sequence: SeqStatus::First,
            channel: Delivered {
                compact_id: 1,
                name: "vehicle-depth"
            }
        }]
    );
    assert_eq!(
        r.depth,
        [(
            1,
            VehicleDepth {
                depth: 12.5,
                uncertainty: 0.125
            }
        )]
    );
}

const LEGACY: &str = "../record/tests/fixtures/legacy-scalar-c8aa467";

fn legacy_recording() -> NativeRecording {
    let hex: String = read(&format!("{LEGACY}/recording.nrec.hex"))
        .split_whitespace()
        .collect();
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    NativeRecording::from_bytes(&bytes).unwrap()
}

fn depth_values(r: &Recorder) -> Vec<(u16, f64, f64)> {
    r.depth
        .iter()
        .map(|(id, v)| (*id, v.depth, v.uncertainty))
        .collect()
}

/// Every payload of the authentic c8aa467 recording, framed here with the
/// frame layer (byte-identical since c8aa467, which had no channel envelope)
/// as an unenveloped link of that era would carry it, is refused at the
/// envelope. The c8aa467 producer itself only wrote the recording; it framed
/// nothing. One opaque payload begins with the envelope magic byte and is
/// refused for its version instead.
#[test]
fn c6_authentic_legacy_payloads_never_reach_a_handler() {
    let source = legacy_recording();
    let mut p = producer();
    let frames: Vec<Vec<u8>> = source
        .records()
        .iter()
        .map(|r| p.frame(&r.payload))
        .collect();
    assert_eq!(frames.len(), 7);
    let (out, r) = run(&frames);
    let reasons: Vec<_> = out
        .iter()
        .map(|o| match o {
            FrameOutcome::Rejected { reason, .. } => Some(*reason),
            FrameOutcome::Delivered { .. } => None,
        })
        .collect();
    let channels: Vec<u16> = source.records().iter().map(|r| r.channel_id).collect();
    assert_eq!(channels, [2, 1, 1, 2, 1, 3, 3]);
    let bad_magic = Some(Rejection::Envelope(EnvelopeError::BadMagic));
    assert_eq!(
        reasons,
        [
            bad_magic,
            bad_magic,
            bad_magic,
            Some(Rejection::Envelope(EnvelopeError::UnsupportedVersion(0x4E))),
            bad_magic,
            bad_magic,
            bad_magic,
        ]
    );
    assert_eq!(r.calls(), 0);
}

/// Migration is the only path that yields the recorded values: the migrated
/// vehicle-depth records carry the reference channel's wire identity and
/// decode to them. Sealing an unmigrated legacy payload is not
/// detectable by the gateway (the envelope cannot see field order), which is
/// why RFC-0024 requires migration with provenance before re-transmission.
#[test]
fn c7_migrated_legacy_records_are_accepted_and_unmigrated_ones_would_swap() {
    let source = legacy_recording();
    let provenance =
        LegacyProvenance::from_json(read(&format!("{LEGACY}/provenance.json")).as_bytes()).unwrap();
    let migrated = migrate_legacy_scalar(&source, &provenance).unwrap();
    let ch3 = migrated
        .report()
        .channels
        .iter()
        .find(|c| c.channel_id == 3)
        .unwrap();
    assert_eq!(ch3.wire_id, VehicleDepth::WIRE_ID);
    assert_eq!(ch3.wire_id, CHANNELS[0].wire_id);

    let mut p = producer();
    let sealed: Vec<Vec<u8>> = migrated
        .records()
        .iter()
        .filter(|r| r.channel_id == 3)
        .map(|r| p.channel(1, &r.payload).unwrap())
        .collect();
    let (_, r) = run(&sealed);
    assert_eq!(depth_values(&r), [(1, 12.5, 0.25), (1, -1.0, 3.0)]);

    // The stated limit: the same records, unmigrated, sealed by a configured
    // producer, are delivered with depth and uncertainty exchanged.
    let mut p = producer();
    let unmigrated: Vec<Vec<u8>> = source
        .records_for(3)
        .map(|r| p.channel(1, &r.payload).unwrap())
        .collect();
    let (_, r) = run(&unmigrated);
    assert_eq!(depth_values(&r), [(1, 0.25, 12.5), (1, 3.0, -1.0)]);
}

/// A decoder registration must match the expected layout in schema ID and wire
/// ID, not only in codec (`c1`) and length (`init.rs` `i5`). Each decoder here
/// has the right codec and length, so only those comparisons can refuse it.
#[test]
fn c8_a_decoder_for_another_schema_or_wire_identity_is_refused() {
    let range = layout(&read("../cli/tests/fixtures/channels/range.yaml"));
    assert_eq!(range.schema_id, RANGE_SCHEMA_ID);
    assert_eq!(range.wire_id, RANGE_WIRE_ID);
    assert_eq!(range.wire_len, VehicleDepth::WIRE_LEN);
    assert_eq!(range.codec_id, VehicleDepth::CODEC_ID);
    assert_ne!(RANGE_SCHEMA_ID, VehicleDepth::SCHEMA_ID);
    assert_ne!(RANGE_WIRE_ID, VehicleDepth::WIRE_ID);

    assert_eq!(
        with_depth_decoder::<OtherWireId>(),
        Err(InitError::DecoderMismatch {
            compact_id: 1,
            decoder: "OtherWireId"
        })
    );
    assert_eq!(
        with_depth_decoder::<OtherSchema>(),
        Err(InitError::DecoderMismatch {
            compact_id: 1,
            decoder: "OtherSchema"
        })
    );
    assert_eq!(
        with_depth_decoder::<RangeDecoder>(),
        Err(InitError::DecoderMismatch {
            compact_id: 1,
            decoder: "RangeDecoder"
        })
    );
    // Control: the generated decoder itself is accepted on the same route.
    assert_eq!(with_depth_decoder::<VehicleDepth>(), Ok(()));
}
