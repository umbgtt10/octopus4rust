// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::failures::run_failure::RunFailure;
use octopus4rust_cli::reading::sources::source_parsing::SourceParsing;
use octopus4rust_cli::reading::sources::source_text::SourceText;

fn source(text: &str) -> SourceText {
    SourceText {
        path: String::from("one/src/lib.rs"),
        member: 3,
        text: String::from(text),
    }
}

#[test]
fn parsed_of_rust_keeps_its_path_member_and_items() {
    // Arrange
    let parsing = SourceParsing::new(source("pub struct One;\npub struct Two;\n"));

    // Act
    let parsed = parsing.parsed().expect("the text parses");

    // Assert
    assert_eq!(parsed.path, "one/src/lib.rs");
    assert_eq!(parsed.member, 3);
    assert_eq!(parsed.syntax.items.len(), 2);
}

#[test]
fn parsed_of_text_that_is_not_rust_fails_naming_the_file() {
    // Arrange
    let parsing = SourceParsing::new(source("pub struct {"));

    // Act
    let failure = parsing.parsed();

    // Assert
    assert!(
        matches!(failure, Err(RunFailure::Unparsable { path, .. }) if path == "one/src/lib.rs")
    );
}
