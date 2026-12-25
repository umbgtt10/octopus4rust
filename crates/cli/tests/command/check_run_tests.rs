// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::command::check_run::CheckRun;
use octopus4rust_cli::command::invocation::Invocation;
use octopus4rust_cli::failures::run_failure::RunFailure;
use octopus4rust_cli::workspace::metadata_source::MetadataSource;
use octopus4rust_cli::workspace::source_tree::SourceTree;
use octopus4rust_cli::workspace::workspace_reader::WorkspaceReader;
use serde_json::json;
use std::path::Path;
use std::path::PathBuf;

struct FixedMetadata {
    answer: Result<String, RunFailure>,
}

impl MetadataSource for FixedMetadata {
    fn metadata(&self, _manifest: &Path) -> Result<String, RunFailure> {
        self.answer.clone()
    }
}

fn invocation(json: bool) -> Invocation {
    Invocation {
        manifest: PathBuf::from("/w/Cargo.toml"),
        json,
    }
}

fn metadata() -> Result<String, RunFailure> {
    Ok(json!({
        "workspace_root": "/w",
        "packages": [{
            "name": "one",
            "manifest_path": "/w/Cargo.toml",
            "targets": [{ "kind": ["lib"], "src_path": "/w/src/lib.rs" }]
        }]
    })
    .to_string())
}

struct OneFile;

impl SourceTree for OneFile {
    fn files(&self, _folder: &Path) -> Result<Vec<String>, RunFailure> {
        Ok(vec![String::from("lib.rs")])
    }

    fn read(&self, _file: &Path) -> Result<String, RunFailure> {
        Ok(String::from(
            "pub trait Store { fn put(&mut self); }\npub struct Hub { store: Box<dyn Store> }\nimpl Hub { pub fn step(&mut self) { self.store.put(); } }",
        ))
    }
}

fn run(answer: Result<String, RunFailure>) -> CheckRun {
    CheckRun::new(WorkspaceReader::new(
        Box::new(FixedMetadata { answer }),
        Box::new(OneFile),
    ))
}

#[test]
fn check_of_a_workspace_prints_its_bodies_as_text_and_passes() {
    // Arrange
    let run = run(metadata());

    // Act
    let outcome = run.check(&invocation(false));

    // Assert
    assert_eq!(outcome.code, 0);
    assert!(outcome.text.starts_with("src/lib.rs:2  Hub\n"));
}

#[test]
fn check_that_cannot_read_the_workspace_fails_saying_why() {
    // Arrange
    let run = run(Err(RunFailure::Metadata {
        reason: String::from("no manifest"),
    }));

    // Act
    let outcome = run.check(&invocation(false));

    // Assert
    assert_eq!(outcome.code, 1);
    assert_eq!(
        outcome.text,
        "octopus4rust: cargo metadata failed: no manifest\n"
    );
}

#[test]
fn check_with_json_prints_its_bodies_as_json() {
    // Arrange
    let run = run(metadata());

    // Act
    let outcome = run.check(&invocation(true));

    // Assert
    assert_eq!(outcome.code, 0);
    assert!(outcome.text.starts_with('{'));
}
