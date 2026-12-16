//! Command-line parsing (the `clap` layer).
//!
//! This module only describes the command surface and produces a request model.
//! It performs no operation logic and no rendering.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

use crate::app::contract::{CppTarget, Language};
use crate::render::OutputFormat;

/// The `neuradix` command-line interface.
#[derive(Debug, Parser)]
#[command(
    name = "neuradix",
    version,
    about = "Neuradix Robotics Platform command-line interface",
    long_about = None,
)]
pub struct Cli {
    /// Output format for machine or human consumption.
    #[arg(long, short = 'o', value_enum, default_value_t = OutputFormat::Table, global = true)]
    pub output: OutputFormat,

    /// The command to run.
    #[command(subcommand)]
    pub command: Command,
}

/// Top-level commands implemented in this increment.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print version and build information.
    Version,

    /// Report development-environment diagnostics.
    Doctor,

    /// Work with Neuradix contracts.
    Contract {
        /// The contract subcommand.
        #[command(subcommand)]
        command: ContractCommand,
    },

    /// Work with recordings.
    Record {
        /// The record subcommand.
        #[command(subcommand)]
        command: RecordCommand,
    },

    /// Generate and verify compact-channel manifests and board tables.
    Channel {
        #[command(subcommand)]
        command: ChannelCommand,
    },

    /// Replay recordings.
    Replay {
        /// The replay subcommand.
        #[command(subcommand)]
        command: ReplayCommand,
    },

    /// Explain the causal lineage of a recorded command.
    Explain {
        /// The explain subcommand.
        #[command(subcommand)]
        command: ExplainCommand,
    },

    /// Work with deployment graphs.
    Graph {
        /// The graph subcommand.
        #[command(subcommand)]
        command: GraphCommand,
    },

    /// Headless inspection of a recording (the Studio read model).
    Studio {
        /// The studio subcommand.
        #[command(subcommand)]
        command: StudioCommand,
    },
}

/// Read bounds for a native (`.nrec`) recording, shared by every command that
/// loads one. They can only be lowered. MCAP input keeps its own import limits.
#[derive(Debug, Clone, Copy, Args)]
pub struct NativeLimitArgs {
    /// Lower the native (.nrec) container byte cap (default and maximum 256 MiB).
    /// MCAP input keeps its own import limits.
    #[arg(
        long = "max-input-bytes",
        default_value_t = neuradix_record::NativeReadLimits::DEFAULT_MAX_BYTES,
        value_parser = clap::value_parser!(u64)
            .range(1..=neuradix_record::NativeReadLimits::DEFAULT_MAX_BYTES)
    )]
    pub max_input_bytes: u64,

    /// Lower the native (.nrec) record-count cap (default and maximum 1048576).
    /// MCAP input keeps its own import limits.
    #[arg(
        long = "max-records",
        default_value_t = neuradix_record::NativeReadLimits::DEFAULT_MAX_RECORDS as u64,
        value_parser = clap::value_parser!(u64)
            .range(1..=neuradix_record::NativeReadLimits::DEFAULT_MAX_RECORDS as u64)
    )]
    pub max_records: u64,
}

/// `neuradix studio ...` subcommands.
#[derive(Debug, Subcommand)]
pub enum StudioCommand {
    /// Show a recording's timeline: per-domain spans and channel statistics.
    Timeline {
        /// The recording file (native `.nrec` or MCAP).
        file: PathBuf,

        /// Native read bounds.
        #[command(flatten)]
        limits: NativeLimitArgs,
    },

    /// Extract a plottable scalar series from the command-lineage channel.
    Series {
        /// The recording file (native `.nrec` or MCAP).
        file: PathBuf,

        /// The scalar field: `requested`, `applied` or `sensor`.
        #[arg(long)]
        field: String,

        /// The channel id to read (defaults to the command-lineage channel).
        #[arg(long)]
        channel: Option<u16>,

        /// Native read bounds.
        #[command(flatten)]
        limits: NativeLimitArgs,
    },
}

/// `neuradix graph ...` subcommands.
#[derive(Debug, Subcommand)]
pub enum GraphCommand {
    /// Validate a deployment manifest's topology and policy offline.
    Validate {
        /// The deployment manifest file to validate.
        file: PathBuf,

        /// A directory of authored contracts to resolve every wired contract
        /// reference against. When given, an unresolved reference fails
        /// validation and the resolved schema identities are reported.
        #[arg(long = "contracts")]
        contracts: Option<PathBuf>,
    },
}

/// `neuradix explain ...` subcommands.
#[derive(Debug, Subcommand)]
pub enum ExplainCommand {
    /// Explain the causal chain of the command nearest a given time.
    Command {
        /// The recording file containing command lineage.
        file: PathBuf,

        /// The time of interest, in nanoseconds since the domain epoch.
        #[arg(long)]
        at: i128,

        /// Native read bounds.
        #[command(flatten)]
        limits: NativeLimitArgs,
    },
}

/// `neuradix record ...` subcommands.
#[derive(Debug, Subcommand)]
pub enum RecordCommand {
    /// Show a recording's manifest, channels and replay digest (native or MCAP).
    Inspect {
        /// The recording file to inspect.
        file: PathBuf,

        /// Native read bounds.
        #[command(flatten)]
        limits: NativeLimitArgs,
    },

    /// Re-encode a recording as MCAP for external tooling (Foxglove, ROS 2).
    Export {
        /// The source recording (native `.nrec` or MCAP).
        file: PathBuf,

        /// The MCAP file to write.
        #[arg(long = "out")]
        out: PathBuf,

        /// Native read bounds.
        #[command(flatten)]
        limits: NativeLimitArgs,
    },

    /// Migrate legacy (c8aa467) declaration-order scalar payloads in a native
    /// recording to `neuradix.scalar-le.v2`, using explicit provenance.
    ///
    /// Native to native only. The source is never modified; the destination
    /// must not exist. Channels not named in the provenance stay opaque.
    Migrate {
        /// The source native recording (`.nrec`).
        file: PathBuf,

        /// The legacy provenance document (`neuradix.legacy-scalar-provenance.v1`).
        #[arg(long = "provenance")]
        provenance: PathBuf,

        /// The new native recording to create (must not exist). Named `--out`
        /// because the global `--output` selects the report format.
        #[arg(long = "out")]
        out: PathBuf,

        /// Lower the container byte cap (default and maximum 256 MiB).
        #[arg(
            long = "max-input-bytes",
            default_value_t = neuradix_record::NativeReadLimits::DEFAULT_MAX_BYTES,
            value_parser = clap::value_parser!(u64)
                .range(1..=neuradix_record::NativeReadLimits::DEFAULT_MAX_BYTES)
        )]
        max_input_bytes: u64,

        /// Lower the record-count cap (default and maximum 1048576).
        #[arg(
            long = "max-records",
            default_value_t = neuradix_record::NativeReadLimits::DEFAULT_MAX_RECORDS as u64,
            value_parser = clap::value_parser!(u64)
                .range(1..=neuradix_record::NativeReadLimits::DEFAULT_MAX_RECORDS as u64)
        )]
        max_records: u64,
    },
}

/// `neuradix replay ...` subcommands.
#[derive(Debug, Subcommand)]
pub enum ReplayCommand {
    /// Replay a recording and report its deterministic replay digest.
    Run {
        /// The recording file to replay.
        file: PathBuf,

        /// Fail with the determinism exit code if the replay digest differs.
        #[arg(long = "expect-digest")]
        expect_digest: Option<String>,

        /// Native read bounds.
        #[command(flatten)]
        limits: NativeLimitArgs,
    },
}

/// `neuradix contract ...` subcommands.
#[derive(Debug, Subcommand)]
pub enum ContractCommand {
    /// Validate a contract file, or every contract under a directory.
    Validate {
        /// A contract file or a directory to search recursively.
        path: PathBuf,
    },

    /// Show the parsed contents and schema identity of a contract.
    Inspect {
        /// The contract file to inspect.
        file: PathBuf,
    },

    /// Print the content-addressed schema identity of a contract.
    Hash {
        /// The contract file to hash.
        file: PathBuf,
    },

    /// Generate a typed representation of a contract.
    Generate {
        /// The contract file to generate from.
        file: PathBuf,

        /// The target language.
        #[arg(long, value_enum, default_value_t = Language::Rust)]
        language: Language,

        /// Numeric ABI profile for C++ only; defaults to portable compile-time checks.
        #[arg(long, value_enum)]
        cpp_target: Option<CppTarget>,

        /// The directory to write generated code into.
        ///
        /// Named `--out-dir` because the global `--output` selects the
        /// machine-readable result format (see RFC-0013).
        #[arg(long = "out-dir")]
        out_dir: PathBuf,
    },
}

/// `neuradix channel ...` subcommands (WP-A02 compact-channel tooling).
#[derive(Debug, Subcommand)]
pub enum ChannelCommand {
    /// Generate a deterministic channel manifest from a binding specification.
    Manifest {
        /// The binding specification (`ChannelBindings` YAML).
        bindings: PathBuf,

        /// The manifest file to create (must not exist). Named `--out`
        /// because the global `--output` selects the report format.
        #[arg(long = "out")]
        out: PathBuf,
    },

    /// Verify a manifest's self-consistency (format, rules and digest) and,
    /// with `--bindings`, exact agreement with the expected bindings and contracts.
    Verify {
        /// The manifest to verify.
        manifest: PathBuf,

        /// Binding specification the manifest must match exactly.
        #[arg(long = "bindings")]
        bindings: Option<PathBuf>,
    },

    /// Emit the Rust board-table source (`MANIFEST_DIGEST`, `CHANNELS`).
    Table {
        /// The binding specification (`ChannelBindings` YAML).
        bindings: PathBuf,

        /// The Rust source file to create (must not exist).
        #[arg(long = "out")]
        out: PathBuf,
    },
}
