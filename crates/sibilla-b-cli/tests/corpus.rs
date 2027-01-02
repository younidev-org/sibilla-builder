// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2026 younidev-org.

use std::{fs, process::Command};

#[test]
fn assemble_offline_from_sibilla_e_base() {
    let dir = tempfile::tempdir().unwrap();
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let base = dir.path().join("base");
    fs::create_dir(&base).unwrap();
    for entry in fs::read_dir(fixtures.join("base")).unwrap() {
        let entry = entry.unwrap();
        let target = base.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            fs::create_dir(&target).unwrap();
            for file in fs::read_dir(entry.path()).unwrap() {
                let file = file.unwrap();
                fs::copy(file.path(), target.join(file.file_name())).unwrap();
            }
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
    let assemble = |output: &str| {
        Command::new(env!("CARGO_BIN_EXE_sibilla-b"))
            .current_dir(dir.path())
            .env("PATH", "")
            .args(["dataset", "assemble", "--base", "base", "--assignments"])
            .arg(fixtures.join("assignments.jsonl"))
            .args(["-o", output])
            .output()
            .unwrap()
    };
    let result = assemble("dataset");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(
        &fs::read(dir.path().join("dataset/dataset_metadata.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        metadata["split_counts"],
        serde_json::json!({"train":1,"validation":1,"test":1})
    );
    assert!(!String::from_utf8_lossy(&result.stderr).contains("warning:"));
    let assignments = fs::read_to_string(fixtures.join("assignments.jsonl")).unwrap();
    fs::write(
        dir.path().join("one-split.jsonl"),
        assignments.lines().next().unwrap(),
    )
    .unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_sibilla-b"))
        .current_dir(dir.path())
        .args([
            "dataset",
            "assemble",
            "--base",
            "base",
            "--assignments",
            "one-split.jsonl",
            "-o",
            "one-split",
        ])
        .output()
        .unwrap();
    assert!(result.status.success());
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("warning: validation split is empty"));
    assert!(stderr.contains("warning: test split is empty"));
    fs::write(base.join("masks/pdf.parquet"), b"modified").unwrap();
    let failure = assemble("invalid");
    assert!(!failure.status.success());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("checksum mismatch"));
    assert!(!dir.path().join("invalid").exists());
}
