// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust_cli::failures::run_failure::RunFailure;
use octopus4rust_cli::workspace::metadata_source::MetadataSource;
use octopus4rust_cli::workspace::reading_scope::ReadingScope;
use octopus4rust_cli::workspace::shown_path::ShownPath;
use octopus4rust_cli::workspace::source_tree::SourceTree;
use octopus4rust_cli::workspace::workspace_reader::WorkspaceReader;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;

struct FixedMetadata {
    answer: Result<String, RunFailure>,
}

impl MetadataSource for FixedMetadata {
    fn metadata(&self, _manifest: &Path) -> Result<String, RunFailure> {
        self.answer.clone()
    }
}

struct MemoryTree {
    files: BTreeMap<String, String>,
}

impl SourceTree for MemoryTree {
    fn files(&self, folder: &Path) -> Result<Vec<String>, RunFailure> {
        let prefix = format!("{}/", ShownPath::new(folder).text());
        Ok(self
            .files
            .keys()
            .filter_map(|path| path.strip_prefix(&prefix).map(String::from))
            .collect())
    }

    fn read(&self, file: &Path) -> Result<String, RunFailure> {
        let path = ShownPath::new(file).text();
        self.files
            .get(&path)
            .cloned()
            .ok_or(RunFailure::Unreadable {
                path,
                reason: String::from("absent"),
            })
    }
}

fn metadata() -> String {
    json!({
        "workspace_root": "/w",
        "packages": [
            {
                "name": "one",
                "manifest_path": "/w/one/Cargo.toml",
                "targets": [{ "kind": ["lib"], "src_path": "/w/one/src/lib.rs" }]
            },
            {
                "name": "two",
                "manifest_path": "/w/two/Cargo.toml",
                "targets": [{ "kind": ["lib"], "src_path": "/w/two/src/lib.rs" }]
            }
        ]
    })
    .to_string()
}

fn reader(files: &[(&str, &str)]) -> WorkspaceReader {
    WorkspaceReader::new(
        Box::new(FixedMetadata {
            answer: Ok(metadata()),
        }),
        Box::new(MemoryTree {
            files: files
                .iter()
                .map(|(path, text)| (String::from(*path), String::from(*text)))
                .collect(),
        }),
    )
}

fn refusing(readable: bool) -> WorkspaceReader {
    WorkspaceReader::new(
        Box::new(FixedMetadata {
            answer: Ok(metadata()),
        }),
        Box::new(RefusingTree { readable }),
    )
}

struct RefusingTree {
    readable: bool,
}

impl SourceTree for RefusingTree {
    fn files(&self, folder: &Path) -> Result<Vec<String>, RunFailure> {
        if self.readable {
            return Ok(vec![String::from("lib.rs")]);
        }
        Err(RunFailure::Unreadable {
            path: ShownPath::new(folder).text(),
            reason: String::from("denied"),
        })
    }

    fn read(&self, file: &Path) -> Result<String, RunFailure> {
        Err(RunFailure::Unreadable {
            path: ShownPath::new(file).text(),
            reason: String::from("denied"),
        })
    }
}

#[test]
fn read_of_a_file_that_cannot_be_read_fails_naming_it() {
    // Arrange
    let reader = refusing(true);

    // Act
    let failure = reader.read(Path::new("/w/Cargo.toml"), &ReadingScope::default());

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Unreadable {
            path: String::from("/w/one/src/lib.rs"),
            reason: String::from("denied")
        })
    );
}

#[test]
fn read_of_a_file_that_does_not_parse_fails_naming_it() {
    // Arrange
    let reader = reader(&[
        ("/w/one/src/lib.rs", "pub struct {"),
        ("/w/two/src/lib.rs", ""),
    ]);

    // Act
    let failure = reader.read(Path::new("/w/Cargo.toml"), &ReadingScope::default());

    // Assert
    assert!(
        matches!(failure, Err(RunFailure::Unparsable { path, .. }) if path == "one/src/lib.rs")
    );
}

#[test]
fn read_of_a_folder_that_cannot_be_listed_fails_naming_it() {
    // Arrange
    let reader = refusing(false);

    // Act
    let failure = reader.read(Path::new("/w/Cargo.toml"), &ReadingScope::default());

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Unreadable {
            path: String::from("/w/one/src"),
            reason: String::from("denied")
        })
    );
}

#[test]
fn read_of_a_workspace_gives_the_bodies_of_every_member_with_their_files() {
    // Arrange
    let reader = reader(&[
        (
            "/w/one/src/lib.rs",
            "pub mod store;\npub struct Hub { store: Box<dyn store::Store> }\nimpl Hub { pub fn step(&self) {} }",
        ),
        (
            "/w/one/src/store.rs",
            "pub trait Store { fn get(&self) -> u32; }",
        ),
        (
            "/w/two/src/lib.rs",
            "pub struct Plain;\npub struct Other { clock: Box<dyn Clock> }\nimpl Other { pub fn step(&self) {} }",
        ),
    ]);

    // Act
    let bodies = reader
        .read(Path::new("/w/Cargo.toml"), &ReadingScope::default())
        .expect("the workspace reads")
        .bodies;

    // Assert
    let places: Vec<(String, String, usize)> = bodies
        .into_iter()
        .map(|body| (body.name, body.file, body.arms.len()))
        .collect();
    assert_eq!(
        places,
        vec![
            (String::from("Hub"), String::from("one/src/lib.rs"), 1),
            (String::from("Other"), String::from("two/src/lib.rs"), 1),
        ]
    );
}

#[test]
fn read_of_a_workspace_lists_every_source_file_read_less_those_excluded() {
    // Arrange
    let reader = reader(&[
        ("/w/one/src/lib.rs", "pub mod store;"),
        (
            "/w/one/src/store.rs",
            "pub trait Store { fn get(&self) -> u32; }",
        ),
        ("/w/two/src/lib.rs", "pub struct Plain;"),
    ]);
    let scope = ReadingScope {
        exclude: vec![String::from("two/")],
        ..ReadingScope::default()
    };

    // Act
    let files = reader
        .read(Path::new("/w/Cargo.toml"), &scope)
        .map(|read| read.files);

    // Assert
    assert_eq!(
        files,
        Ok(vec![
            String::from("one/src/lib.rs"),
            String::from("one/src/store.rs")
        ])
    );
}

#[test]
fn read_of_metadata_that_is_not_json_fails_with_the_reason() {
    // Arrange
    let reader = WorkspaceReader::new(
        Box::new(FixedMetadata {
            answer: Ok(String::from("not json")),
        }),
        Box::new(RefusingTree { readable: true }),
    );

    // Act
    let failure = reader.read(Path::new("/w/Cargo.toml"), &ReadingScope::default());

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Metadata {
            reason: String::from("expected ident at line 1 column 2")
        })
    );
}

#[test]
fn read_when_cargo_metadata_fails_fails_with_it() {
    // Arrange
    let reader = WorkspaceReader::new(
        Box::new(FixedMetadata {
            answer: Err(RunFailure::Metadata {
                reason: String::from("no manifest"),
            }),
        }),
        Box::new(MemoryTree {
            files: BTreeMap::new(),
        }),
    );

    // Act
    let failure = reader.read(Path::new("/w/Cargo.toml"), &ReadingScope::default());

    // Assert
    assert_eq!(
        failure,
        Err(RunFailure::Metadata {
            reason: String::from("no manifest")
        })
    );
}

#[test]
fn read_with_a_folder_excluded_leaves_its_files_out() {
    // Arrange
    let reader = reader(&[
        (
            "/w/one/src/lib.rs",
            "pub struct Hub { store: Box<dyn Store> }\nimpl Hub { pub fn step(&self) {} }",
        ),
        (
            "/w/two/src/lib.rs",
            "pub struct Other { clock: Box<dyn Clock> }\nimpl Other { pub fn step(&self) {} }",
        ),
    ]);
    let scope = ReadingScope {
        exclude: vec![String::from("two/")],
        ..ReadingScope::default()
    };

    // Act
    let bodies = reader
        .read(Path::new("/w/Cargo.toml"), &scope)
        .expect("the workspace reads")
        .bodies;

    // Assert
    let names: Vec<String> = bodies.into_iter().map(|body| body.name).collect();
    assert_eq!(names, vec![String::from("Hub")]);
}

#[test]
fn read_with_a_trait_taken_as_read_reads_it_whatever_its_receivers() {
    // Arrange
    let reader = reader(&[(
        "/w/one/src/lib.rs",
        "pub struct Hub { clock: Box<dyn Clock> }\nimpl Hub { pub fn step(&self) { self.clock.tick(); } }",
    )]);
    let scope = ReadingScope {
        read: vec![String::from("Clock")],
        ..ReadingScope::default()
    };

    // Act
    let bodies = reader
        .read(Path::new("/w/Cargo.toml"), &scope)
        .expect("the workspace reads")
        .bodies;

    // Assert
    let touches: Vec<Vec<ArmTouch>> = bodies
        .into_iter()
        .flat_map(|body| body.methods)
        .flat_map(|method| method.paths)
        .map(|path| path.touches)
        .collect();
    assert_eq!(
        touches,
        vec![vec![ArmTouch {
            arm: 0,
            access: Access::Read
        }]]
    );
}
