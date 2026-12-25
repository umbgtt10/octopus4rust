// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::body_edit::BodyEdit;
use octopus4rust::edits::edit::Edit;
use octopus4rust_cli::command::what_if_run::WhatIfRun;
use octopus4rust_cli::failures::run_failure::RunFailure;
use octopus4rust_cli::workspace::metadata_source::MetadataSource;
use octopus4rust_cli::workspace::settings_store::SettingsStore;
use octopus4rust_cli::workspace::source_tree::SourceTree;
use octopus4rust_cli::workspace::workspace_reader::WorkspaceReader;
use serde_json::Value;
use serde_json::from_str;
use serde_json::json;
use std::cell::RefCell;
use std::path::Path;
use std::path::PathBuf;
use std::rc::Rc;

const CONFIG: &str = "/w/octopus4rust.toml";
const CROSSING: &str = "pub trait Store { fn put(&mut self); }\npub trait Log { fn add(&mut self); }\npub struct Hub { store: Box<dyn Store>, log: Box<dyn Log> }\nimpl Hub { pub fn step(&mut self) { self.store.put(); self.log.add(); } }";
const MANIFEST: &str = "/w/Cargo.toml";

fn built(answer: Result<String, RunFailure>) -> (WhatIfRun, Rc<RefCell<Seen>>) {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let run = WhatIfRun::new(
        WorkspaceReader::new(Box::new(FixedMetadata { answer }), Box::new(OneFile)),
        Box::new(NoSettings {
            seen: Rc::clone(&seen),
        }),
    );
    (run, seen)
}

struct FixedMetadata {
    answer: Result<String, RunFailure>,
}

impl MetadataSource for FixedMetadata {
    fn metadata(&self, _manifest: &Path) -> Result<String, RunFailure> {
        self.answer.clone()
    }
}

fn metadata() -> Result<String, RunFailure> {
    Ok(json!({
        "workspace_root": "/w",
        "packages": [{
            "name": "one",
            "manifest_path": MANIFEST,
            "targets": [{ "kind": ["lib"], "src_path": "/w/src/lib.rs" }]
        }]
    })
    .to_string())
}

struct NoSettings {
    seen: Rc<RefCell<Seen>>,
}

impl SettingsStore for NoSettings {
    fn text(&self, file: &Path) -> Result<Option<String>, RunFailure> {
        self.seen.borrow_mut().asked.push(file.to_path_buf());
        Ok(None)
    }

    fn write(&self, file: &Path, _text: &str) -> Result<(), RunFailure> {
        self.seen.borrow_mut().written.push(file.to_path_buf());
        Ok(())
    }
}

struct OneFile;

impl SourceTree for OneFile {
    fn files(&self, _folder: &Path) -> Result<Vec<String>, RunFailure> {
        Ok(vec![String::from("lib.rs")])
    }

    fn read(&self, _file: &Path) -> Result<String, RunFailure> {
        Ok(String::from(CROSSING))
    }
}

#[derive(Default)]
struct Seen {
    asked: Vec<PathBuf>,
    written: Vec<PathBuf>,
}

fn split(body: &str) -> Vec<BodyEdit> {
    vec![BodyEdit {
        body: String::from(body),
        file: None,
        edit: Edit::Split {
            groups: vec![vec![String::from("store")], vec![String::from("log")]],
        },
    }]
}

#[test]
fn what_if_as_json_gives_the_knots_before_and_after() {
    // Arrange
    let (run, _) = built(metadata());

    // Act
    let outcome = run.what_if(Path::new(MANIFEST), true, &split("Hub"));

    // Assert
    let report: Value = from_str(&outcome.text).expect("the report is JSON");
    assert_eq!(
        (
            outcome.code,
            &report["knot_before"],
            &report["knot_after"],
            &report["bodies"][0]["after"][1]["name"]
        ),
        (0, &json!(1), &json!(0), &json!("Hub[log]"))
    );
}

#[test]
fn what_if_naming_no_body_fails_saying_so() {
    // Arrange
    let (run, _) = built(metadata());

    // Act
    let outcome = run.what_if(Path::new(MANIFEST), false, &split("Nowhere"));

    // Assert
    assert_eq!(
        (outcome.code, outcome.text.as_str()),
        (1, "octopus4rust: no body named Nowhere\n")
    );
}

#[test]
fn what_if_of_a_split_prints_the_figures_after_and_passes() {
    // Arrange
    let (run, _) = built(metadata());

    // Act
    let outcome = run.what_if(Path::new(MANIFEST), false, &split("Hub"));

    // Assert
    assert_eq!(
        (outcome.code, outcome.text.as_str()),
        (
            0,
            "src/lib.rs:3  Hub\n  edit      split store | log\n  before    arms 2   crossings 1   knot 1   pairs 1   methods 1   reach 2\n  after     Hub[store]   arms 1   crossings 0   knot 0   pairs 0   methods 1   reach 1\n            Hub[log]     arms 1   crossings 0   knot 0   pairs 0   methods 1   reach 1\noctopus4rust: what-if over 1 body, knot 1 -> 0, nothing written\n"
        )
    );
}

#[test]
fn what_if_reads_its_config_and_writes_nothing() {
    // Arrange
    let (run, seen) = built(metadata());

    // Act
    run.what_if(Path::new(MANIFEST), false, &split("Hub"));

    // Assert
    assert_eq!(
        (&seen.borrow().asked, &seen.borrow().written),
        (&vec![PathBuf::from(CONFIG)], &Vec::new())
    );
}

#[test]
fn what_if_that_cannot_read_the_workspace_fails_saying_why() {
    // Arrange
    let (run, _) = built(Err(RunFailure::Metadata {
        reason: String::from("no manifest"),
    }));

    // Act
    let outcome = run.what_if(Path::new(MANIFEST), false, &split("Hub"));

    // Assert
    assert_eq!(
        (outcome.code, outcome.text.as_str()),
        (1, "octopus4rust: cargo metadata failed: no manifest\n")
    );
}
