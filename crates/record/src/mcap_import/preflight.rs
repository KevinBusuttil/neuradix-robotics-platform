//! Allocation-free length/shape validation before maintained record parsing.
//! binrw string counts are otherwise allowed to request attacker-chosen storage.
use super::limits::check;
use super::{McapImportLimits, malformed};
use crate::{RecordError, Result};

pub(super) struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}
impl<'a> Cursor<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }
    pub fn take(&mut self, size: usize) -> Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(size)
            .filter(|end| *end <= self.data.len())
            .ok_or_else(|| malformed("field extends past record"))?;
        let out = &self.data[self.pos..end];
        self.pos = end;
        Ok(out)
    }
    pub fn u32(&mut self) -> Result<usize> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize)
    }
    pub fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn string(&mut self, limits: McapImportLimits) -> Result<usize> {
        let len = self.u32()?;
        check(len as u64, limits.string_bytes as u64, "string bytes")?;
        std::str::from_utf8(self.take(len)?).map_err(|_| malformed("invalid UTF-8"))?;
        Ok(len)
    }
    /// Entries and the total length of their strings.
    fn map(&mut self, limits: McapImportLimits, width: Option<usize>) -> Result<(usize, usize)> {
        let len = self.u32()?;
        let mut inner = Cursor::new(self.take(len)?);
        let mut entries = 0;
        let mut text = 0;
        while inner.remaining() > 0 {
            entries += 1;
            check(entries as u64, limits.entries as u64, "map/array entries")?;
            if let Some(width) = width {
                inner.take(width)?;
            } else {
                text += inner.string(limits)?;
                text += inner.string(limits)?;
            }
        }
        Ok((entries, text))
    }
}

/// What admitting one record costs.
pub(super) struct Cost {
    /// Conservative persistent charge for definitions and retained bytes.
    pub charge: u64,
    /// A bound on what parsing it allocates infallibly: the vendor parser's
    /// strings and maps (message, schema and chunk bodies are borrowed, not
    /// copied), this crate's copy of a metadata name, and for a chunk the
    /// `lz4` crate's decoder buffer. Zero for records that allocate nothing.
    pub heap: usize,
}
/// Allocator overhead allowed per string, and B-tree node share per map
/// entry, on top of the bytes themselves.
const PER_STRING: usize = 64;
const PER_ENTRY: usize = 192;
/// The `lz4` crate allocates a 32 KiB buffer for each decoder.
const LZ4_DECODER: usize = 32 << 10;
/// Return a conservative charge for strings, map nodes and definition objects,
/// and a bound on what parsing the record allocates.
pub(super) fn validate(op: u8, data: &[u8], limits: McapImportLimits) -> Result<Cost> {
    check(
        data.len() as u64,
        limits.record_bytes as u64,
        "record bytes",
    )?;
    let mut c = Cursor::new(data);
    let mut entries = 0;
    let mut extra = 0;
    // Strings the parser allocates outside maps, their total length, and any
    // other buffer it or this crate allocates for the record.
    let mut strings = 0;
    let mut text = 0;
    let mut buffers = 0;
    macro_rules! string {
        () => {{
            let len = c.string(limits)?;
            strings += 1;
            text += len;
            len
        }};
    }
    macro_rules! map {
        ($width:expr) => {{
            let (n, bytes) = c.map(limits, $width)?;
            text += bytes;
            n
        }};
    }
    match op {
        0x01 => {
            string!();
            string!();
        }
        0x02 => {
            c.take(20)?;
        }
        0x03 => {
            c.take(2)?;
            string!();
            string!();
            let n = c.u32()?;
            c.take(n)?;
        }
        0x04 => {
            c.take(4)?;
            string!();
            string!();
            entries = map!(None);
        }
        0x05 => {
            c.take(22)?;
            check(
                c.remaining() as u64,
                limits.message_bytes as u64,
                "message bytes",
            )?;
            c.take(c.remaining())?;
        }
        0x06 => {
            c.take(28)?;
            string!();
            let n = c.u64()?;
            check(n, limits.record_bytes as u64, "compressed chunk bytes")?;
            c.take(n as usize)?;
            buffers = LZ4_DECODER;
        }
        0x07 => {
            c.take(2)?;
            // Fixed 16-byte entries that are never used for traversal and are
            // kept only as their wire bytes: the record cap bounds them, not
            // the per-map entries cap, which would refuse valid dense chunks.
            let len = c.u32()?;
            if len % 16 != 0 {
                return Err(malformed("message index is not a whole number of entries"));
            }
            c.take(len)?;
        }
        0x08 => {
            c.take(32)?;
            entries = map!(Some(10));
            c.take(8)?;
            string!();
            c.take(16)?;
        }
        0x0b => {
            c.take(42)?;
            entries = map!(Some(10));
        }
        0x0c => {
            // The persistent metadata table also owns a copy of its name key.
            extra = string!();
            entries = map!(None);
            buffers = extra + PER_STRING;
        }
        0x0d => {
            c.take(16)?;
            string!();
        }
        0x0e => {
            c.take(17)?;
        }
        0x0f => {
            c.take(4)?;
        }
        _ => return Err(RecordError::UnsupportedMcapRecord(op)),
    }
    if c.remaining() != 0 {
        return Err(RecordError::UnsupportedMcap(
            "record extension fields are not supported",
        ));
    }
    Ok(Cost {
        charge: data.len() as u64 + extra as u64 + 512 + entries as u64 * 128,
        // A map entry of two strings is two allocations; an integer map
        // entry none, but the same allowance covers both.
        heap: text + strings * PER_STRING + entries * (PER_ENTRY + 2 * PER_STRING) + buffers,
    })
}
