//! Regular-file import workload for externally measured Linux peak RSS.
//!
//! `stream` and `archive` print one `RESULT` JSON line with the message count,
//! per-channel counts and the SHA-256 message digest that `generate.py`
//! computes independently (`<HIQQQ>` fields, then the data, in file order).
//! `stream` and `archive` print a refusal's error and exit non-zero;
//! `bounded-reject` and `decoded-reject` assert the expected error, print it
//! and exit 0.
use neuradix_record::{McapArchive, McapEventKind, McapImportLimits, import_mcap};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

struct Tally {
    hash: Sha256,
    messages: u64,
    channels: BTreeMap<u16, u64>,
}
impl Tally {
    fn new() -> Self {
        Self {
            hash: Sha256::new(),
            messages: 0,
            channels: BTreeMap::new(),
        }
    }
    fn add(&mut self, channel: u16, sequence: u32, log: u64, publish: u64, data: &[u8]) {
        self.hash.update(channel.to_le_bytes());
        self.hash.update(sequence.to_le_bytes());
        self.hash.update(log.to_le_bytes());
        self.hash.update(publish.to_le_bytes());
        self.hash.update((data.len() as u64).to_le_bytes());
        self.hash.update(data);
        self.messages += 1;
        *self.channels.entry(channel).or_default() += 1;
    }
    fn print(self, mode: &str, stats: &neuradix_record::McapImportStats) {
        let digest: String = self
            .hash
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let channels: Vec<String> = self
            .channels
            .iter()
            .map(|(id, n)| format!("\"{id}\":{n}"))
            .collect();
        println!(
            "RESULT {{\"mode\":\"{mode}\",\"messages\":{},\"channels\":{{{}}},\"digest\":\"{digest}\",\"input_bytes\":{},\"chunks\":{},\"decoded_bytes\":{},\"largest_chunk_bytes\":{},\"state_bytes\":{}}}",
            self.messages,
            channels.join(","),
            stats.input_bytes,
            stats.chunks,
            stats.decoded_bytes,
            stats.largest_chunk_bytes,
            stats.state_bytes,
        );
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let input = std::fs::File::open(&args[2])?;
    let limits = McapImportLimits::default()
        .with_input_bytes(256 << 20)?
        .with_record_bytes(2 << 20)?
        .with_chunk_bytes(2 << 20)?
        .with_decoded_bytes(256 << 20)?
        .with_message_bytes(64 << 10)?
        .with_messages(1_000_000)?
        .with_state_bytes(1 << 20)?
        .with_retained_bytes(256 << 20)?;
    match args[1].as_str() {
        "stream" => {
            let mut tally = Tally::new();
            let summary = import_mcap(input, limits, |event| {
                if let McapEventKind::Message(m) = event.kind {
                    tally.add(m.channel_id, m.sequence, m.log_time, m.publish_time, m.data);
                }
                Ok(())
            })?;
            println!("stream {:?}", summary.stats());
            tally.print("stream", summary.stats());
        }
        "bounded-reject" => {
            let error = McapArchive::from_reader(input, limits.with_retained_bytes(8 << 20)?)
                .expect_err("materialization must reject at its budget");
            assert!(matches!(
                error,
                neuradix_record::RecordError::ImportLimit {
                    kind: "retained bytes",
                    ..
                }
            ));
            println!("bounded-reject: {error}");
        }
        "decoded-reject" => {
            let error = import_mcap(input, limits.with_decoded_bytes(8 << 20)?, |_| Ok(()))
                .expect_err("streaming must reject at its decoded budget");
            assert!(matches!(
                error,
                neuradix_record::RecordError::ImportLimit {
                    kind: "decoded bytes",
                    ..
                }
            ));
            println!("decoded-reject: {error}");
        }
        "archive" => {
            let archive = McapArchive::from_reader(input, limits)?;
            println!(
                "archive {:?}, retained={}",
                archive.summary().stats(),
                archive.retained_bytes()
            );
            let mut tally = Tally::new();
            for m in archive.messages() {
                tally.add(
                    m.channel_id,
                    m.sequence,
                    m.log_time,
                    m.publish_time,
                    &m.data,
                );
            }
            tally.print("archive", archive.summary().stats());
        }
        other => return Err(format!("unknown mode {other}").into()),
    }
    Ok(())
}
