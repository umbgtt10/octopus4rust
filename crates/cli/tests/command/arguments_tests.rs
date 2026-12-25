// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::body_edit::BodyEdit;
use octopus4rust::edits::edit::Edit;
use octopus4rust_cli::command::arguments::Arguments;
use octopus4rust_cli::command::invocation::Invocation;
use octopus4rust_cli::command::mode::Mode;
use octopus4rust_cli::failures::run_failure::RunFailure;
use std::path::PathBuf;

fn failed(reason: &str) -> Result<Invocation, RunFailure> {
    Err(RunFailure::Arguments {
        reason: String::from(reason),
    })
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
}

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| String::from(*word)).collect()
}

#[test]
fn invocation_of_a_group_naming_no_arm_fails_saying_so() {
    // Arrange
    let arguments = Arguments::new(words(&["what-if", "--split", "Hub", "--group", " , "]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(invocation, failed("--group needs arms, comma-separated"));
}

#[test]
fn invocation_of_a_group_with_no_split_before_it_fails_saying_so() {
    // Arrange
    let arguments = Arguments::new(words(&["what-if", "--group", "store"]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(invocation, failed("--group follows --split"));
}

#[test]
fn invocation_of_a_manifest_flag_with_no_path_fails_saying_so() {
    // Arrange
    let arguments = Arguments::new(words(&["--manifest-path"]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(
        invocation,
        Err(RunFailure::Arguments {
            reason: String::from("--manifest-path needs the path of a manifest")
        })
    );
}

#[test]
fn invocation_of_a_reaction_naming_one_arm_fails_showing_the_shape() {
    // Arrange
    let arguments = Arguments::new(words(&["what-if", "--reaction", "Hub::store"]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(
        invocation,
        failed("--reaction needs Body::from:to, not Hub::store")
    );
}

#[test]
fn invocation_of_a_split_with_no_group_fails_naming_the_body() {
    // Arrange
    let arguments = Arguments::new(words(&["what-if", "--split", "Hub"]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(invocation, failed("--split Hub needs at least one --group"));
}

#[test]
fn invocation_of_an_edit_flag_with_no_value_fails_saying_what_it_needs() {
    // Arrange
    let arguments = Arguments::new(words(&["what-if", "--hand-out"]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(invocation, failed("--hand-out needs Body::arm"));
}

#[test]
fn invocation_of_an_edit_not_naming_its_body_fails_showing_the_shape() {
    // Arrange
    let arguments = Arguments::new(words(&["what-if", "--narrow", "settle"]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(
        invocation,
        failed("--narrow needs Body::method, not settle")
    );
}

#[test]
fn invocation_of_an_edit_without_what_if_fails_saying_edits_belong_to_it() {
    // Arrange
    let arguments = Arguments::new(words(&["check", "--hand-out", "Hub::log"]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(invocation, failed("edits belong to what-if"));
}

#[test]
fn invocation_of_an_unknown_word_fails_naming_it() {
    // Arrange
    let arguments = Arguments::new(words(&["--loud"]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(
        invocation,
        Err(RunFailure::Arguments {
            reason: String::from("unknown argument --loud")
        })
    );
}

#[test]
fn invocation_of_no_words_checks_the_manifest_here_as_text() {
    // Arrange
    let arguments = Arguments::new(Vec::new());

    // Act
    let invocation = arguments.invocation();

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
fn invocation_of_the_subcommand_check_json_and_a_manifest_takes_them_all() {
    // Arrange
    let arguments = Arguments::new(words(&[
        "octopus4rust",
        "check",
        "--json",
        "--manifest-path",
        "w/Cargo.toml",
    ]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(
        invocation,
        Ok(Invocation {
            manifest: PathBuf::from("w/Cargo.toml"),
            json: true,
            mode: Mode::Check,
        })
    );
}

#[test]
fn invocation_of_what_if_and_every_edit_takes_them_in_order() {
    // Arrange
    let arguments = Arguments::new(words(&[
        "octopus4rust",
        "what-if",
        "--move-method",
        "Hub::record",
        "--hand-out",
        "Hub::log",
        "--reaction",
        "Hub::store:log",
        "--split",
        "Hub",
        "--group",
        "store",
        "--group",
        "log, queue",
        "--narrow",
        "Ledger::settle",
        "--json",
    ]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    let edit = |body: &str, edit: Edit| BodyEdit {
        body: String::from(body),
        file: None,
        edit,
    };
    assert_eq!(
        invocation,
        Ok(Invocation {
            manifest: PathBuf::from("Cargo.toml"),
            json: true,
            mode: Mode::WhatIf {
                edits: vec![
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
                    edit(
                        "Hub",
                        Edit::Split {
                            groups: vec![names(&["store"]), names(&["log", "queue"])]
                        }
                    ),
                    edit(
                        "Ledger",
                        Edit::Narrow {
                            method: String::from("settle")
                        }
                    ),
                ]
            },
        })
    );
}

#[test]
fn invocation_of_what_if_and_write_baseline_fails_saying_what_if_writes_nothing() {
    // Arrange
    let arguments = Arguments::new(words(&[
        "what-if",
        "--hand-out",
        "Hub::log",
        "--write-baseline",
    ]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(
        invocation,
        failed("what-if writes nothing; --write-baseline belongs to check")
    );
}

#[test]
fn invocation_of_what_if_with_no_edit_fails_saying_it_needs_one() {
    // Arrange
    let arguments = Arguments::new(words(&["what-if"]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(invocation, failed("what-if needs at least one edit"));
}

#[test]
fn invocation_of_write_baseline_asks_for_the_baseline_written() {
    // Arrange
    let arguments = Arguments::new(words(&["octopus4rust", "--write-baseline"]));

    // Act
    let invocation = arguments.invocation();

    // Assert
    assert_eq!(
        invocation,
        Ok(Invocation {
            manifest: PathBuf::from("Cargo.toml"),
            json: false,
            mode: Mode::WriteBaseline,
        })
    );
}
