// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::body_edit::BodyEdit;
use octopus4rust::edits::edit::Edit;
use octopus4rust_cli::command::edit_flag::EditFlag;
use octopus4rust_cli::command::edit_word::EditWord;
use octopus4rust_cli::failures::run_failure::RunFailure;

fn failed(reason: &str) -> Result<BodyEdit, RunFailure> {
    Err(RunFailure::Arguments {
        reason: String::from(reason),
    })
}

#[test]
fn body_edit_of_a_body_at_a_file_names_both() {
    // Arrange
    let words = [
        EditWord::new(EditFlag::HandOut, "Ledger@at-threshold/src/lib.rs::store"),
        EditWord::new(EditFlag::Split, "Ledger@at-threshold/src/lib.rs"),
    ];

    // Act
    let edits: Vec<Result<BodyEdit, RunFailure>> =
        words.iter().map(|word| word.body_edit()).collect();

    // Assert
    let at = |edit: Edit| {
        Ok(BodyEdit {
            body: String::from("Ledger"),
            file: Some(String::from("at-threshold/src/lib.rs")),
            edit,
        })
    };
    assert_eq!(
        edits,
        vec![
            at(Edit::HandOut {
                arm: String::from("store")
            }),
            at(Edit::Split { groups: Vec::new() }),
        ]
    );
}

#[test]
fn body_edit_of_a_body_at_an_empty_file_fails_showing_the_shape() {
    // Arrange
    let word = EditWord::new(EditFlag::HandOut, "Hub@::log");

    // Act
    let edit = word.body_edit();

    // Assert
    assert_eq!(edit, failed("--hand-out needs Body::arm, not Hub@::log"));
}

#[test]
fn body_edit_of_a_reaction_naming_one_arm_fails_showing_the_shape() {
    // Arrange
    let word = EditWord::new(EditFlag::Reaction, "Hub::store");

    // Act
    let edit = word.body_edit();

    // Assert
    assert_eq!(
        edit,
        failed("--reaction needs Body::from:to, not Hub::store")
    );
}

#[test]
fn body_edit_of_a_split_naming_no_body_fails_showing_the_shape() {
    // Arrange
    let word = EditWord::new(EditFlag::Split, "");

    // Act
    let edit = word.body_edit();

    // Assert
    assert_eq!(edit, failed("--split needs Body, not "));
}

#[test]
fn body_edit_of_a_value_with_an_empty_side_fails_showing_the_shape() {
    // Arrange
    let word = EditWord::new(EditFlag::HandOut, "Hub::");

    // Act
    let edit = word.body_edit();

    // Assert
    assert_eq!(edit, failed("--hand-out needs Body::arm, not Hub::"));
}

#[test]
fn body_edit_of_a_value_with_no_body_fails_showing_the_shape() {
    // Arrange
    let word = EditWord::new(EditFlag::MoveMethod, "record");

    // Act
    let edit = word.body_edit();

    // Assert
    assert_eq!(edit, failed("--move-method needs Body::method, not record"));
}

#[test]
fn body_edit_of_each_flag_names_the_body_and_the_edit() {
    // Arrange
    let words = [
        EditWord::new(EditFlag::MoveMethod, "Hub::record"),
        EditWord::new(EditFlag::HandOut, "Hub::log"),
        EditWord::new(EditFlag::Reaction, "Hub::store:log"),
        EditWord::new(EditFlag::Split, "Hub"),
        EditWord::new(EditFlag::Narrow, "Ledger::settle"),
    ];

    // Act
    let edits: Vec<Result<BodyEdit, RunFailure>> =
        words.iter().map(|word| word.body_edit()).collect();

    // Assert
    let edit = |body: &str, edit: Edit| {
        Ok(BodyEdit {
            body: String::from(body),
            file: None,
            edit,
        })
    };
    assert_eq!(
        edits,
        vec![
            edit(
                "Hub",
                Edit::MoveMethod {
                    method: String::from("record")
                }
            ),
            edit(
                "Hub",
                Edit::HandOut {
                    arm: String::from("log")
                }
            ),
            edit(
                "Hub",
                Edit::Reaction {
                    from: String::from("store"),
                    to: String::from("log")
                }
            ),
            edit("Hub", Edit::Split { groups: Vec::new() }),
            edit(
                "Ledger",
                Edit::Narrow {
                    method: String::from("settle")
                }
            ),
        ]
    );
}
