// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2026 younidev-org.

mod config;
mod inspect;
mod mixed;
mod ui;
use anyhow::{Context, Result, bail};
use clap::{Args, ColorChoice, CommandFactory, FromArgMatches, Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[derive(Parser)]
#[command(
    name = "sibilla-b",
    version,
    about = "Build reproducible datasets from Sibilla E feature packages",
    arg_required_else_help = true,
    after_help = "Examples:  sibilla-b inspect base --json\n  sibilla-b dataset assemble --base base --assignments splits.jsonl -o dataset"
)]
struct Cli {
    /// Color output: enabled by default; auto detects terminals
    #[arg(long, global = true, value_enum, default_value = "always")]
    color: ColorChoice,
    /// Disable ANSI colors in help, errors and progress output
    #[arg(long, global = true, conflicts_with = "color")]
    no_color: bool,
    /// Hide progress and status messages
    #[arg(short = 'q', long, global = true)]
    quiet: bool,
    /// Show progress even when the config enables quiet mode
    #[arg(long, global = true, conflicts_with = "quiet")]
    no_quiet: bool,
    #[command(subcommand)]
    command: Command,
}
// Parsed once; owned variants keep the Clap interface simpler than boxed argument plumbing.
#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
enum Command {
    /// Inspect a corpus base package or a PDF extraction table
    Inspect {
        /// Base package directory or PDF extraction table
        input: PathBuf,
        /// Print a machine-readable summary
        #[arg(long)]
        json: bool,
        /// Show the columns and their identifiers
        #[arg(long)]
        columns: bool,
    },
    /// List the format registry or print the typed schema of a feature view
    Schema(mixed::SchemaArgs),
    /// Generate or validate TOML for standalone table commands
    Config {
        #[command(subcommand)]
        command: config::ConfigCommand,
    },
    /// Assemble labeled datasets with deduplication and reproducible splits
    Dataset {
        #[command(subcommand)]
        command: Dataset,
    },
}
#[derive(Subcommand)]
enum Dataset {
    /// Validate a corpus base and publish reproducible split memberships
    Assemble(mixed::AssembleArgs),
    /// Build a dataset from standalone PDF extraction tables
    Build(Box<Build>),
}
#[derive(Args, Serialize, Deserialize)]
struct Build {
    /// Read dataset settings from a versioned TOML config
    #[arg(long)]
    config: Option<PathBuf>,
    #[arg(skip)]
    projection: sibilla_b_dataset::projection::ProjectionOptions,
    #[arg(skip)]
    snapshot: Option<serde_json::Value>,
    /// Output writer limit (1–256); manifest and features use at most two writers
    #[arg(short='j',long,default_value_t=default_workers() as u16,value_parser=clap::value_parser!(u16).range(1..=256))]
    workers: u16,
    /// Feature table; repeat -i to merge multiple tables
    #[arg(short = 'i', long, required_unless_present = "config")]
    input: Vec<PathBuf>,
    /// New dataset directory; existing paths are refused
    #[arg(short = 'o', long)]
    output: Option<PathBuf>,
    /// Train:validation:test percentages, totaling 100
    #[arg(long, default_value = "70:15:15")]
    split: String,
    /// Seed for reproducible group allocation
    #[arg(long, default_value_t = 42)]
    seed: u64,
    /// Keep related samples from this metadata column in the same partition
    #[arg(long)]
    group_column: Option<String>,
    /// Reserved: first-seen timestamps are not available in this schema
    #[arg(long)]
    temporal_column: Option<String>,
    /// Handle contradictory labels for identical sample hashes
    #[arg(long, default_value = "error",value_parser=["error","quarantine"])]
    conflict_policy: String,
}
/// Choose a CPU-aware worker count capped at 32 dataset workers.
fn default_workers() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(32)
}
/// Parse CLI options, initialize presentation and report command failures with an exit code.
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let color = ui::color_choice(&args);
    let styles = clap::builder::Styles::styled()
        .header(clap::builder::styling::AnsiColor::Cyan.on_default().bold())
        .usage(clap::builder::styling::AnsiColor::Cyan.on_default().bold())
        .literal(clap::builder::styling::AnsiColor::Green.on_default().bold());
    let matches = Cli::command()
        .color(color)
        .styles(styles)
        .get_matches_from(args);
    let mut cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    if let Err(error) = config::presentation(&mut cli, &matches) {
        eprintln!("error: {error:#}");
        return std::process::ExitCode::FAILURE;
    }
    let color = if cli.no_color {
        ColorChoice::Never
    } else if cli.color == ColorChoice::Always {
        color
    } else {
        cli.color
    };
    let ui = ui::Ui::new(color, cli.quiet);
    match run(cli, &ui, &matches) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "{} {error:#}",
                console::style("error:").red().bold().for_stderr()
            );
            std::process::ExitCode::FAILURE
        }
    }
}
/// Dispatch the selected CLI command without contaminating machine-readable stdout.
fn run(cli: Cli, ui: &ui::Ui, matches: &clap::ArgMatches) -> Result<()> {
    match cli.command {
        Command::Inspect {
            input,
            json,
            columns,
        } => inspect::run(&input, json, columns)?,
        Command::Schema(args) => mixed::schema(args)?,
        Command::Config { command } => config::command(command)?,
        Command::Dataset {
            command: Dataset::Build(args),
        } => {
            let mut args = config::resolve_build(
                *args,
                matches
                    .subcommand_matches("dataset")
                    .and_then(|m| m.subcommand_matches("build"))
                    .context("build arguments")?,
            )?;
            if let Some(snapshot) = args.snapshot.as_mut() {
                snapshot["settings"]["presentation"] =
                    serde_json::json!({"quiet":ui.quiet,"color_enabled":ui.color});
                snapshot["run_hash"] = serde_json::Value::from(
                    sibilla_b_output::publish::fingerprint(&snapshot["settings"])?,
                );
            }
            let output = args.output.as_ref().context("output is required")?;
            if args.temporal_column.is_some() {
                bail!("temporal mode requires timestamps not present in the current schema");
            }
            let split: Vec<u64> = args
                .split
                .split(':')
                .map(str::parse)
                .collect::<std::result::Result<_, _>>()?;
            let split: [u64; 3] = split
                .try_into()
                .map_err(|_| anyhow::anyhow!("split requires TRAIN:VAL:TEST"))?;
            if !matches!(args.conflict_policy.as_str(), "error" | "quarantine") {
                bail!("invalid conflict policy");
            }
            let progress = ui.progress("Building dataset", None);
            sibilla_b_dataset::build_configured(
                &args.input,
                output,
                split,
                args.seed,
                args.group_column.as_deref(),
                args.conflict_policy == "quarantine",
                args.workers as usize,
                &args.projection,
                args.snapshot.as_ref(),
            )?;
            progress.finish_and_clear();
            ui.success(&format!("Dataset saved to {}", output.display()));
        }
        Command::Dataset {
            command: Dataset::Assemble(args),
        } => mixed::assemble(args, ui)?,
    }
    Ok(())
}
