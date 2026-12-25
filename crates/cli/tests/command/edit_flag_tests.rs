// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::command::edit_flag::EditFlag;

#[test]
fn of_a_word_naming_no_edit_is_none() {
    // Arrange
    let word = "--json";

    // Act
    let flag = EditFlag::of(word);

    // Assert
    assert_eq!(flag, None);
}

#[test]
fn of_each_edit_word_names_its_flag() {
    // Arrange
    let words = [
        "--move-method",
        "--hand-out",
        "--reaction",
        "--split",
        "--narrow",
    ];

    // Act
    let flags: Vec<Option<EditFlag>> = words.iter().map(|word| EditFlag::of(word)).collect();

    // Assert
    assert_eq!(
        flags,
        vec![
            Some(EditFlag::MoveMethod),
            Some(EditFlag::HandOut),
            Some(EditFlag::Reaction),
            Some(EditFlag::Split),
            Some(EditFlag::Narrow),
        ]
    );
}

#[test]
fn shape_of_each_flag_is_what_follows_it() {
    // Arrange
    let flags = [
        EditFlag::MoveMethod,
        EditFlag::HandOut,
        EditFlag::Reaction,
        EditFlag::Split,
        EditFlag::Narrow,
    ];

    // Act
    let shapes: Vec<&str> = flags.iter().map(|flag| flag.shape()).collect();

    // Assert
    assert_eq!(
        shapes,
        vec![
            "Body::method",
            "Body::arm",
            "Body::from:to",
            "Body",
            "Body::method"
        ]
    );
}

#[test]
fn word_of_each_flag_is_its_argument() {
    // Arrange
    let flags = [
        EditFlag::MoveMethod,
        EditFlag::HandOut,
        EditFlag::Reaction,
        EditFlag::Split,
        EditFlag::Narrow,
    ];

    // Act
    let words: Vec<&str> = flags.iter().map(|flag| flag.word()).collect();

    // Assert
    assert_eq!(
        words,
        vec![
            "--move-method",
            "--hand-out",
            "--reaction",
            "--split",
            "--narrow"
        ]
    );
}
