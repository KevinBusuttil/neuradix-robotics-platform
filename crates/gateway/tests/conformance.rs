//! RFC-0024 conformance at the reference gateway.
//!
//! A wrong codec, a compact-ID collision and a forged digest-and-table pair
//! are refused at configuration, before any traffic, on every surface that
//! carries them: the configured manifest, the decoder registrations and the
//! compiled board table. Real legacy traffic from the c8aa467 producer is
//! refused at the envelope, and the same records are accepted once migrated.
//! A hand-assembled frame, with a CRC computed here, checks the wire format
//! independently of the transport crate.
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
    BoardTable, Delivered, FrameOutcome, GeneratedDecoder, InitError, Registration, Rejection,
    Route, RoutingTable,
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

/// A decoder identical to `VehicleDepth` except for the codec it claims.
struct OtherCodec;
impl GeneratedDecoder for OtherCodec {
    const TYPE_NAME: &'static str = "OtherCodec";
    const WIRE_LEN: usize = VehicleDepth::WIRE_LEN;
    const SCHEMA_ID: &'static str = VehicleDepth::SCHEMA_ID;
    const CODEC_ID: &'static str = "neuradix.scalar-le.v1";
    const WIRE_ID: &'static str = VehicleDepth::WIRE_ID;
    fn decode(_: &[u8], _: &str) -> Option<Self> {
        Some(Self)
    }
}
impl neuradix_gateway::Handle<OtherCodec> for Recorder {
    fn handle(&mut self, _: &ChannelBinding, _: OtherCodec) {
        panic!("never routed");
    }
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
    let mut routes = reference::expected_routes::<Recorder>().unwrap();
    let depth = routes.remove(0);
    assert_eq!(depth.expected.compact_id(), 1);
    routes.insert(
        0,
        Route::new(depth.expected, Registration::of::<OtherCodec>()),
    );
    assert_eq!(
        Table::new(reference::MANIFEST_JSON, reference::board_table(), routes).map(|_| ()),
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

/// Every payload in the authentic legacy recording, framed as the c8aa467
/// producer framed it (the frame layer is unchanged since that revision, and
/// it had no channel envelope), is refused at the envelope. One opaque
/// payload begins with the envelope magic byte and is refused for its
/// version instead.
#[test]
fn c6_real_legacy_traffic_never_reaches_a_handler() {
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

/// Migration is the only accepted path for legacy data: the migrated
/// vehicle-depth records carry the reference channel's wire identity and
/// decode to the recorded values. Sealing an unmigrated legacy payload is not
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
