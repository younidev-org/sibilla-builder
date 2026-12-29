// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2026 younidev-org.

use anyhow::{Context, Result, ensure};
const MIB: u64 = 1024 * 1024;
use clap::Args;
use serde_json::json;
use sibilla_b_output::{
    mixed::{View, profile},
    registry,
};
use sibilla_b_schema::{
    Limits, StreamMode,
    mixed::{COMMON_SCHEMA, CONTRACT, FormatId, REGISTRY},
};
use std::path::PathBuf;
fn corpus_format(value: &str) -> std::result::Result<FormatId, String> {
    FormatId::from_id(value)
        .filter(|format| FormatId::CORPUS.contains(format))
        .ok_or_else(|| format!("unsupported corpus format: {value}"))
}

#[derive(Args)]
pub struct SchemaArgs {
    /// Format ID or common; omit to list all registered formats
    #[arg(short, long)]
    format: Option<String>,
    #[command(flatten)]
    policy: Policy,
}

#[derive(Args)]
struct Policy {
    /// Maximum input size per file
    #[arg(long, default_value_t = 64, value_parser = clap::value_parser!(u64).range(1..=256))]
    max_size_mb: u64,
    /// Per-file wall timeout in seconds
    #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u64).range(1..=3600))]
    timeout_seconds: u64,
    /// Decoded-byte budget per supported stage
    #[arg(long, default_value_t = 128, value_parser = clap::value_parser!(u64).range(1..=256))]
    max_decompressed_mb: u64,
    /// Structural observations or bounded optional decoding
    #[arg(long, default_value = "structural", value_parser = ["structural", "decoded"])]
    stream_mode: String,
    /// Enable the optional PDF JPEG decoding stage in decoded mode
    #[arg(long)]
    decode_images: bool,
}

impl Policy {
    /// Convert CLI budgets and decoding settings into a worker extraction profile.
    fn limits(&self) -> Result<Limits> {
        let decoded = self.stream_mode == "decoded";
        ensure!(
            decoded || !self.decode_images,
            "--decode-images requires --stream-mode decoded"
        );
        Ok(Limits {
            max_size_bytes: self.max_size_mb * MIB,
            max_decompressed_bytes: self.max_decompressed_mb * MIB,
            timeout_seconds: self.timeout_seconds,
            stream_mode: if decoded {
                StreamMode::Decoded
            } else {
                StreamMode::Structural
            },
            decode_images: self.decode_images,
        })
    }
}

#[derive(Args)]
pub struct AssembleArgs {
    /// Base package produced by extract corpus
    #[arg(short, long)]
    base: PathBuf,
    /// Frozen JSONL assignments with sample_id, split and optional component_id
    #[arg(
        long,
        required_unless_present = "validation_year",
        conflicts_with = "validation_year"
    )]
    assignments: Option<PathBuf>,
    /// Start year for validation when deriving chronological splits
    #[arg(long, requires = "test_year")]
    validation_year: Option<u16>,
    /// Start year for the test split when deriving chronological splits
    #[arg(long, requires = "validation_year")]
    test_year: Option<u16>,
    /// New output directory
    #[arg(short, long)]
    output: PathBuf,
}

/// Publish frozen or year-based splits for a validated base package.
pub fn assemble(args: AssembleArgs, ui: &crate::ui::Ui) -> Result<()> {
    let progress = ui.progress("Validating base package and split assignments", None);
    if let Some(assignments) = args.assignments {
        sibilla_b_dataset::mixed::assemble(&args.base, &assignments, &args.output)?;
    } else {
        sibilla_b_dataset::mixed::assemble_chronological(
            &args.base,
            args.validation_year.context("validation year required")?,
            args.test_year.context("test year required")?,
            &args.output,
        )?;
    }
    progress.finish_and_clear();
    ui.success(&format!(
        "Split memberships published to {}",
        args.output.display()
    ));
    Ok(())
}

/// Print the format registry or the columns for the selected feature profile.
pub fn schema(args: SchemaArgs) -> Result<()> {
    let limits = args.policy.limits()?;
    let document = if let Some(name) = args.format {
        let format = if name == "common" {
            None
        } else {
            Some(corpus_format(&name).map_err(anyhow::Error::msg)?)
        };
        let route = format.filter(|format| format.adapter().is_some());
        let view = View::new(route, limits, &registry::registry()?);
        json!({"contract": CONTRACT, "requested_format": name, "view_id": view.name(),
            "common_schema_id": COMMON_SCHEMA, "feature_schema_id": view.schema_id(),
            "profile": profile(limits, env!("CARGO_PKG_VERSION")),
            "columns": view.metadata(0).columns})
    } else {
        let formats: Vec<_> = FormatId::CORPUS.iter().map(|format|
            json!({"format_id": format, "family": format.family(), "feature_schema_id": format.schema(),
                "view_id": if format.adapter().is_some() { format.id() } else { "common" }})
        ).collect();
        json!({"contract": CONTRACT, "format_registry": REGISTRY, "corpus_formats": FormatId::CORPUS, "formats": formats})
    };
    serde_json::to_writer_pretty(std::io::stdout().lock(), &document)?;
    println!();
    Ok(())
}
