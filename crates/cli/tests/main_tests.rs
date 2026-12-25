// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::path::Path;
use std::process::Command;

#[test]
fn main_over_the_fixture_prints_every_body_s_figures() {
    // Arrange
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixture")
        .join("Cargo.toml");
    let mut subcommand = Command::new(env!("CARGO_BIN_EXE_cargo-octopus4rust"));
    subcommand
        .args(["octopus4rust", "--manifest-path"])
        .arg(manifest);

    // Act
    let output = subcommand.output().expect("the subcommand runs");

    // Assert
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("clean-body/src/lib.rs:"));
    assert!(text.contains("  Ledger\n"));
    assert!(text.contains("octopus4rust: "));
}

#[test]
fn main_with_an_unknown_argument_fails_on_standard_error() {
    // Arrange
    let mut subcommand = Command::new(env!("CARGO_BIN_EXE_cargo-octopus4rust"));
    subcommand.arg("--loud");

    // Act
    let output = subcommand.output().expect("the subcommand runs");

    // Assert
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "octopus4rust: unknown argument --loud\n"
    );
}
