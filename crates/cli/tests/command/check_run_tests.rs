// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::command::check_run::CheckRun;
use octopus4rust_cli::command::invocation::Invocation;
use octopus4rust_cli::command::mode::Mode;
use octopus4rust_cli::failures::run_failure::RunFailure;
use octopus4rust_cli::workspace::metadata_source::MetadataSource;
use octopus4rust_cli::workspace::settings_store::SettingsStore;
use octopus4rust_cli::workspace::shown_path::ShownPath;
use octopus4rust_cli::workspace::source_tree::SourceTree;
use octopus4rust_cli::workspace::workspace_reader::WorkspaceReader;
use serde_json::Value;
use serde_json::from_str;
use serde_json::json;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;
use std::rc::Rc;

const BASELINE: &str = "/w/octopus4rust-baseline.json";
const CONFIG: &str = "/w/octopus4rust.toml";
const CROSSING: &str = "pub trait Store { fn put(&mut self); }\npub trait Log { fn add(&mut self); }\npub struct Hub { store: Box<dyn Store>, log: Box<dyn Log> }\nimpl Hub { pub fn step(&mut self) { self.store.put(); self.log.add(); } }";
const ONE_ARM: &str = "pub trait Store { fn put(&mut self); }\npub struct Hub { store: Box<dyn Store> }\nimpl Hub { pub fn step(&mut self) { self.store.put(); } }";

fn built(
    answer: Result<String, RunFailure>,
    text: &'static str,
    files: &[(&str, &str)],
    refused: Option<PathBuf>,
) -> (CheckRun, Rc<RefCell<Seen>>) {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let settings = MemorySettings {
        files: files
            .iter()
            .map(|(path, text)| (PathBuf::from(path), String::from(*text)))
            .collect(),
        refused,
        seen: Rc::clone(&seen),
    };
    let run = CheckRun::new(
        WorkspaceReader::new(
            Box::new(FixedMetadata { answer }),
            Box::new(OneFile { text }),
        ),
        Box::new(settings),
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

fn invocation(json: bool) -> Invocation {
    Invocation {
        manifest: PathBuf::from("/w/Cargo.toml"),
        json,
        mode: Mode::Check,
    }
}

struct MemorySettings {
    files: BTreeMap<PathBuf, String>,
    refused: Option<PathBuf>,
    seen: Rc<RefCell<Seen>>,
}

impl MemorySettings {
    fn refuses(&self, file: &Path) -> bool {
        self.refused.as_deref() == Some(file)
    }
}

impl SettingsStore for MemorySettings {
    fn text(&self, file: &Path) -> Result<Option<String>, RunFailure> {
        self.seen.borrow_mut().asked.push(file.to_path_buf());
        match self.refuses(file) {
            true => Err(RunFailure::Unreadable {
                path: ShownPath::new(file).text(),
                reason: String::from("denied"),
            }),
            false => Ok(self.files.get(file).cloned()),
        }
    }

    fn write(&self, file: &Path, text: &str) -> Result<(), RunFailure> {
        if self.refuses(file) {
            return Err(RunFailure::Unwritable {
                path: ShownPath::new(file).text(),
                reason: String::from("denied"),
            });
        }
        self.seen
            .borrow_mut()
            .written
            .push((file.to_path_buf(), String::from(text)));
        Ok(())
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

struct OneFile {
    text: &'static str,
}

impl SourceTree for OneFile {
    fn files(&self, _folder: &Path) -> Result<Vec<String>, RunFailure> {
        Ok(vec![String::from("lib.rs")])
    }

    fn read(&self, _file: &Path) -> Result<String, RunFailure> {
        Ok(String::from(self.text))
    }
}

fn refusing(file: &str, text: &'static str) -> CheckRun {
    built(metadata(), text, &[], Some(PathBuf::from(file))).0
}

fn run(answer: Result<String, RunFailure>) -> CheckRun {
    settled(answer, ONE_ARM, &[]).0
}

#[derive(Default)]
struct Seen {
    asked: Vec<PathBuf>,
    written: Vec<(PathBuf, String)>,
}

fn settled(
    answer: Result<String, RunFailure>,
    text: &'static str,
    files: &[(&str, &str)],
) -> (CheckRun, Rc<RefCell<Seen>>) {
    built(answer, text, files, None)
}

#[test]
fn check_of_a_body_reaching_a_threshold_refuses_it() {
    // Arrange
    let (run, _) = settled(
        metadata(),
        CROSSING,
        &[(CONFIG, "[refuse_at]\ncrossings = 1\n")],
    );

    // Act
    let outcome = run.check(&invocation(false));

    // Assert
    assert_eq!(outcome.code, 2);
    assert!(outcome.text.ends_with(
        "  refused   crossings 1 reaches the threshold 1\n  written together\n    store + log   1 method: step\n  proposals, knot after\n    P3  reaction store -> log, 1 method: step   knot 1 -> 0   design\n        files src/reactions/store_to_log.rs, src/facts_and_commands/store_fact.rs, src/facts_and_commands/log_command.rs\n    P4  split into 2 bodies: store | log   knot 1 -> 0   design\n        files src/lib_store.rs, src/lib_log.rs\noctopus4rust: 1 body read, knot 1, 1 refused\n"
    ));
}

#[test]
fn check_of_a_recorded_body_whose_figures_rose_refuses_it() {
    // Arrange
    let (run, _) = settled(
        metadata(),
        CROSSING,
        &[(
            BASELINE,
            r#"{"version": 1, "bodies": [{"file": "src/lib.rs", "name": "Hub", "crossings": 0, "knot": 0}]}"#,
        )],
    );

    // Act
    let outcome = run.check(&invocation(false));

    // Assert
    assert_eq!(outcome.code, 2);
    assert!(outcome.text.ends_with(
        "  refused   crossings 1 rose from the recorded 0\n  refused   knot 1 rose from the recorded 0\n  written together\n    store + log   1 method: step\n  proposals, knot after\n    P3  reaction store -> log, 1 method: step   knot 1 -> 0   design\n        files src/reactions/store_to_log.rs, src/facts_and_commands/store_fact.rs, src/facts_and_commands/log_command.rs\n    P4  split into 2 bodies: store | log   knot 1 -> 0   design\n        files src/lib_store.rs, src/lib_log.rs\noctopus4rust: 1 body read, knot 1, 1 refused\n"
    ));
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
fn check_reads_its_settings_beside_the_manifest() {
    // Arrange
    let (run, seen) = settled(metadata(), ONE_ARM, &[]);

    // Act
    run.check(&invocation(false));

    // Assert
    assert_eq!(
        seen.borrow().asked,
        vec![PathBuf::from(CONFIG), PathBuf::from(BASELINE)]
    );
}

#[test]
fn check_that_cannot_read_its_baseline_fails_saying_why() {
    // Arrange
    let run = refusing(BASELINE, ONE_ARM);

    // Act
    let outcome = run.check(&invocation(false));

    // Assert
    assert_eq!(
        (outcome.code, outcome.text.as_str()),
        (1, "octopus4rust: /w/octopus4rust-baseline.json: denied\n")
    );
}

#[test]
fn check_that_cannot_read_its_config_fails_saying_why() {
    // Arrange
    let run = refusing(CONFIG, ONE_ARM);

    // Act
    let outcome = run.check(&invocation(false));

    // Assert
    assert_eq!(
        (outcome.code, outcome.text.as_str()),
        (1, "octopus4rust: /w/octopus4rust.toml: denied\n")
    );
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
fn check_with_a_baseline_that_is_not_json_fails_saying_why() {
    // Arrange
    let (run, _) = settled(metadata(), ONE_ARM, &[(BASELINE, "not json")]);

    // Act
    let outcome = run.check(&invocation(false));

    // Assert
    assert_eq!(
        (outcome.code, outcome.text.as_str()),
        (
            1,
            "octopus4rust: octopus4rust-baseline.json: expected ident at line 1 column 2\n"
        )
    );
}

#[test]
fn check_with_a_config_it_cannot_read_fails_saying_why() {
    // Arrange
    let (run, _) = settled(metadata(), ONE_ARM, &[(CONFIG, "[other]\n")]);

    // Act
    let outcome = run.check(&invocation(false));

    // Assert
    assert_eq!(outcome.code, 1);
    assert_eq!(
        outcome.text,
        "octopus4rust: octopus4rust.toml: unknown table other: the tables are refuse_at, arms, placement, scope\n"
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

#[test]
fn check_writing_a_baseline_it_cannot_write_fails_saying_why() {
    // Arrange
    let run = refusing(BASELINE, ONE_ARM);
    let writing = Invocation {
        mode: Mode::WriteBaseline,
        ..invocation(false)
    };

    // Act
    let outcome = run.check(&writing);

    // Assert
    assert_eq!(
        (outcome.code, outcome.text.as_str()),
        (
            1,
            "octopus4rust: /w/octopus4rust-baseline.json cannot be written: denied\n"
        )
    );
}

#[test]
fn check_writing_the_baseline_records_the_bodies_refused_and_passes() {
    // Arrange
    let (run, seen) = settled(
        metadata(),
        CROSSING,
        &[(CONFIG, "[refuse_at]\ncrossings = 1\n")],
    );
    let writing = Invocation {
        mode: Mode::WriteBaseline,
        ..invocation(false)
    };

    // Act
    let outcome = run.check(&writing);

    // Assert
    assert_eq!(
        (outcome.code, outcome.text.as_str()),
        (0, "octopus4rust: baseline written, 1 body recorded\n")
    );
    let written: Vec<(PathBuf, Value)> = seen
        .borrow()
        .written
        .iter()
        .map(|(path, text)| (path.clone(), from_str(text).expect("the baseline is JSON")))
        .collect();
    assert_eq!(
        written,
        vec![(
            PathBuf::from(BASELINE),
            json!({
                "version": 1,
                "bodies": [{ "file": "src/lib.rs", "name": "Hub", "crossings": 1, "knot": 1 }]
            })
        )]
    );
}

#[test]
fn check_writing_the_baseline_with_no_body_refused_records_none() {
    // Arrange
    let (run, seen) = settled(metadata(), ONE_ARM, &[]);
    let writing = Invocation {
        mode: Mode::WriteBaseline,
        ..invocation(false)
    };

    // Act
    let outcome = run.check(&writing);

    // Assert
    assert_eq!(
        (outcome.code, outcome.text.as_str()),
        (0, "octopus4rust: baseline written, 0 bodies recorded\n")
    );
    let written: Vec<Value> = seen
        .borrow()
        .written
        .iter()
        .map(|(_, text)| from_str(text).expect("the baseline is JSON"))
        .collect();
    assert_eq!(written, vec![json!({ "version": 1, "bodies": [] })]);
}
