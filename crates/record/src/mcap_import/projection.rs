//! Explicit compatibility boundary for the historical one-timestamp container.
use super::{McapArchive, headroom, malformed, out_of_memory};
use crate::{McapRecording, RawRecord, RecordError, RecordingManifest, Result};
use neuradix_time::{ClockDomain, Timestamp};
use serde::Deserialize;
use serde::de::IgnoredAny;
use std::collections::{BTreeMap, BTreeSet};

/// A manifest's keys and nothing else, so that an unknown field is refused
/// before the value tree is built: serde_json would build the tree of an
/// unknown field at any size, about 128 bytes per input byte for nested
/// single-entry objects. The struct parse has already checked each known
/// field. All are optional here, and no value tree is built: the parse
/// allocates only serde_json's scratch for an escaped key and, on refusal, the
/// error, which quotes the unknown key; both are within the manifest's probe.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
#[allow(dead_code)] // Read by serde only.
struct ManifestKeys {
    format_version: IgnoredAny,
    writer: IgnoredAny,
    channels: Vec<ChannelKeys>,
    software: Vec<SoftwareKeys>,
    seed: IgnoredAny,
    note: IgnoredAny,
}
/// A [`crate::Channel`]'s keys.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[allow(dead_code)] // Read by serde only.
struct ChannelKeys {
    id: IgnoredAny,
    name: IgnoredAny,
    schema_id: IgnoredAny,
    clock_domain: IgnoredAny,
    wire: IgnoredAny,
}
/// A [`crate::SoftwareId`]'s keys.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[allow(dead_code)] // Read by serde only.
struct SoftwareKeys {
    name: IgnoredAny,
    version: IgnoredAny,
}

impl McapArchive {
    /// Convert only the fully representable historical Neuradix MCAP profile.
    /// Rejects extra metadata, foreign encodings, unequal publishing/logging
    /// timestamps and missing/conflicting clock provenance. The generic archive
    /// remains the appropriate API for other supported MCAP data.
    pub fn try_into_recording(self) -> Result<McapRecording> {
        let unsupported = || {
            RecordError::UnsupportedMcap(
                "legacy Recording cannot preserve this archive; use McapArchive/import_mcap",
            )
        };
        let summary = &self.summary;
        if summary.header.profile != "neuradix"
            || summary.header.library != concat!("neuradix-record/", env!("CARGO_PKG_VERSION"))
            || summary.metadata.len() != 1
            || self.auxiliary.iter().any(|r| r.opcode != 0x0b)
        {
            return Err(unsupported());
        }
        let metadata = summary
            .metadata
            .get("neuradix.manifest")
            .ok_or_else(unsupported)?;
        if metadata.entries.len() != 1 {
            return Err(unsupported());
        }
        let json = metadata.entries.get("json").ok_or_else(unsupported)?;
        // serde_json allocates without a fallible path. With unknown fields
        // refused first, its value tree follows the manifest's own shape: the
        // densest is a software entry: a 632-byte map node, two key strings and
        // its slot in the array (32 bytes, more with the array's spare
        // capacity) for 25 input bytes, about 28 bytes per input byte. The
        // struct, the tree and its re-serialised copy are alive together:
        // admit that first.
        headroom(json.len().saturating_mul(96))?;
        // Deserialize the struct first: serde rejects duplicate known fields.
        let manifest: RecordingManifest =
            serde_json::from_str(json).map_err(RecordError::Manifest)?;
        serde_json::from_str::<ManifestKeys>(json).map_err(|_| unsupported())?;
        let original: serde_json::Value =
            serde_json::from_str(json).map_err(RecordError::Manifest)?;
        if serde_json::to_value(&manifest).map_err(RecordError::Manifest)? != original {
            return Err(unsupported()); // For example a null where a field is omitted.
        }
        if manifest.format_version != crate::FORMAT_VERSION
            || manifest.channels.len() != summary.channels.len()
        {
            return Err(malformed("manifest/channel set mismatch"));
        }
        let mut domains = BTreeMap::new();
        let mut schemas = BTreeSet::new();
        for c in &manifest.channels {
            let domain = ClockDomain::parse(&c.clock_domain).ok_or_else(unsupported)?;
            if domains.insert(c.id, domain).is_some() {
                return Err(malformed("duplicate manifest channel"));
            }
            let channel = summary
                .channels
                .get(&c.id)
                .ok_or_else(|| malformed("manifest references missing channel"))?;
            let schema = summary
                .schemas
                .get(&channel.schema_id)
                .ok_or_else(unsupported)?;
            if channel.topic != c.name
                || channel.message_encoding != "neuradix"
                || channel.metadata != crate::mcap_write::legacy::channel_metadata(c)
                || schema.name != c.name
                || schema.encoding != "neuradix/schema-id"
                || schema.data != c.schema_id.as_bytes()
            {
                return Err(unsupported());
            }
            schemas.insert(schema.id);
        }
        if schemas.len() != summary.schemas.len() {
            return Err(unsupported());
        }
        // Payloads move; only the record vector is new, reserved fallibly.
        let mut records = Vec::new();
        records
            .try_reserve_exact(self.messages.len())
            .map_err(|_| out_of_memory())?;
        for message in self.messages {
            if message.log_time != message.publish_time {
                return Err(unsupported());
            }
            let domain = *domains
                .get(&message.channel_id)
                .ok_or_else(|| malformed("missing manifest channel"))?;
            records.push(RawRecord {
                channel_id: message.channel_id,
                sequence: u64::from(message.sequence),
                timestamp: Timestamp::new(domain, i128::from(message.log_time)),
                payload: message.data,
            });
        }
        Ok(McapRecording::from_import(manifest, records))
    }
}
