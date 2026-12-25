// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::command::cli::Cli;
use std::path::Path;

fn fixture_manifest() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixture")
        .join("Cargo.toml")
        .display()
        .to_string()
}

#[test]
fn run_of_what_if_over_the_fixture_prints_the_knot_after_the_edit() {
    // Arrange
    let cli = Cli::new(
        vec![
            String::from("what-if"),
            String::from("--reaction"),
            String::from("Ledger@at-threshold/src/lib.rs::store:log"),
            String::from("--manifest-path"),
            fixture_manifest(),
        ],
        String::from(env!("CARGO")),
    );

    // Act
    let outcome = cli.run();

    // Assert
    assert_eq!(outcome.code, 0, "{}", outcome.text);
    assert!(
        outcome
            .text
            .ends_with("octopus4rust: what-if over 1 body, knot 6 -> 2, nothing written\n"),
        "{}",
        outcome.text
    );
}

#[test]
fn run_over_the_fixture_prints_its_bodies() {
    // Arrange
    let cli = Cli::new(
        vec![String::from("--manifest-path"), fixture_manifest()],
        String::from(env!("CARGO")),
    );

    // Act
    let outcome = cli.run();

    // Assert
    assert_eq!(outcome.code, 2);
    assert!(outcome.text.contains("Ledger"));
}

#[test]
fn run_with_an_unknown_argument_fails_naming_it() {
    // Arrange
    let cli = Cli::new(vec![String::from("--loud")], String::from(env!("CARGO")));

    // Act
    let outcome = cli.run();

    // Assert
    assert_eq!(outcome.code, 1);
    assert_eq!(outcome.text, "octopus4rust: unknown argument --loud\n");
}
