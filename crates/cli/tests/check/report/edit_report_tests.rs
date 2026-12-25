// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit::Edit;
use octopus4rust_cli::check::report::edit_report::EditReport;
use serde_json::Value;
use serde_json::json;

fn edits() -> [Edit; 5] {
    [
        Edit::MoveMethod {
            method: String::from("put"),
        },
        Edit::HandOut {
            arm: String::from("clock"),
        },
        Edit::Reaction {
            from: String::from("store"),
            to: String::from("clock"),
        },
        Edit::Split {
            groups: vec![
                vec![String::from("store"), String::from("log")],
                vec![String::from("clock")],
            ],
        },
        Edit::Narrow {
            method: String::from("settle"),
        },
    ]
}

#[test]
fn line_of_each_edit_names_its_flag_and_what_it_moves() {
    // Arrange
    let edits = edits();

    // Act
    let lines = edits.each_ref().map(|edit| EditReport::new(edit).line());

    // Assert
    assert_eq!(
        lines,
        [
            String::from("move-method put"),
            String::from("hand-out clock"),
            String::from("reaction store -> clock"),
            String::from("split store, log | clock"),
            String::from("narrow settle"),
        ]
    );
}

#[test]
fn subject_of_each_edit_names_the_arms_it_concerns_or_none() {
    // Arrange
    let edits = edits();

    // Act
    let subjects = edits.each_ref().map(|edit| EditReport::new(edit).subject());

    // Assert
    assert_eq!(
        subjects,
        [
            None,
            Some(String::from("clock")),
            Some(String::from("store -> clock")),
            Some(String::from("store, log | clock")),
            None,
        ]
    );
}

#[test]
fn value_of_each_edit_names_what_it_does_and_to_what() {
    // Arrange
    let edits = edits();

    // Act
    let values: Vec<Value> = edits
        .iter()
        .map(|edit| EditReport::new(edit).value())
        .collect();

    // Assert
    assert_eq!(
        values,
        vec![
            json!({ "move_method": "put" }),
            json!({ "hand_out": "clock" }),
            json!({ "reaction": { "from": "store", "to": "clock" } }),
            json!({ "split": [["store", "log"], ["clock"]] }),
            json!({ "narrow": "settle" }),
        ]
    );
}
