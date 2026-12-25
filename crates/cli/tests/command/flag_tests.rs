// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::command::edit_flag::EditFlag;
use octopus4rust_cli::command::flag::Flag;

#[test]
fn needs_of_each_flag_says_what_follows_it() {
    // Arrange
    let flags = [
        Flag::ManifestPath,
        Flag::Group,
        Flag::Edit(EditFlag::Reaction),
    ];

    // Act
    let needs: Vec<String> = flags.iter().map(|flag| flag.needs()).collect();

    // Assert
    assert_eq!(
        needs,
        vec![
            String::from("--manifest-path needs the path of a manifest"),
            String::from("--group needs arms, comma-separated"),
            String::from("--reaction needs Body::from:to"),
        ]
    );
}

#[test]
fn of_a_word_taking_no_value_is_none() {
    // Arrange
    let word = "--json";

    // Act
    let flag = Flag::of(word);

    // Assert
    assert_eq!(flag, None);
}

#[test]
fn of_each_word_taking_a_value_names_its_flag() {
    // Arrange
    let words = ["--manifest-path", "--group", "--hand-out"];

    // Act
    let flags: Vec<Option<Flag>> = words.iter().map(|word| Flag::of(word)).collect();

    // Assert
    assert_eq!(
        flags,
        vec![
            Some(Flag::ManifestPath),
            Some(Flag::Group),
            Some(Flag::Edit(EditFlag::HandOut)),
        ]
    );
}
