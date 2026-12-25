// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::body_edit::BodyEdit;
use octopus4rust::edits::edit::Edit;
use octopus4rust_cli::command::edit_flag::EditFlag;
use octopus4rust_cli::command::flag::Flag;
use octopus4rust_cli::command::invocation::Invocation;
use octopus4rust_cli::command::invocation_draft::InvocationDraft;
use octopus4rust_cli::command::mode::Mode;
use octopus4rust_cli::failures::run_failure::RunFailure;
use std::path::PathBuf;

fn draft() -> InvocationDraft {
    InvocationDraft::new(PathBuf::from("Cargo.toml"))
}

#[test]
fn flagged_with_a_group_after_a_split_adds_its_arms_to_it() {
    // Arrange
    let mut draft = draft();
    let words = draft
        .word("what-if")
        .and_then(|_| draft.flagged(Flag::Edit(EditFlag::Split), "Hub"));

    // Act
    let grouped = draft.flagged(Flag::Group, " store ,log ");

    // Assert
    assert_eq!((words, grouped), (Ok(()), Ok(())));
    assert_eq!(
        draft.invocation(),
        Ok(Invocation {
            manifest: PathBuf::from("Cargo.toml"),
            json: false,
            mode: Mode::WhatIf {
                edits: vec![BodyEdit {
                    body: String::from("Hub"),
                    file: None,
                    edit: Edit::Split {
                        groups: vec![vec![String::from("store"), String::from("log")]]
                    },
                }]
            },
        })
    );
}

#[test]
fn flagged_with_a_manifest_path_takes_it() {
    // Arrange
    let mut draft = draft();

    // Act
    let flagged = draft.flagged(Flag::ManifestPath, "w/Cargo.toml");

    // Assert
    assert_eq!(flagged, Ok(()));
    assert_eq!(
        draft.invocation(),
        Ok(Invocation {
            manifest: PathBuf::from("w/Cargo.toml"),
            json: false,
            mode: Mode::Check,
        })
    );
}

#[test]
fn invocation_of_a_new_draft_checks_its_manifest_as_text() {
    // Arrange
    let draft = draft();

    // Act
    let invocation = draft.invocation();

    // Assert
    assert_eq!(
        invocation,
        Ok(Invocation {
            manifest: PathBuf::from("Cargo.toml"),
            json: false,
            mode: Mode::Check,
        })
    );
}

#[test]
fn word_json_and_write_baseline_writes_the_baseline_as_json() {
    // Arrange
    let mut draft = draft();

    // Act
    let words = draft
        .word("--json")
        .and_then(|_| draft.word("--write-baseline"));

    // Assert
    assert_eq!(words, Ok(()));
    assert_eq!(
        draft.invocation(),
        Ok(Invocation {
            manifest: PathBuf::from("Cargo.toml"),
            json: true,
            mode: Mode::WriteBaseline,
        })
    );
}

#[test]
fn word_unknown_fails_naming_it() {
    // Arrange
    let mut draft = draft();

    // Act
    let word = draft.word("--loud");

    // Assert
    assert_eq!(
        word,
        Err(RunFailure::Arguments {
            reason: String::from("unknown argument --loud")
        })
    );
}
