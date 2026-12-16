//! Independent device conformance vectors and the board result transcript.
//!
//! A *device vector set* (`neuradix.device-vectors.v1`) is a hand-written JSON
//! file. It holds a payload layout, rows of values with expected wire bytes
//! written by hand, and malformed inputs that each isolate one refusal cause.
//! No Neuradix codec writes the expected bytes, so a projection that matches
//! them agrees with an independent reading of the wire rather than with itself.
//! [`golden_vectors`](crate::golden_vectors) remain the generator's own
//! regression anchor; they are not independent evidence.
//!
//! The flow has three parts:
//!
//! 1. [`DeviceVectorSet::parse`] validates a set and records the SHA-256 digest
//!    of its exact file bytes. Each vector's values must re-derive its
//!    hand-written bytes, so a typo in either fails closed.
//! 2. [`cpp_device_harness`] and [`rust_device_harness`] emit a harness for a
//!    generated projection. The harness builds each value from its bit pattern,
//!    encodes it, decodes the hand-written bytes using the set's producer wire
//!    ID as data, and gives every malformed input to the decoder. It reports
//!    what happened as `NRXV1` lines and never decides pass or fail.
//! 3. [`check_transcript`] compares a transcript with the set on the host and
//!    returns a [`DeviceVectorReport`] that fails closed.
//!
//! The transcript is line-oriented ASCII, ending each line in `\n` or `\r\n`:
//!
//! ```text
//! NRXV1 BEGIN <set-digest> <reported-wire-id> <cpp|rust>
//! NRXV1 TOOL <key> <value>                   zero or more, before any case
//! NRXV1 ENC <vector> <length> <hex>          encode of the vector's values
//! NRXV1 DEC <vector> <field-hex>... | refused  decode of the hand-written bytes
//! NRXV1 BAD <case> <outcome>                 each malformed case, in set order
//! NRXV1 END <case-records>
//! ```
//!
//! Each vector reports `ENC` then `DEC`, in set order, then every `BAD` case
//! follows. `DEC` prints each field's bit pattern as big-endian hex, two digits
//! per wire byte, in layout order. A C++ `BAD` outcome is `refused-unchanged`
//! when the decoder refused and left its output untouched, `refused-changed`
//! or `accepted`. A Rust decoder has no output parameter, so it reports
//! `refused` or `accepted`. Other lines before `BEGIN` (boot noise) and after
//! `END` are counted and ignored, but an `NRXV1` record there fails the run:
//! it means the capture missed the start of a run or the device ran again.
//! Between `BEGIN` and `END`, any line that is not an expected record fails
//! the run.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::str::FromStr;

use neuradix_contracts::Contract;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::CodegenError;
use crate::layout::{CODEC_ID, WireLayout};
use crate::names::{to_pascal_case, to_snake_case};
use crate::rust_gen::GENERATOR_VERSION;

/// The vector set file format.
pub const SET_FORMAT: &str = "neuradix.device-vectors.v1";
/// The host checker's report format.
pub const REPORT_FORMAT: &str = "neuradix.device-vector-report.v1";
/// The first token of every transcript record.
pub const TRANSCRIPT_TAG: &str = "NRXV1";

const MAX_NAME_LEN: usize = 48;
const MAX_PEER_LEN: usize = 96;
const MAX_MALFORMED_LEN: usize = 256;
const MAX_TOOL_VALUE_LEN: usize = 128;
const MAX_DETAIL_LEN: usize = 240;

/// An error reading a device vector set or emitting its harness.
#[derive(Debug, thiserror::Error)]
pub enum DeviceVectorError {
    /// The file is not JSON of the expected shape.
    #[error("device vector set is not a valid {SET_FORMAT} document: {0}")]
    Json(#[from] serde_json::Error),
    /// The document parsed but breaks a rule of the format.
    #[error("device vector set is invalid: {0}")]
    Invalid(String),
    /// The set does not describe the contract's generated wire.
    #[error("device vector set does not match contract `{contract}`: {detail}")]
    ContractMismatch {
        /// The contract identifier with version.
        contract: String,
        /// What differs.
        detail: String,
    },
    /// Generating names or layout for the contract failed.
    #[error(transparent)]
    Codegen(#[from] CodegenError),
}

fn invalid<T>(detail: impl Into<String>) -> Result<T, DeviceVectorError> {
    Err(DeviceVectorError::Invalid(detail.into()))
}

/// A scalar type in a device vector layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum VectorType {
    /// One byte, `0` or `1`.
    Bool,
    /// IEEE-754 binary32.
    Float32,
    /// IEEE-754 binary64.
    Float64,
    /// Two's-complement 32-bit integer.
    Int32,
    /// Two's-complement 64-bit integer.
    Int64,
    /// Unsigned 32-bit integer.
    Uint32,
    /// Unsigned 64-bit integer.
    Uint64,
}

impl VectorType {
    /// Parse a contract primitive spelling.
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "bool" => Self::Bool,
            "float32" => Self::Float32,
            "float64" => Self::Float64,
            "int32" => Self::Int32,
            "int64" => Self::Int64,
            "uint32" => Self::Uint32,
            "uint64" => Self::Uint64,
            _ => return None,
        })
    }

    /// The contract primitive spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::Float32 => "float32",
            Self::Float64 => "float64",
            Self::Int32 => "int32",
            Self::Int64 => "int64",
            Self::Uint32 => "uint32",
            Self::Uint64 => "uint64",
        }
    }

    /// The encoded width in octets.
    pub const fn size(self) -> usize {
        match self {
            Self::Bool => 1,
            Self::Float32 | Self::Int32 | Self::Uint32 => 4,
            Self::Float64 | Self::Int64 | Self::Uint64 => 8,
        }
    }

    /// Parse a value: `true`/`false`, a float as `0x` and exactly two
    /// lowercase hex digits per octet, or a canonical decimal integer. Returns
    /// the bit pattern, zero-extended.
    pub fn parse_value(self, text: &str) -> Option<u64> {
        match self {
            Self::Bool => match text {
                "false" => Some(0),
                "true" => Some(1),
                _ => None,
            },
            Self::Float32 | Self::Float64 => {
                let digits = text.strip_prefix("0x")?;
                if digits.len() != self.size() * 2 || !is_lower_hex(digits) {
                    return None;
                }
                u64::from_str_radix(digits, 16).ok()
            }
            Self::Int32 => canonical::<i32>(text).map(|v| u64::from(v.cast_unsigned())),
            Self::Int64 => canonical::<i64>(text).map(i64::cast_unsigned),
            Self::Uint32 => canonical::<u32>(text).map(u64::from),
            Self::Uint64 => canonical::<u64>(text),
        }
    }
}

fn canonical<T: FromStr + ToString>(text: &str) -> Option<T> {
    let value: T = text.parse().ok()?;
    (value.to_string() == text).then_some(value)
}

fn is_lower_hex(text: &str) -> bool {
    text.bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// One field of the hand-written layout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VectorField {
    /// Field name; also the generated member name.
    pub name: String,
    /// Scalar type.
    pub ty: VectorType,
    /// Byte offset.
    pub offset: usize,
    /// Encoded width.
    pub size: usize,
}

/// A value row with its hand-written expected bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vector {
    /// Case name, unique in the set.
    pub name: String,
    /// Bit patterns in layout order, zero-extended.
    pub values: Vec<u64>,
    /// Expected wire bytes, exactly as written in the file.
    pub bytes: Vec<u8>,
}

/// The single reason a malformed case must be refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MalformedCause {
    /// Correct length and peer, but a `bool` octet above `1`.
    BoolRange,
    /// Correct peer and every `bool` octet in range that the bytes reach, but
    /// the wrong payload length.
    Length,
    /// Valid payload, but a peer wire ID other than the set's.
    Peer,
}

impl MalformedCause {
    fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "bool-range" => Self::BoolRange,
            "length" => Self::Length,
            "peer" => Self::Peer,
            _ => return None,
        })
    }
}

/// An input the decoder must refuse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MalformedCase {
    /// Case name, unique in the set.
    pub name: String,
    /// The single cause, checked against the data when parsed.
    pub cause: MalformedCause,
    /// Peer wire ID passed to the decoder, as data.
    pub peer_wire_id: String,
    /// The payload passed to the decoder.
    pub bytes: Vec<u8>,
}

/// A validated device vector set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceVectorSet {
    /// `sha256:<hex>` of the exact file bytes.
    pub digest: String,
    /// Free-text description.
    pub description: String,
    /// Contract identifier with version, `namespace/name@version`.
    pub contract: String,
    /// Codec identity.
    pub codec_id: String,
    /// The producer's wire identity, pinned by hand.
    pub wire_id: String,
    /// Exact payload length.
    pub wire_len: usize,
    /// Fields in canonical name order.
    pub layout: Vec<VectorField>,
    /// Value rows.
    pub vectors: Vec<Vector>,
    /// Inputs that must be refused.
    pub malformed: Vec<MalformedCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSet {
    format: String,
    description: String,
    contract: String,
    codec_id: String,
    wire_id: String,
    wire_len: usize,
    layout: Vec<RawField>,
    vectors: Vec<RawVector>,
    malformed: Vec<RawMalformed>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawField {
    name: String,
    #[serde(rename = "type")]
    ty: String,
    offset: usize,
    size: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVector {
    name: String,
    values: Vec<String>,
    bytes: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMalformed {
    name: String,
    cause: String,
    peer_wire_id: String,
    bytes: String,
}

fn is_identifier(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|b| b.is_ascii_lowercase() || b == b'_')
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn is_case_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME_LEN
        && name.as_bytes()[0].is_ascii_alphanumeric()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn is_peer_text(peer: &str) -> bool {
    peer.len() <= MAX_PEER_LEN
        && peer
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b':' | b'.' | b'_' | b'-'))
}

fn is_wire_id(text: &str) -> bool {
    text.strip_prefix("sha256:")
        .is_some_and(|digest| digest.len() == 64 && is_lower_hex(digest))
}

fn parse_hex_groups(text: &str, case: &str) -> Result<Vec<Vec<u8>>, DeviceVectorError> {
    text.split_ascii_whitespace()
        .map(|group| {
            if group.len() % 2 != 0 || !is_lower_hex(group) {
                return invalid(format!(
                    "`{case}`: byte group `{group}` is not lowercase hex octets"
                ));
            }
            Ok(group
                .as_bytes()
                .chunks(2)
                .map(|pair| {
                    let digits = std::str::from_utf8(pair).unwrap_or("00");
                    u8::from_str_radix(digits, 16).unwrap_or(0)
                })
                .collect())
        })
        .collect()
}

impl DeviceVectorSet {
    /// Parse and validate a set from its exact file bytes.
    pub fn parse(file: &[u8]) -> Result<Self, DeviceVectorError> {
        let raw: RawSet = serde_json::from_slice(file)?;
        let digest = format!("sha256:{:x}", Sha256::digest(file));
        if raw.format != SET_FORMAT {
            return invalid(format!("format `{}` is not `{SET_FORMAT}`", raw.format));
        }
        if raw.codec_id != CODEC_ID {
            return invalid(format!(
                "codec `{}` is not `{CODEC_ID}`; this format only describes that codec",
                raw.codec_id
            ));
        }
        if !is_wire_id(&raw.wire_id) {
            return invalid("wire_id must be `sha256:` and 64 lowercase hex digits");
        }
        let layout = Self::parse_layout(&raw)?;
        let mut names = std::collections::BTreeSet::new();
        let mut claim = |name: &str| {
            if !is_case_name(name) {
                return invalid(format!(
                    "case name `{name}` must be 1-{MAX_NAME_LEN} of [a-z0-9-], starting alphanumeric"
                ));
            }
            if !names.insert(name.to_owned()) {
                return invalid(format!("case name `{name}` is repeated"));
            }
            Ok(())
        };
        if raw.vectors.is_empty() {
            return invalid("a set needs at least one vector");
        }
        let mut vectors = Vec::with_capacity(raw.vectors.len());
        for vector in &raw.vectors {
            claim(&vector.name)?;
            vectors.push(Self::parse_vector(vector, &layout)?);
        }
        let mut malformed = Vec::with_capacity(raw.malformed.len());
        for case in &raw.malformed {
            claim(&case.name)?;
            malformed.push(Self::parse_malformed(case, &layout, &raw)?);
        }
        let has_bool = layout.iter().any(|field| field.ty == VectorType::Bool);
        for (cause, applies) in [("bool-range", has_bool), ("length", true), ("peer", true)] {
            let covered = malformed
                .iter()
                .any(|case| MalformedCause::parse(cause) == Some(case.cause));
            if applies && !covered {
                return invalid(format!(
                    "a set needs at least one malformed case with cause `{cause}`"
                ));
            }
        }
        Ok(Self {
            digest,
            description: raw.description,
            contract: raw.contract,
            codec_id: raw.codec_id,
            wire_id: raw.wire_id,
            wire_len: raw.wire_len,
            layout,
            vectors,
            malformed,
        })
    }

    fn parse_layout(raw: &RawSet) -> Result<Vec<VectorField>, DeviceVectorError> {
        if raw.layout.is_empty() {
            return invalid("layout is empty");
        }
        let mut layout: Vec<VectorField> = Vec::with_capacity(raw.layout.len());
        let mut next_offset = 0usize;
        for field in &raw.layout {
            if !is_identifier(&field.name) {
                return invalid(format!(
                    "field `{}` is not a lowercase identifier",
                    field.name
                ));
            }
            if let Some(previous) = layout.last()
                && previous.name.as_str() >= field.name.as_str()
            {
                return invalid(format!(
                    "field `{}` breaks canonical name order after `{}`",
                    field.name, previous.name
                ));
            }
            let Some(ty) = VectorType::parse(&field.ty) else {
                return invalid(format!(
                    "field `{}` has unsupported type `{}`",
                    field.name, field.ty
                ));
            };
            if field.size != ty.size() {
                return invalid(format!(
                    "field `{}` of type `{}` must be {} octets, not {}",
                    field.name,
                    field.ty,
                    ty.size(),
                    field.size
                ));
            }
            if field.offset != next_offset {
                return invalid(format!(
                    "field `{}` starts at {}, expected {next_offset}; the wire has no padding",
                    field.name, field.offset
                ));
            }
            next_offset += field.size;
            layout.push(VectorField {
                name: field.name.clone(),
                ty,
                offset: field.offset,
                size: field.size,
            });
        }
        if next_offset != raw.wire_len {
            return invalid(format!(
                "wire_len {} differs from the layout's {next_offset} octets",
                raw.wire_len
            ));
        }
        Ok(layout)
    }

    fn parse_vector(raw: &RawVector, layout: &[VectorField]) -> Result<Vector, DeviceVectorError> {
        let name = &raw.name;
        if raw.values.len() != layout.len() {
            return invalid(format!(
                "`{name}` has {} values for {} fields",
                raw.values.len(),
                layout.len()
            ));
        }
        let groups = parse_hex_groups(&raw.bytes, name)?;
        if groups.len() != layout.len() {
            return invalid(format!(
                "`{name}` has {} byte groups; write one group per field",
                groups.len()
            ));
        }
        let mut values = Vec::with_capacity(layout.len());
        let mut bytes = Vec::new();
        for ((field, text), group) in layout.iter().zip(&raw.values).zip(&groups) {
            let Some(bits) = field.ty.parse_value(text) else {
                return invalid(format!(
                    "`{name}`: `{text}` is not a canonical {} value",
                    field.ty.as_str()
                ));
            };
            // Re-derive the octets from the value; the file's bytes stay as
            // written so the checker compares against what a person wrote.
            let derived = &bits.to_le_bytes()[..field.size];
            if group.as_slice() != derived {
                return invalid(format!(
                    "`{name}`: field `{}` value {text} encodes as {}, but the file says {}",
                    field.name,
                    hex(derived),
                    hex(group)
                ));
            }
            values.push(bits);
            bytes.extend_from_slice(group);
        }
        Ok(Vector {
            name: name.clone(),
            values,
            bytes,
        })
    }

    fn parse_malformed(
        raw: &RawMalformed,
        layout: &[VectorField],
        set: &RawSet,
    ) -> Result<MalformedCase, DeviceVectorError> {
        let name = &raw.name;
        let Some(cause) = MalformedCause::parse(&raw.cause) else {
            return invalid(format!(
                "`{name}`: cause `{}` is not bool-range, length or peer",
                raw.cause
            ));
        };
        if !is_peer_text(&raw.peer_wire_id) {
            return invalid(format!(
                "`{name}`: peer_wire_id must be at most {MAX_PEER_LEN} of [A-Za-z0-9:._-]"
            ));
        }
        let bytes: Vec<u8> = parse_hex_groups(&raw.bytes, name)?
            .into_iter()
            .flatten()
            .collect();
        if bytes.len() > MAX_MALFORMED_LEN {
            return invalid(format!("`{name}` exceeds {MAX_MALFORMED_LEN} octets"));
        }
        let length_wrong = bytes.len() != set.wire_len;
        let peer_wrong = raw.peer_wire_id != set.wire_id;
        // A bool octet out of range is a cause wherever the bytes reach it,
        // so a short or long case cannot also carry one.
        let bool_wrong = layout.iter().any(|field| {
            field.ty == VectorType::Bool && bytes.get(field.offset).is_some_and(|octet| *octet > 1)
        });
        let actual: Vec<MalformedCause> = [
            (bool_wrong, MalformedCause::BoolRange),
            (length_wrong, MalformedCause::Length),
            (peer_wrong, MalformedCause::Peer),
        ]
        .into_iter()
        .filter_map(|(present, cause)| present.then_some(cause))
        .collect();
        if actual != [cause] {
            return invalid(format!(
                "`{name}` must isolate cause `{}`, but its data shows {actual:?}",
                raw.cause
            ));
        }
        Ok(MalformedCase {
            name: name.clone(),
            cause,
            peer_wire_id: raw.peer_wire_id.clone(),
            bytes,
        })
    }

    /// The contract identifier with version that a set names.
    pub fn contract_id(contract: &Contract) -> String {
        format!("{}@{}", contract.identifier(), contract.metadata.version)
    }

    /// Check that the set describes the contract's generated wire: the same
    /// contract and version, codec, wire ID, length and field descriptors.
    pub fn check_contract(&self, contract: &Contract) -> Result<(), DeviceVectorError> {
        let id = Self::contract_id(contract);
        let mismatch = |detail: String| {
            Err(DeviceVectorError::ContractMismatch {
                contract: id.clone(),
                detail,
            })
        };
        if self.contract != id {
            return mismatch(format!("the set names `{}`", self.contract));
        }
        let layout = WireLayout::for_contract(contract).map_err(CodegenError::from)?;
        if layout.codec_id != self.codec_id {
            return mismatch(format!("generated codec is `{}`", layout.codec_id));
        }
        if layout.wire_id != self.wire_id {
            return mismatch(format!(
                "generated wire ID {} differs from the pinned {}",
                layout.wire_id, self.wire_id
            ));
        }
        if layout.wire_len != self.wire_len || layout.fields.len() != self.layout.len() {
            return mismatch("generated layout length or field count differs".to_owned());
        }
        for (generated, pinned) in layout.fields.iter().zip(&self.layout) {
            if generated.name != pinned.name
                || generated.ty != pinned.ty.as_str()
                || generated.offset != pinned.offset
                || generated.size != pinned.size
            {
                return mismatch(format!(
                    "generated field {} {} @{} ({}) differs from pinned {} {} @{} ({})",
                    generated.name,
                    generated.ty,
                    generated.offset,
                    generated.size,
                    pinned.name,
                    pinned.ty.as_str(),
                    pinned.offset,
                    pinned.size
                ));
            }
        }
        Ok(())
    }

    /// The longest line a conforming harness can emit for this set, excluding
    /// `TOOL` values, which are bounded separately.
    fn max_line_len(&self) -> usize {
        let tag = TRANSCRIPT_TAG.len() + 1;
        let begin = tag + "BEGIN ".len() + self.digest.len() + 1 + self.wire_id.len() + 5;
        let fields: usize = self.layout.iter().map(|f| 1 + 2 * f.size).sum();
        let vectors = self
            .vectors
            .iter()
            .map(|v| {
                let enc = tag + "ENC ".len() + v.name.len() + 1 + 20 + 1 + 2 * self.wire_len;
                let dec = tag + "DEC ".len() + v.name.len() + fields.max(" refused".len());
                enc.max(dec)
            })
            .max()
            .unwrap_or(0);
        let bad = self
            .malformed
            .iter()
            .map(|m| tag + "BAD ".len() + m.name.len() + " refused-unchanged".len())
            .max()
            .unwrap_or(0);
        let tool = tag + "TOOL ".len() + 16 + MAX_TOOL_VALUE_LEN;
        begin
            .max(vectors)
            .max(bad)
            .max(tool)
            .max(tag + "END ".len() + 20)
    }
}

fn names_for(contract: &Contract) -> Result<(String, String), DeviceVectorError> {
    let type_name = to_pascal_case(&contract.metadata.name);
    if type_name.is_empty() {
        return Err(CodegenError::BadName(contract.identifier()).into());
    }
    Ok((type_name, to_snake_case(&contract.metadata.name)))
}

fn cpp_bytes(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        // A zero-length array is ill-formed; the case passes length 0.
        return "0x00".to_owned();
    }
    bytes
        .iter()
        .map(|b| format!("0x{b:02x}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn uint_for(size: usize) -> &'static str {
    match size {
        1 => "uint8_t",
        4 => "uint32_t",
        _ => "uint64_t",
    }
}

/// Emit a C++11 harness for the header that [`crate::generate_cpp_for_target`]
/// produces for `contract`. The same source compiles on a host and for AVR,
/// where the tables move to program memory.
///
/// The caller supplies `extern "C" void nrxv_line(const char* line)`, which
/// writes one transcript line (for example, `Serial.println` on a board), and
/// calls `nrxv_run()` once. Values are built from bit patterns with `memcpy`,
/// so no decimal or float literal stands between the set and the projection.
pub fn cpp_device_harness(
    contract: &Contract,
    set: &DeviceVectorSet,
) -> Result<String, DeviceVectorError> {
    set.check_contract(contract)?;
    let (type_name, header) = names_for(contract)?;
    let fields = &set.layout;
    let line_cap = set.max_line_len() + 1;
    let max_bad = set
        .malformed
        .iter()
        .map(|m| m.bytes.len())
        .max()
        .unwrap_or(0)
        .max(1);
    let max_peer = set
        .malformed
        .iter()
        .map(|m| m.peer_wire_id.len() + 1)
        .max()
        .unwrap_or(1);

    let mut c = String::new();
    let _ = writeln!(
        c,
        "// @generated by neuradix-embedded-codegen {GENERATOR_VERSION}. DO NOT EDIT."
    );
    let _ = writeln!(c, "// Device vector harness for {}.", set.contract);
    let _ = writeln!(c, "// Vector set: {} ({SET_FORMAT}).", set.digest);
    c.push_str("// Reports NRXV1 records through nrxv_line(); the host checker decides.\n");
    c.push_str(
        "// Provide: extern \"C\" void nrxv_line(const char* line); then call nrxv_run().\n",
    );
    let _ = writeln!(c, "#include \"{header}.h\"");
    c.push_str(
        "#include <limits.h>\n#include <stdint.h>\n#include <stddef.h>\n#include <string.h>\n",
    );
    c.push_str("#if defined(__AVR__)\n#include <avr/pgmspace.h>\n#include <avr/version.h>\n");
    c.push_str("#define NRXV_ROM PROGMEM\n");
    c.push_str("#define NRXV_ROM_COPY(dst, src, n) memcpy_P((dst), (src), (n))\n");
    c.push_str("#else\n#define NRXV_ROM\n");
    c.push_str("#define NRXV_ROM_COPY(dst, src, n) memcpy((dst), (src), (n))\n#endif\n");
    c.push_str("#define NRXV_STR2(x) #x\n#define NRXV_STR(x) NRXV_STR2(x)\n\n");
    c.push_str("extern \"C\" void nrxv_line(const char* line);\n");
    c.push_str("extern \"C\" unsigned long nrxv_run(void);\n\n");
    c.push_str("namespace {\n\n");
    let _ = writeln!(c, "typedef neuradix::{type_name} NrxvT;");
    for field in fields {
        let _ = writeln!(
            c,
            "static_assert(sizeof(NrxvT::{}) == {}, \"{} must occupy {} octets\");",
            field.name, field.size, field.name, field.size
        );
    }
    let _ = writeln!(c, "const unsigned NRXV_FIELDS = {};", fields.len());
    let _ = writeln!(
        c,
        "const char NRXV_SET_DIGEST[] NRXV_ROM = \"{}\";",
        set.digest
    );
    c.push_str("// The producer's identity travels as data, never the receiver's constant.\n");
    let _ = writeln!(
        c,
        "const char NRXV_PRODUCER_WIRE_ID[] NRXV_ROM = \"{}\";",
        set.wire_id
    );
    let _ = writeln!(
        c,
        "const uint64_t NRXV_VALUES[{}][NRXV_FIELDS] NRXV_ROM = {{",
        set.vectors.len()
    );
    for vector in &set.vectors {
        let row: Vec<String> = vector
            .values
            .iter()
            .map(|bits| format!("0x{bits:x}ULL"))
            .collect();
        let _ = writeln!(c, "  {{{}}},", row.join(", "));
    }
    c.push_str("};\n");
    let _ = writeln!(
        c,
        "const uint8_t NRXV_INPUTS[{}][NrxvT::WIRE_LEN] NRXV_ROM = {{",
        set.vectors.len()
    );
    for vector in &set.vectors {
        let _ = writeln!(c, "  {{{}}},", cpp_bytes(&vector.bytes));
    }
    c.push_str("};\n");
    for (i, vector) in set.vectors.iter().enumerate() {
        let _ = writeln!(
            c,
            "const char NRXV_VECTOR_{i}[] NRXV_ROM = \"{}\";",
            vector.name
        );
    }
    for (i, case) in set.malformed.iter().enumerate() {
        let _ = writeln!(
            c,
            "const char NRXV_BAD_NAME_{i}[] NRXV_ROM = \"{}\";",
            case.name
        );
        let _ = writeln!(
            c,
            "const uint8_t NRXV_BAD_BYTES_{i}[] NRXV_ROM = {{{}}};",
            cpp_bytes(&case.bytes)
        );
        let _ = writeln!(
            c,
            "const char NRXV_BAD_PEER_{i}[] NRXV_ROM = \"{}\";",
            case.peer_wire_id
        );
    }
    let _ = writeln!(c, "\nchar nrxv_buf[{line_cap}];");
    c.push_str(
        r#"size_t nrxv_used;
bool nrxv_overflow;
unsigned long nrxv_records;

void nrxv_putc(char ch) {
  if (nrxv_used + 1 < sizeof(nrxv_buf)) nrxv_buf[nrxv_used++] = ch;
  else nrxv_overflow = true;
}
void nrxv_put(const char* s) { while (*s) nrxv_putc(*s++); }
void nrxv_put_rom(const char* s) {
  for (;;) {
    char ch;
    NRXV_ROM_COPY(&ch, s++, 1);
    if (ch == '\0') return;
    nrxv_putc(ch);
  }
}
void nrxv_hex(uint64_t v, unsigned digits) {
  while (digits > 0) {
    --digits;
    nrxv_putc("0123456789abcdef"[(unsigned)(v >> (4 * digits)) & 0xfu]);
  }
}
void nrxv_dec(unsigned long v) {
  char tmp[20];
  unsigned n = 0;
  do { tmp[n++] = (char)('0' + v % 10); v /= 10; } while (v != 0);
  while (n > 0) nrxv_putc(tmp[--n]);
}
void nrxv_start(const char* kind) {
  nrxv_used = 0;
  nrxv_overflow = false;
  nrxv_put("NRXV1 ");
  nrxv_put(kind);
}
void nrxv_emit() {
  if (nrxv_overflow) { nrxv_line("NRXV1 OVERFLOW"); return; }
  nrxv_buf[nrxv_used] = '\0';
  nrxv_line(nrxv_buf);
}

"#,
    );
    c.push_str("void nrxv_set_fields(NrxvT& v, const uint64_t* row) {\n");
    for (i, field) in fields.iter().enumerate() {
        if field.ty == VectorType::Bool {
            let _ = writeln!(c, "  v.{} = row[{i}] != 0;", field.name);
        } else {
            let ut = uint_for(field.size);
            let _ = writeln!(
                c,
                "  {{ {ut} b = ({ut})row[{i}]; memcpy(&v.{0}, &b, sizeof(v.{0})); }}",
                field.name
            );
        }
    }
    c.push_str("}\n\n");
    c.push_str("void nrxv_put_fields(const NrxvT& v) {\n");
    for field in fields {
        let ut = uint_for(field.size);
        let _ = writeln!(
            c,
            "  {{ {ut} b; memcpy(&b, &v.{0}, sizeof(b)); nrxv_putc(' '); nrxv_hex(b, {1}); }}",
            field.name,
            field.size * 2
        );
    }
    c.push_str("}\n\n");
    c.push_str(
        r#"void nrxv_vector(unsigned i, const char* name) {
  uint64_t row[NRXV_FIELDS];
  NRXV_ROM_COPY(row, NRXV_VALUES[i], sizeof(row));
  NrxvT v;
  memset(&v, 0, sizeof(v));
  nrxv_set_fields(v, row);
  uint8_t out[NrxvT::WIRE_LEN];
  memset(out, 0xa5, sizeof(out));
  size_t n = v.encode(out, sizeof(out));
  nrxv_start("ENC ");
  nrxv_put_rom(name);
  nrxv_putc(' ');
  nrxv_dec((unsigned long)n);
  if (n > 0 && n <= sizeof(out)) {
    nrxv_putc(' ');
    for (size_t k = 0; k < n; ++k) nrxv_hex(out[k], 2);
  }
  nrxv_emit();
  ++nrxv_records;

  uint8_t in[NrxvT::WIRE_LEN];
  NRXV_ROM_COPY(in, NRXV_INPUTS[i], sizeof(in));
  char peer[sizeof(NRXV_PRODUCER_WIRE_ID)];
  NRXV_ROM_COPY(peer, NRXV_PRODUCER_WIRE_ID, sizeof(peer));
  NrxvT d;
  memset(&d, 0, sizeof(d));
  nrxv_start("DEC ");
  nrxv_put_rom(name);
  if (NrxvT::decode(in, sizeof(in), d, peer)) nrxv_put_fields(d);
  else nrxv_put(" refused");
  nrxv_emit();
  ++nrxv_records;
}

"#,
    );
    let _ = writeln!(
        c,
        "void nrxv_bad(const char* name, const uint8_t* bytes, size_t len, const char* peer_rom, size_t peer_size) {{"
    );
    let _ = writeln!(c, "  uint8_t in[{max_bad}];");
    let _ = writeln!(c, "  char peer[{max_peer}];");
    c.push_str(
        r#"  if (len > sizeof(in) || peer_size > sizeof(peer)) {
    nrxv_line("NRXV1 OVERFLOW");
    return;
  }
  NRXV_ROM_COPY(in, bytes, len);
  NRXV_ROM_COPY(peer, peer_rom, peer_size);
  NrxvT out;
  memset(&out, 0xa5, sizeof(out));
  uint8_t before[sizeof(NrxvT)];
  memcpy(before, &out, sizeof(out));
  bool accepted = NrxvT::decode(in, len, out, peer);
  nrxv_start("BAD ");
  nrxv_put_rom(name);
  if (accepted) nrxv_put(" accepted");
  else if (memcmp(before, &out, sizeof(out)) == 0) nrxv_put(" refused-unchanged");
  else nrxv_put(" refused-changed");
  nrxv_emit();
  ++nrxv_records;
}

}  // namespace

extern "C" unsigned long nrxv_run(void) {
  nrxv_records = 0;
  nrxv_start("BEGIN ");
  nrxv_put_rom(NRXV_SET_DIGEST);
  nrxv_putc(' ');
  nrxv_put(NrxvT::WIRE_ID);
  nrxv_put(" cpp");
  nrxv_emit();
  nrxv_start("TOOL compiler ");
  nrxv_put(__VERSION__);
  nrxv_emit();
  nrxv_start("TOOL cplusplus ");
  nrxv_put(NRXV_STR(__cplusplus));
  nrxv_emit();
#if defined(__AVR__)
#if defined(__AVR_DEVICE_NAME__)
  nrxv_start("TOOL mcu ");
  nrxv_put(NRXV_STR(__AVR_DEVICE_NAME__));
  nrxv_emit();
#endif
  nrxv_start("TOOL avr-libc ");
  nrxv_put(__AVR_LIBC_VERSION_STRING__);
  nrxv_emit();
#endif
  {
    const uint16_t one = 1;
    uint8_t first;
    memcpy(&first, &one, 1);
    nrxv_start("TOOL abi char-bit=");
    nrxv_dec(CHAR_BIT);
    nrxv_put(" float=");
    nrxv_dec((unsigned long)sizeof(float));
    nrxv_put(" double=");
    nrxv_dec((unsigned long)sizeof(double));
    nrxv_put(" long=");
    nrxv_dec((unsigned long)sizeof(long));
    nrxv_put(" pointer=");
    nrxv_dec((unsigned long)sizeof(void*));
    nrxv_put(first == 1 ? " endian=little" : " endian=big");
    nrxv_emit();
  }
"#,
    );
    for i in 0..set.vectors.len() {
        let _ = writeln!(c, "  nrxv_vector({i}, NRXV_VECTOR_{i});");
    }
    for (i, case) in set.malformed.iter().enumerate() {
        let _ = writeln!(
            c,
            "  nrxv_bad(NRXV_BAD_NAME_{i}, NRXV_BAD_BYTES_{i}, {}, NRXV_BAD_PEER_{i}, sizeof(NRXV_BAD_PEER_{i}));",
            case.bytes.len()
        );
    }
    c.push_str("  nrxv_start(\"END \");\n  nrxv_dec(nrxv_records);\n  nrxv_emit();\n");
    c.push_str("  return nrxv_records;\n}\n");
    Ok(c)
}

/// Emit a `no_std` Rust harness module for the code that
/// [`crate::generate_nostd_rust`] produces for `contract`.
///
/// Include the generated codec as a sibling module named `codec`, and this
/// harness as another module; then call `run(&mut sink)`. The harness uses
/// only `core` and a fixed line buffer, so it builds for bare-metal targets.
pub fn rust_device_harness(
    contract: &Contract,
    set: &DeviceVectorSet,
) -> Result<String, DeviceVectorError> {
    set.check_contract(contract)?;
    let (type_name, _) = names_for(contract)?;
    let fields = &set.layout;
    let line_cap = set.max_line_len();
    let mut r = String::new();
    let _ = writeln!(
        r,
        "// @generated by neuradix-embedded-codegen {GENERATOR_VERSION}. DO NOT EDIT."
    );
    let _ = writeln!(r, "// Device vector harness for {}.", set.contract);
    let _ = writeln!(r, "// Vector set: {} ({SET_FORMAT}).", set.digest);
    r.push_str("// Reports NRXV1 records through `sink`; the host checker decides.\n");
    let _ = writeln!(r, "use super::codec::{type_name} as T;\n");
    let _ = writeln!(r, "const SET_DIGEST: &str = \"{}\";", set.digest);
    r.push_str("// The producer's identity travels as data, never the receiver's constant.\n");
    let _ = writeln!(r, "const PRODUCER_WIRE_ID: &str = \"{}\";", set.wire_id);
    let _ = writeln!(r, "const LINE_CAP: usize = {line_cap};");
    let n = set.vectors.len();
    let f = fields.len();
    let _ = writeln!(r, "const NAMES: [&str; {n}] = [");
    for vector in &set.vectors {
        let _ = writeln!(r, "    \"{}\",", vector.name);
    }
    r.push_str("];\n");
    let _ = writeln!(r, "const VALUES: [[u64; {f}]; {n}] = [");
    for vector in &set.vectors {
        let row: Vec<String> = vector
            .values
            .iter()
            .map(|bits| format!("0x{bits:x}"))
            .collect();
        let _ = writeln!(r, "    [{}],", row.join(", "));
    }
    r.push_str("];\n");
    let _ = writeln!(r, "const INPUTS: [[u8; T::WIRE_LEN]; {n}] = [");
    for vector in &set.vectors {
        let _ = writeln!(r, "    [{}],", cpp_bytes(&vector.bytes));
    }
    r.push_str("];\n");
    let _ = writeln!(
        r,
        "const BAD: [(&str, &[u8], &str); {}] = [",
        set.malformed.len()
    );
    for case in &set.malformed {
        let bytes = if case.bytes.is_empty() {
            String::new()
        } else {
            cpp_bytes(&case.bytes)
        };
        let _ = writeln!(
            r,
            "    (\"{}\", &[{bytes}], \"{}\"),",
            case.name, case.peer_wire_id
        );
    }
    r.push_str("];\n\n");
    r.push_str(
        r#"struct Line {
    buf: [u8; LINE_CAP],
    len: usize,
    overflow: bool,
}

impl Line {
    fn start(kind: &str) -> Self {
        let mut line = Self { buf: [0; LINE_CAP], len: 0, overflow: false };
        line.put("NRXV1 ");
        line.put(kind);
        line
    }
    fn byte(&mut self, b: u8) {
        if self.len < LINE_CAP {
            self.buf[self.len] = b;
            self.len += 1;
        } else {
            self.overflow = true;
        }
    }
    fn put(&mut self, s: &str) {
        for &b in s.as_bytes() {
            self.byte(b);
        }
    }
    fn hex(&mut self, v: u64, digits: u32) {
        let mut d = digits;
        while d > 0 {
            d -= 1;
            self.byte(b"0123456789abcdef"[((v >> (4 * d)) & 0xf) as usize]);
        }
    }
    fn dec(&mut self, v: u64) {
        let mut tmp = [0u8; 20];
        let mut n = 0;
        let mut v = v;
        loop {
            tmp[n] = b'0' + (v % 10) as u8;
            n += 1;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        while n > 0 {
            n -= 1;
            self.byte(tmp[n]);
        }
    }
    fn emit(self, sink: &mut dyn FnMut(&str)) {
        match core::str::from_utf8(&self.buf[..self.len]) {
            Ok(text) if !self.overflow => sink(text),
            _ => sink("NRXV1 OVERFLOW"),
        }
    }
}

"#,
    );
    let _ = writeln!(r, "fn values(row: &[u64; {f}]) -> T {{\n    T {{");
    for (i, field) in fields.iter().enumerate() {
        let expr = match field.ty {
            VectorType::Bool => format!("row[{i}] != 0"),
            VectorType::Float32 => format!("f32::from_bits(row[{i}] as u32)"),
            VectorType::Float64 => format!("f64::from_bits(row[{i}])"),
            VectorType::Int32 => format!("(row[{i}] as u32).cast_signed()"),
            VectorType::Int64 => format!("row[{i}].cast_signed()"),
            VectorType::Uint32 => format!("row[{i}] as u32"),
            VectorType::Uint64 => format!("row[{i}]"),
        };
        let _ = writeln!(r, "        {}: {expr},", field.name);
    }
    r.push_str("    }\n}\n\n");
    r.push_str("fn put_fields(line: &mut Line, v: &T) {\n");
    for field in fields {
        let name = &field.name;
        let expr = match field.ty {
            VectorType::Bool => format!("u64::from(u8::from(v.{name}))"),
            VectorType::Float32 => format!("u64::from(v.{name}.to_bits())"),
            VectorType::Float64 => format!("v.{name}.to_bits()"),
            VectorType::Int32 => format!("u64::from(v.{name}.cast_unsigned())"),
            VectorType::Int64 => format!("v.{name}.cast_unsigned()"),
            VectorType::Uint32 => format!("u64::from(v.{name})"),
            VectorType::Uint64 => format!("v.{name}"),
        };
        let _ = writeln!(
            r,
            "    line.byte(b' ');\n    line.hex({expr}, {});",
            field.size * 2
        );
    }
    r.push_str("}\n\n");
    r.push_str(
        r#"/// Run every case and report it through `sink`; returns the case records.
pub fn run(sink: &mut dyn FnMut(&str)) -> u64 {
    let mut records = 0u64;
    let mut line = Line::start("BEGIN ");
    line.put(SET_DIGEST);
    line.byte(b' ');
    line.put(T::WIRE_ID);
    line.put(" rust");
    line.emit(sink);
    let mut line = Line::start("TOOL abi pointer-bits=");
    line.dec(u64::from(usize::BITS));
    line.put(if cfg!(target_endian = "little") { " endian=little" } else { " endian=big" });
    line.emit(sink);
    for ((name, row), input) in NAMES.iter().zip(VALUES.iter()).zip(INPUTS.iter()) {
        let mut out = [0xa5u8; T::WIRE_LEN];
        let mut line = Line::start("ENC ");
        line.put(name);
        line.byte(b' ');
        match values(row).encode(&mut out) {
            Some(n) => {
                line.dec(n as u64);
                if let Some(bytes) = out.get(..n).filter(|bytes| !bytes.is_empty()) {
                    line.byte(b' ');
                    for b in bytes {
                        line.hex(u64::from(*b), 2);
                    }
                }
            }
            None => line.dec(0),
        }
        line.emit(sink);
        records += 1;
        let mut line = Line::start("DEC ");
        line.put(name);
        match T::decode(input, PRODUCER_WIRE_ID) {
            Some(decoded) => put_fields(&mut line, &decoded),
            None => line.put(" refused"),
        }
        line.emit(sink);
        records += 1;
    }
    for (name, bytes, peer) in BAD {
        let mut line = Line::start("BAD ");
        line.put(name);
        line.put(match T::decode(bytes, peer) {
            Some(_) => " accepted",
            None => " refused",
        });
        line.emit(sink);
        records += 1;
    }
    let mut line = Line::start("END ");
    line.dec(records);
    line.emit(sink);
    records
}
"#,
    );
    Ok(r)
}

/// Where a transcript came from, as declared by whoever collected it. The
/// checker cannot verify this; only a `physical-board` transcript captured
/// under an approved procedure can support a hardware claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Execution {
    /// Built and run natively on the host.
    HostNative,
    /// Run in an instruction-set simulator.
    Simulated,
    /// Run on an identified physical board.
    PhysicalBoard,
}

/// The overall result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    /// Every expected record matched and the run was well formed.
    Pass,
    /// Anything else.
    Fail,
}

/// A case record type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordKind {
    /// Encode of a vector's values.
    Enc,
    /// Decode of a vector's hand-written bytes.
    Dec,
    /// Refusal of a malformed case.
    Bad,
}

impl RecordKind {
    fn parse(token: &str) -> Option<Self> {
        Some(match token {
            "ENC" => Self::Enc,
            "DEC" => Self::Dec,
            "BAD" => Self::Bad,
            _ => return None,
        })
    }
}

/// How one expected record fared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CaseOutcome {
    /// Reported exactly as expected.
    Matched,
    /// Reported, but not as expected.
    Mismatched,
    /// Never reported.
    Missing,
}

/// One expected record and its outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CaseReport {
    /// Record type.
    pub kind: RecordKind,
    /// Case name.
    pub name: String,
    /// Outcome.
    pub outcome: CaseOutcome,
    /// Expected and reported text when mismatched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// A `TOOL` record, as reported by the device. Informative, not verified.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolRecord {
    /// Key token.
    pub key: String,
    /// Remainder of the line.
    pub value: String,
}

/// The host comparison of one transcript against one set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeviceVectorReport {
    /// Always [`REPORT_FORMAT`].
    pub format: &'static str,
    /// Digest of the set the host compared against.
    pub set_digest: String,
    /// Contract named by the set.
    pub contract: String,
    /// Producer wire ID pinned by the set.
    pub wire_id: String,
    /// Declared provenance of the transcript.
    pub execution: Execution,
    /// `cpp` or `rust`, from `BEGIN`.
    pub language: Option<String>,
    /// Set digest the device reported.
    pub reported_set_digest: Option<String>,
    /// Wire ID the device's projection reported.
    pub reported_wire_id: Option<String>,
    /// Device-reported tool and ABI records.
    pub tools: Vec<ToolRecord>,
    /// Expected case records.
    pub expected: usize,
    /// Distinct expected records the device reported.
    pub executed: usize,
    /// Records that matched.
    pub matched: usize,
    /// Overall result.
    pub verdict: Verdict,
    /// Every expected record, in set order.
    pub cases: Vec<CaseReport>,
    /// Structural problems; any entry fails the run.
    pub problems: Vec<String>,
    /// Lines outside `BEGIN` .. `END`.
    pub ignored_lines: usize,
}

impl DeviceVectorReport {
    /// Serialise as compact JSON with sorted keys.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        Ok(serde_json::to_value(self)?.to_string())
    }
}

fn clip(text: &str) -> String {
    if text.len() <= MAX_DETAIL_LEN {
        return text.to_owned();
    }
    let mut end = MAX_DETAIL_LEN;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &text[..end])
}

enum Phase {
    Before,
    Running,
    Done,
}

/// Compare a transcript with a set. The report fails closed: a missing,
/// repeated, reordered, unknown or mismatched record, a wrong set digest or
/// wire ID, a second `BEGIN`, any `NRXV1` record before `BEGIN` or after
/// `END`, a wrong `END` count or a truncated run all fail.
pub fn check_transcript(
    set: &DeviceVectorSet,
    transcript: &str,
    execution: Execution,
) -> DeviceVectorReport {
    let mut expected: Vec<(RecordKind, &str)> = Vec::new();
    for vector in &set.vectors {
        expected.push((RecordKind::Enc, &vector.name));
        expected.push((RecordKind::Dec, &vector.name));
    }
    for case in &set.malformed {
        expected.push((RecordKind::Bad, &case.name));
    }
    let index: BTreeMap<(RecordKind, &str), usize> = expected
        .iter()
        .enumerate()
        .map(|(i, key)| (*key, i))
        .collect();
    let mut report = DeviceVectorReport {
        format: REPORT_FORMAT,
        set_digest: set.digest.clone(),
        contract: set.contract.clone(),
        wire_id: set.wire_id.clone(),
        execution,
        language: None,
        reported_set_digest: None,
        reported_wire_id: None,
        tools: Vec::new(),
        expected: expected.len(),
        executed: 0,
        matched: 0,
        verdict: Verdict::Fail,
        cases: expected
            .iter()
            .map(|(kind, name)| CaseReport {
                kind: *kind,
                name: (*name).to_owned(),
                outcome: CaseOutcome::Missing,
                detail: None,
            })
            .collect(),
        problems: Vec::new(),
        ignored_lines: 0,
    };
    let mut phase = Phase::Before;
    let mut next = 0usize;
    let mut case_lines = 0usize;
    let mut lines: Vec<&str> = transcript.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    for (number, raw) in lines.into_iter().enumerate() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let number = number + 1;
        let tokens: Vec<&str> = line.split(' ').collect();
        let is_record = tokens.first() == Some(&TRANSCRIPT_TAG);
        match phase {
            Phase::Before if is_record && tokens.get(1) == Some(&"BEGIN") => {
                check_begin(set, &tokens, &mut report);
                phase = Phase::Running;
                continue;
            }
            Phase::Before | Phase::Done if !is_record => {
                report.ignored_lines += 1;
                continue;
            }
            Phase::Before => {
                report.problems.push(format!(
                    "line {number}: NRXV1 record before BEGIN; capture the whole run: `{}`",
                    clip(line)
                ));
                continue;
            }
            Phase::Done => {
                report.problems.push(format!(
                    "line {number}: NRXV1 record after END; the device may have run again: `{}`",
                    clip(line)
                ));
                continue;
            }
            Phase::Running => {}
        }
        if !is_record {
            report.problems.push(format!(
                "line {number}: not an NRXV1 record: `{}`",
                clip(line)
            ));
            continue;
        }
        match tokens.get(1).copied().unwrap_or_default() {
            "BEGIN" => report.problems.push(format!(
                "line {number}: second BEGIN before END; the device may have restarted"
            )),
            "TOOL" => {
                let mut parts = line.splitn(4, ' ').skip(2);
                let (Some(key), Some(value)) = (parts.next(), parts.next()) else {
                    report
                        .problems
                        .push(format!("line {number}: TOOL needs a key and a value"));
                    continue;
                };
                if case_lines > 0 {
                    report
                        .problems
                        .push(format!("line {number}: TOOL after the first case record"));
                } else if report.tools.iter().any(|tool| tool.key == key) {
                    report
                        .problems
                        .push(format!("line {number}: TOOL `{key}` repeated"));
                } else {
                    report.tools.push(ToolRecord {
                        key: key.to_owned(),
                        value: clip(value),
                    });
                }
            }
            "END" => {
                match tokens.get(2).and_then(|t| canonical::<usize>(t)) {
                    Some(count) if tokens.len() == 3 && count == case_lines => {}
                    _ => report.problems.push(format!(
                        "line {number}: END must report {case_lines} case records, got `{}`",
                        clip(line)
                    )),
                }
                phase = Phase::Done;
            }
            "OVERFLOW" => report
                .problems
                .push(format!("line {number}: the device line buffer overflowed")),
            other => {
                let Some(kind) = RecordKind::parse(other) else {
                    report
                        .problems
                        .push(format!("line {number}: unknown record `{}`", clip(other)));
                    continue;
                };
                case_lines += 1;
                if tokens.iter().any(|t| t.is_empty()) {
                    report
                        .problems
                        .push(format!("line {number}: empty token in `{}`", clip(line)));
                }
                let name = tokens.get(2).copied().unwrap_or_default();
                let Some(&slot) = index.get(&(kind, name)) else {
                    report.problems.push(format!(
                        "line {number}: {other} `{}` is not in the set",
                        clip(name)
                    ));
                    continue;
                };
                let case = &mut report.cases[slot];
                if case.outcome != CaseOutcome::Missing {
                    report
                        .problems
                        .push(format!("line {number}: {other} `{name}` repeated"));
                    continue;
                }
                if slot != next {
                    report.problems.push(format!(
                        "line {number}: {other} `{name}` out of order; expected {:?} `{}`",
                        expected.get(next).map(|e| e.0),
                        expected.get(next).map_or("<none>", |e| e.1)
                    ));
                }
                next = slot + 1;
                report.executed += 1;
                let rest = &tokens[3..];
                let failure = match kind {
                    RecordKind::Enc => check_enc(set, name, rest),
                    RecordKind::Dec => check_dec(set, name, rest),
                    RecordKind::Bad => check_bad(report.language.as_deref(), rest),
                };
                let case = &mut report.cases[slot];
                match failure {
                    None => {
                        case.outcome = CaseOutcome::Matched;
                        report.matched += 1;
                    }
                    Some(detail) => {
                        case.outcome = CaseOutcome::Mismatched;
                        case.detail = Some(clip(&detail));
                    }
                }
            }
        }
    }
    match phase {
        Phase::Before => report.problems.push("no NRXV1 BEGIN record".to_owned()),
        Phase::Running => report
            .problems
            .push("transcript ends before END; the run is truncated".to_owned()),
        Phase::Done => {}
    }
    let missing = report.expected - report.executed;
    if missing > 0 {
        report
            .problems
            .push(format!("{missing} expected records were not reported"));
    }
    let mismatched = report.executed - report.matched;
    if mismatched > 0 {
        report
            .problems
            .push(format!("{mismatched} reported records did not match"));
    }
    if report.problems.is_empty() && report.matched == report.expected {
        report.verdict = Verdict::Pass;
    }
    report
}

fn check_begin(set: &DeviceVectorSet, tokens: &[&str], report: &mut DeviceVectorReport) {
    if tokens.len() != 5 {
        report
            .problems
            .push("BEGIN needs a set digest, a wire ID and a language".to_owned());
    }
    let digest = tokens.get(2).copied().unwrap_or_default();
    let wire_id = tokens.get(3).copied().unwrap_or_default();
    let language = tokens.get(4).copied().unwrap_or_default();
    if digest != set.digest {
        report.problems.push(format!(
            "device ran set {}, but the host compared against {}",
            clip(digest),
            set.digest
        ));
    }
    if wire_id != set.wire_id {
        report.problems.push(format!(
            "device projection reports wire ID {}, but the set pins {}",
            clip(wire_id),
            set.wire_id
        ));
    }
    if !matches!(language, "cpp" | "rust") {
        report
            .problems
            .push(format!("unknown harness language `{}`", clip(language)));
    }
    report.reported_set_digest = Some(clip(digest));
    report.reported_wire_id = Some(clip(wire_id));
    report.language = Some(clip(language));
}

fn check_enc(set: &DeviceVectorSet, name: &str, rest: &[&str]) -> Option<String> {
    let Some(vector) = set.vectors.iter().find(|v| v.name == name) else {
        return Some(format!("vector `{name}` is not in the set"));
    };
    let expected = [set.wire_len.to_string(), hex(&vector.bytes)];
    (rest != expected).then(|| {
        format!(
            "expected `{}`, reported `{}`",
            expected.join(" "),
            rest.join(" ")
        )
    })
}

fn check_dec(set: &DeviceVectorSet, name: &str, rest: &[&str]) -> Option<String> {
    let Some(vector) = set.vectors.iter().find(|v| v.name == name) else {
        return Some(format!("vector `{name}` is not in the set"));
    };
    let expected: Vec<String> = set
        .layout
        .iter()
        .zip(&vector.values)
        .map(|(field, bits)| format!("{bits:0width$x}", width = field.size * 2))
        .collect();
    (rest != expected).then(|| {
        format!(
            "expected `{}`, reported `{}`",
            expected.join(" "),
            rest.join(" ")
        )
    })
}

fn check_bad(language: Option<&str>, rest: &[&str]) -> Option<String> {
    let expected = match language {
        Some("cpp") => "refused-unchanged",
        Some("rust") => "refused",
        _ => return Some("no valid BEGIN language to judge refusal".to_owned()),
    };
    (rest != [expected]).then(|| format!("expected `{expected}`, reported `{}`", rest.join(" ")))
}
