//! Decode exactly one validated LZ4 frame into a pre-sized bounded output.
//! The output buffer is reserved fallibly and liblz4's own refused allocations
//! are mapped to the same error, so running out of memory in either is an
//! explicit refusal. The `lz4` crate's 32 KiB decoder buffer is allocated
//! infallibly, once per chunk; it is admitted with the chunk record, before
//! the record is parsed.
use super::preflight::Cursor;
use super::{malformed, out_of_memory};
use crate::{RecordError, Result};
use std::io::Read;

pub(super) fn decode(data: &[u8], expected: usize) -> Result<Vec<u8>> {
    // Validate frame boundaries before library decoding. No dictionaries,
    // skippable/concatenated frames, trailing bytes or oversized blocks.
    let mut c = Cursor::new(data);
    if c.take(4)? != [0x04, 0x22, 0x4d, 0x18] {
        return Err(RecordError::UnsupportedMcap(
            "LZ4 requires one standard frame",
        ));
    }
    let flags = c.take(1)?[0];
    let bd = c.take(1)?[0];
    if flags >> 6 != 1 || flags & 0x03 != 0 || bd & 0x8f != 0 {
        return Err(RecordError::UnsupportedMcap(
            "LZ4 version, reserved bits or dictionary",
        ));
    }
    let block_max = match (bd >> 4) & 7 {
        4 => 64 << 10,
        5 => 256 << 10,
        6 => 1 << 20,
        7 => 4 << 20,
        _ => return Err(malformed("invalid LZ4 block maximum")),
    };
    if flags & 0x08 != 0 && c.u64()? != expected as u64 {
        return Err(malformed("LZ4 content size disagrees with MCAP chunk"));
    }
    c.take(1)?; // Header checksum is checked by the maintained decoder.
    // An upper bound on what the blocks can decode to: an uncompressed block
    // is exactly its length, a compressed one at most the block maximum. A
    // chunk that advertises more is refused before its output is reserved.
    let mut bound = 0u64;
    loop {
        let word = c.u32()?;
        if word == 0 {
            break;
        }
        let len = word & 0x7fff_ffff;
        if len == 0 || len > block_max {
            return Err(malformed("invalid LZ4 block length"));
        }
        bound += if word & 0x8000_0000 != 0 {
            len
        } else {
            block_max
        } as u64;
        c.take(len)?;
        if flags & 0x10 != 0 {
            c.take(4)?;
        }
    }
    if flags & 0x04 != 0 {
        c.take(4)?;
    }
    if c.remaining() != 0 {
        return Err(malformed("trailing LZ4 data"));
    }
    if expected as u64 > bound {
        return Err(malformed(
            "LZ4 blocks cannot hold the advertised chunk size",
        ));
    }
    let mut decoder = lz4::Decoder::new(data).map_err(lz4)?;
    // The decoded chunk is bounded by the chunk cap; a refused allocation is
    // an explicit error rather than an abort.
    let mut out = Vec::new();
    out.try_reserve_exact(expected)
        .map_err(|_| out_of_memory())?;
    out.resize(expected, 0);
    decoder.read_exact(&mut out).map_err(|error| {
        if error.kind() == std::io::ErrorKind::UnexpectedEof {
            malformed("decoded chunk shorter than advertised")
        } else {
            lz4(error)
        }
    })?;
    if decoder.read(&mut [0u8; 1]).map_err(lz4)? != 0 {
        return Err(malformed("decoded chunk exceeds advertised size"));
    }
    let (_, finished) = decoder.finish();
    finished.map_err(lz4)?;
    Ok(out)
}

/// liblz4 reports a refused allocation of its own as an `Other` error named
/// `ERROR_allocation_failed`. Report it as the same explicit refusal as a
/// refused Rust reservation, so the outcome does not depend on which
/// allocator ran out first.
fn lz4(error: std::io::Error) -> RecordError {
    if error.to_string().contains("ERROR_allocation_failed") {
        out_of_memory()
    } else {
        error.into()
    }
}

#[cfg(test)]
mod tests {
    use super::lz4;
    use crate::RecordError;
    use std::io::{Error, ErrorKind};

    #[test]
    fn liblz4_allocation_failure_is_out_of_memory() {
        // The message liblz4 1.10 gives through the lz4 crate's `LZ4Error`.
        let refused = Error::other("LZ4 error: ERROR_allocation_failed");
        assert!(matches!(lz4(refused), RecordError::Io(e) if e.kind() == ErrorKind::OutOfMemory));
        let corrupt = Error::other("LZ4 error: ERROR_contentChecksum_invalid");
        assert!(matches!(lz4(corrupt), RecordError::Io(e) if e.kind() == ErrorKind::Other));
    }
}
