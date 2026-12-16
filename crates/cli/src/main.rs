//! The `neuradix` binary entry point.
//!
//! Flow: parse (clap) -> dispatch to an application service -> wrap the result
//! in a versioned envelope -> render in the selected format -> exit with the
//! mapped code. Each stage lives in its own module so operation logic, parsing
//! and rendering stay separate.
#![forbid(unsafe_code)]

mod app;
mod cli;
mod envelope;
mod exit;
mod render;

use clap::Parser;

use app::{AppError, Outcome};
use cli::{
    ChannelCommand, Cli, Command, ContractCommand, ExplainCommand, GraphCommand, NativeLimitArgs,
    RecordCommand, ReplayCommand, StudioCommand,
};
use envelope::CommandResult;
use exit::ExitCode;

fn main() {
    // `Cli::parse()` handles `--help`/`--version` (exit 0) and invalid usage
    // (exit 2) itself, matching the documented exit-code contract.
    let cli = Cli::parse();
    let format = cli.output;

    let (command_name, result) = dispatch(cli.command);

    let (envelope, code) = match result {
        Ok(Outcome { data, warnings }) => (
            CommandResult::success(&command_name, data).with_warnings(warnings),
            ExitCode::Success,
        ),
        Err(AppError { exit, errors, data }) => {
            let mut envelope = CommandResult::failure(&command_name, errors);
            envelope.data = data;
            (envelope, exit)
        }
    };

    println!("{}", render::render(&envelope, format));
    std::process::exit(code.code());
}

/// The native read bounds a recording command was given. The flags' ranges
/// already keep both values valid; a failure here is reported as invalid use.
fn native_limits(args: NativeLimitArgs) -> Result<neuradix_record::NativeReadLimits, AppError> {
    neuradix_record::NativeReadLimits::new(args.max_input_bytes, args.max_records as usize)
        .map_err(|e| AppError::message(ExitCode::InvalidUse, e.to_string()))
}

/// Route a parsed command to its application service, returning the dotted
/// command name and its result.
fn dispatch(command: Command) -> (String, Result<Outcome, AppError>) {
    match command {
        Command::Version => ("version".to_owned(), app::version::run()),
        Command::Doctor => ("doctor".to_owned(), app::doctor::run()),
        Command::Contract { command } => match command {
            ContractCommand::Validate { path } => (
                "contract.validate".to_owned(),
                app::contract::validate(&path),
            ),
            ContractCommand::Inspect { file } => {
                ("contract.inspect".to_owned(), app::contract::inspect(&file))
            }
            ContractCommand::Hash { file } => {
                ("contract.hash".to_owned(), app::contract::hash(&file))
            }
            ContractCommand::Generate {
                file,
                language,
                out_dir,
                cpp_target,
            } => (
                "contract.generate".to_owned(),
                app::contract::generate(&file, language, &out_dir, cpp_target),
            ),
        },
        Command::Record { command } => match command {
            RecordCommand::Inspect { file, limits } => (
                "record.inspect".to_owned(),
                native_limits(limits).and_then(|limits| app::record::inspect(&file, limits)),
            ),
            RecordCommand::Export { file, out, limits } => (
                "record.export".to_owned(),
                native_limits(limits).and_then(|limits| app::record::export(&file, &out, limits)),
            ),
            RecordCommand::Migrate {
                file,
                provenance,
                out,
                max_input_bytes,
                max_records,
            } => (
                "record.migrate".to_owned(),
                neuradix_record::NativeReadLimits::new(max_input_bytes, max_records as usize)
                    .map_err(|e| app::AppError::message(exit::ExitCode::InvalidUse, e.to_string()))
                    .and_then(|limits| app::migrate::migrate(&file, &provenance, &out, limits)),
            ),
        },
        Command::Channel { command } => match command {
            ChannelCommand::Manifest { bindings, out } => (
                "channel.manifest".to_owned(),
                app::channel::manifest(&bindings, &out),
            ),
            ChannelCommand::Verify { manifest, bindings } => (
                "channel.verify".to_owned(),
                app::channel::verify(&manifest, bindings.as_deref()),
            ),
            ChannelCommand::Table { bindings, out } => (
                "channel.table".to_owned(),
                app::channel::table(&bindings, &out),
            ),
        },
        Command::Replay { command } => match command {
            ReplayCommand::Run {
                file,
                expect_digest,
                limits,
            } => (
                "replay.run".to_owned(),
                native_limits(limits).and_then(|limits| {
                    app::record::replay_run(&file, expect_digest.as_deref(), limits)
                }),
            ),
        },
        Command::Explain { command } => match command {
            ExplainCommand::Command { file, at, limits } => (
                "explain.command".to_owned(),
                native_limits(limits).and_then(|limits| app::explain::command(&file, at, limits)),
            ),
        },
        Command::Graph { command } => match command {
            GraphCommand::Validate { file, contracts } => (
                "graph.validate".to_owned(),
                app::graph::validate(&file, contracts.as_deref()),
            ),
        },
        Command::Studio { command } => match command {
            StudioCommand::Timeline { file, limits } => (
                "studio.timeline".to_owned(),
                native_limits(limits).and_then(|limits| app::studio::timeline(&file, limits)),
            ),
            StudioCommand::Series {
                file,
                field,
                channel,
                limits,
            } => (
                "studio.series".to_owned(),
                native_limits(limits)
                    .and_then(|limits| app::studio::series(&file, &field, channel, limits)),
            ),
        },
    }
}
