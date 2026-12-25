// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::command::arguments::Arguments;
use octopus4rust_cli::command::invocation::Invocation;
use octopus4rust_cli::failures::run_failure::RunFailure;
use std::path::PathBuf;

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| String::from(*word)).collect()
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
            write_baseline: false,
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
            write_baseline: false,
        })
    );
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
            write_baseline: true,
        })
    );
}
