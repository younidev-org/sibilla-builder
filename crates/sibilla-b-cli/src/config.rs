// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2026 younidev-org.

//! Strict TOML resolution; CLI presence, not Clap defaults, determines override precedence.
use crate::Build;
use anyhow::{Context, Result, bail};
use clap::{ArgMatches, Subcommand, parser::ValueSource};
use serde::Deserialize;
use serde_json::json;
use sibilla_b_output::publish::fingerprint;
use std::{
    collections::BTreeMap,
    path::{Component, Path, PathBuf},
};
/// Configuration utilities perform no extraction or worker dispatch.
#[derive(Subcommand)]
pub enum ConfigCommand {
    /// Write a commented template to a new file
    Init {
        #[arg(long,default_value="pdf",value_parser=["pdf"])]
        format: String,
        #[arg(long,default_value="dataset",value_parser=["dataset"])]
        command: String,
        #[arg(short = 'o', long)]
        output: PathBuf,
    },
    /// Resolve and validate settings without creating output artifacts
    Check { path: PathBuf },
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Input {
    paths: Option<Vec<PathBuf>>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Output {
    path: Option<PathBuf>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Runtime {
    workers: Option<u16>,
    quiet: Option<bool>,
    color: Option<String>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Split {
    percentages: Option<[u64; 3]>,
    seed: Option<u64>,
    group_column: Option<String>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Policy {
    conflict_policy: Option<String>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Columns {
    groups: Vec<String>,
    exclude: Vec<String>,
}
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Cleanup {
    drop_all_null: bool,
    drop_constant: bool,
}
impl Default for Cleanup {
    /// Config-first datasets remove all-null training columns unless explicitly disabled.
    fn default() -> Self {
        Self {
            drop_all_null: true,
            drop_constant: false,
        }
    }
}
/// Versioned config sections are shared only where semantics really match across commands.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigFile {
    config_version: u32,
    command: String,
    #[serde(default)]
    input: Input,
    #[serde(default)]
    output: Output,
    #[serde(default)]
    runtime: Runtime,
    split: Option<Split>,
    policy: Option<Policy>,
    columns: Option<Columns>,
    aliases: Option<BTreeMap<String, String>>,
    cleanup: Option<Cleanup>,
}
/// Parse the schema before resolving paths; reject unsupported commands and irrelevant sections.
pub fn load(path: &Path) -> Result<ConfigFile> {
    let c: ConfigFile = toml::from_str(
        &std::fs::read_to_string(path)
            .with_context(|| format!("read config {}", path.display()))?,
    )
    .context("invalid TOML configuration")?;
    if c.config_version != 1 {
        bail!(
            "unsupported config_version {}; expected 1",
            c.config_version
        );
    }
    if c.runtime
        .color
        .as_deref()
        .is_some_and(|v| !matches!(v, "always" | "auto" | "never"))
    {
        bail!("runtime.color must be always, auto, or never");
    }
    if c.command != "dataset" {
        bail!("dataset build requires command = dataset");
    }
    Ok(c)
}
/// Normalize paths lexically, without requiring output paths to exist or following symlinks.
fn absolute(path: &Path, base: &Path) -> PathBuf {
    let path = if path.is_absolute() {
        path.to_owned()
    } else {
        base.join(path)
    };
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c.as_os_str()),
        }
    }
    out
}
/// Identify only explicit flags; resolved defaults must never mask file settings.
fn explicit(matches: &ArgMatches, id: &str) -> bool {
    matches.try_get_raw(id).is_ok() && matches.value_source(id) == Some(ValueSource::CommandLine)
}
/// Resolve dataset paths, explicit CLI overrides and canonical projection policy.
pub fn resolve_build(mut a: Build, m: &ArgMatches) -> Result<Build> {
    let cwd = std::env::current_dir()?;
    if let Some(path) = &a.config {
        let c = load(path)?;
        if c.command != "dataset" {
            bail!("dataset build requires command = dataset");
        }
        let base = absolute(path, &cwd)
            .parent()
            .context("config directory")?
            .to_owned();
        if !explicit(m, "input") {
            a.input = c
                .input
                .paths
                .unwrap_or_default()
                .iter()
                .map(|p| absolute(p, &base))
                .collect();
        }
        if !explicit(m, "output") {
            a.output = c.output.path.map(|p| absolute(&p, &base));
        }
        if !explicit(m, "workers")
            && let Some(w) = c.runtime.workers
        {
            a.workers = w;
        }
        if let Some(split) = c.split {
            if !explicit(m, "split")
                && let Some(s) = split.percentages
            {
                a.split = format!("{}:{}:{}", s[0], s[1], s[2]);
            }
            if !explicit(m, "seed")
                && let Some(s) = split.seed
            {
                a.seed = s;
            }
            if !explicit(m, "group_column") {
                a.group_column = split.group_column;
            }
        }
        if !explicit(m, "conflict_policy")
            && let Some(policy) = c.policy
            && let Some(p) = policy.conflict_policy
        {
            a.conflict_policy = p;
        }
        if let Some(columns) = c.columns {
            a.projection.groups = columns.groups;
            a.projection.exclude = columns.exclude;
        }
        a.projection.aliases = c.aliases.unwrap_or_default();
        let cleanup = c.cleanup.unwrap_or_default();
        a.projection.drop_all_null = cleanup.drop_all_null;
        a.projection.drop_constant = cleanup.drop_constant;
    }
    if a.input.is_empty() {
        bail!("input.paths or -i is required");
    }
    for p in &mut a.input {
        *p = absolute(p, &cwd);
    }
    a.output = Some(absolute(
        a.output
            .as_deref()
            .context("output.path or -o is required")?,
        &cwd,
    ));
    if !(1..=256).contains(&a.workers) {
        bail!("workers must be 1..256");
    }
    let split: Vec<u64> = a
        .split
        .split(':')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    if split.len() != 3 || split.iter().any(|v| *v > 100) || split.iter().sum::<u64>() != 100 {
        bail!("split requires three percentages totaling 100");
    }
    if !matches!(a.conflict_policy.as_str(), "error" | "quarantine") {
        bail!("unknown conflict policy");
    }
    if a.temporal_column.is_some() {
        bail!("temporal mode requires timestamps not present in the current schema");
    }
    sibilla_b_dataset::projection::validate(&a.projection)?;
    let mut settings = serde_json::to_value(&a)?;
    let map = settings.as_object_mut().context("build options")?;
    map.remove("config");
    map.remove("snapshot");
    a.snapshot = Some(
        json!({"config_version":1,"command":"dataset","settings":settings,"run_hash":fingerprint(&settings)?}),
    );
    Ok(a)
}
/// Execute init/check without starting workers; template and path collisions are explicit errors.
pub fn command(command: ConfigCommand) -> Result<()> {
    match command {
        ConfigCommand::Init { output, .. } => {
            use std::io::Write;
            let text = { include_str!("../../../examples/config/dataset.toml") };
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)?;
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
        }
        ConfigCommand::Check { path } => {
            use clap::CommandFactory;
            let mut args = vec!["sibilla-b".into()];
            args.extend([
                "dataset".into(),
                "build".into(),
                "--config".into(),
                path.into_os_string(),
            ]);
            let m = crate::Cli::command().try_get_matches_from(args)?;
            use clap::FromArgMatches;
            let cli = crate::Cli::from_arg_matches(&m)?;
            match cli.command {
                crate::Command::Dataset {
                    command: crate::Dataset::Build(args),
                } => {
                    resolve_build(
                        *args,
                        m.subcommand_matches("dataset")
                            .unwrap()
                            .subcommand_matches("build")
                            .unwrap(),
                    )?;
                }
                _ => unreachable!(),
            };
            println!("Configuration is valid");
        }
    }
    Ok(())
}

/// Resolve global presentation before constructing UI, preserving explicit flags and NO_COLOR.
pub fn presentation(cli: &mut crate::Cli, m: &ArgMatches) -> Result<()> {
    let (path, command_matches) = match &cli.command {
        crate::Command::Dataset {
            command: crate::Dataset::Build(a),
        } => (
            a.config.as_ref(),
            m.subcommand_matches("dataset")
                .unwrap()
                .subcommand_matches("build")
                .unwrap(),
        ),
        _ => return Ok(()),
    };
    if let Some(path) = path {
        let c = load(path)?;
        if !explicit(command_matches, "quiet")
            && let Some(q) = c.runtime.quiet
        {
            cli.quiet = q;
        }
        if !explicit(command_matches, "color")
            && !explicit(command_matches, "no_color")
            && let Some(color) = c.runtime.color
        {
            cli.color = match color.as_str() {
                "always" => clap::ColorChoice::Always,
                "auto" => clap::ColorChoice::Auto,
                "never" => clap::ColorChoice::Never,
                _ => bail!("runtime.color must be always, auto, or never"),
            };
        }
    }
    if cli.no_quiet {
        cli.quiet = false;
    }
    if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
        && !explicit(command_matches, "color")
    {
        cli.no_color = true;
    }
    Ok(())
}
