//! Embedded contract code generation (Embedded Profile WP1).
//!
//! Additional target projections over the same validated
//! [`neuradix_contracts::Contract`] the host Rust generator uses, so an MCU and
//! the host agree on the wire:
//!
//! - [`generate_nostd_rust`] — a `no_std` Rust payload struct with fixed
//!   little-endian `encode`/`decode`.
//! - [`generate_cpp`] — the equivalent Arduino/C++ header.
//! - [`golden_vectors`] — deterministic value → byte vectors, the cross-language
//!   conformance anchor: host Rust, `no_std` Rust and C++ must all reproduce
//!   them byte-for-byte. [`cpp_conformance_main`] emits a self-checking C++
//!   program against them.
//! - [`DeviceVectorSet`] — hand-written, independent device vectors. A
//!   generated harness reports `NRXV1` transcript lines from a host or board,
//!   and [`check_transcript`] compares them with the set on the host.
//!
//! The wire has a versioned, canonical name-sorted layout, separate from the
//! semantic schema identity. Decoders require the sender's full wire identity;
//! see [`WireLayout`] for the binding rules. Variable-length fields are rejected.

pub mod channel_table;
pub mod cpp_gen;
pub mod device_vectors;
pub mod error;
pub mod golden;
pub mod layout;
pub mod names;
pub mod rust_gen;
pub mod wire;

pub use channel_table::generate_channel_table;
pub use cpp_gen::{
    CppTarget, GeneratedCpp, cpp_conformance_main, generate_cpp, generate_cpp_for_target,
};
pub use device_vectors::{
    DeviceVectorError, DeviceVectorReport, DeviceVectorSet, Execution, Verdict, check_transcript,
    cpp_device_harness, rust_device_harness,
};
pub use error::CodegenError;
pub use golden::{GoldenField, GoldenSet, GoldenVector, golden_vectors};
pub use layout::{CODEC_ID, WireField, WireLayout};
pub use rust_gen::{GENERATOR_VERSION, GeneratedRust, generate_nostd_rust};
pub use wire::{ScalarValue, field_size};
