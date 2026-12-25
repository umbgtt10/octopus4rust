// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::command::failure_text::FailureText;
use octopus4rust_cli::failures::run_failure::RunFailure;

#[test]
fn text_of_each_failure_says_what_failed() {
    // Arrange
    let failures = [
        RunFailure::Arguments {
            reason: String::from("unknown argument --loud"),
        },
        RunFailure::Metadata {
            reason: String::from("no manifest"),
        },
        RunFailure::Unreadable {
            path: String::from("a.rs"),
            reason: String::from("denied"),
        },
        RunFailure::Unparsable {
            path: String::from("b.rs"),
            reason: String::from("expected identifier"),
        },
        RunFailure::Unwritable {
            path: String::from("octopus4rust-baseline.json"),
            reason: String::from("read-only"),
        },
        RunFailure::Config {
            reason: String::from("unknown table limits"),
        },
        RunFailure::Baseline {
            reason: String::from("version 2"),
        },
    ];

    // Act
    let texts: Vec<String> = failures
        .iter()
        .map(|failure| FailureText::new(failure).text())
        .collect();

    // Assert
    assert_eq!(
        texts,
        vec![
            String::from("octopus4rust: unknown argument --loud\n"),
            String::from("octopus4rust: cargo metadata failed: no manifest\n"),
            String::from("octopus4rust: a.rs: denied\n"),
            String::from("octopus4rust: b.rs does not parse: expected identifier\n"),
            String::from("octopus4rust: octopus4rust-baseline.json cannot be written: read-only\n"),
            String::from("octopus4rust: octopus4rust.toml: unknown table limits\n"),
            String::from("octopus4rust: octopus4rust-baseline.json: version 2\n"),
        ]
    );
}
