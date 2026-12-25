// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust_cli::failures::run_failure::RunFailure;
use octopus4rust_cli::workspace::table_reading::TableReading;
use toml::Table;

fn refused(reason: &str) -> RunFailure {
    RunFailure::Config {
        reason: String::from(reason),
    }
}

fn table(text: &str) -> Table {
    text.parse().expect("the case parses")
}

#[test]
fn count_of_a_key_absent_is_its_default_and_of_a_positive_integer_is_it() {
    // Arrange
    let table = table("max_files = 12");
    let reading = TableReading::new("placement", &table);

    // Act
    let counts = [
        reading.count("max_files", 20),
        reading.count("max_subfolders", 5),
    ];

    // Assert
    assert_eq!(counts, [Ok(12), Ok(5)]);
}

#[test]
fn count_of_zero_or_a_word_fails_naming_the_key() {
    // Arrange
    let table = table("max_files = 0\nmax_subfolders = \"five\"");
    let reading = TableReading::new("placement", &table);

    // Act
    let counts = [
        reading.count("max_files", 20),
        reading.count("max_subfolders", 5),
    ];

    // Assert
    assert_eq!(
        counts,
        [
            Err(refused("placement.max_files must be a count of 1 or more")),
            Err(refused(
                "placement.max_subfolders must be a count of 1 or more"
            )),
        ]
    );
}

#[test]
fn known_of_a_table_holding_an_unknown_key_fails_naming_it_and_the_known_ones() {
    // Arrange
    let table = table("crossings = 6\narms = 10");

    // Act
    let known = TableReading::new("refuse_at", &table).known(&["crossings", "knot"]);

    // Assert
    assert_eq!(
        known,
        Err(refused(
            "unknown key refuse_at.arms: the keys of refuse_at are crossings, knot"
        ))
    );
}

#[test]
fn known_of_a_table_holding_only_known_keys_passes() {
    // Arrange
    let table = table("crossings = 6");

    // Act
    let known = TableReading::new("refuse_at", &table).known(&["crossings", "knot"]);

    // Assert
    assert_eq!(known, Ok(()));
}

#[test]
fn names_of_a_key_absent_are_none_and_of_a_list_of_words_are_them() {
    // Arrange
    let table = table("written = [\"Door\", \"Gate\"]");
    let reading = TableReading::new("arms", &table);

    // Act
    let names = [reading.names("written"), reading.names("read")];

    // Assert
    assert_eq!(
        names,
        [
            Ok(vec![String::from("Door"), String::from("Gate")]),
            Ok(Vec::new()),
        ]
    );
}

#[test]
fn names_of_anything_but_a_list_of_words_fail_naming_the_key() {
    // Arrange
    let table = table("written = \"Door\"\nread = [1]");
    let reading = TableReading::new("arms", &table);

    // Act
    let names = [reading.names("written"), reading.names("read")];

    // Assert
    assert_eq!(
        names,
        [
            Err(refused("arms.written must be a list of names")),
            Err(refused("arms.read must be a list of names")),
        ]
    );
}

#[test]
fn threshold_of_a_key_absent_is_its_default_of_a_count_is_it_and_of_false_is_off() {
    // Arrange
    let table = table("crossings = 4\nknot = false");
    let reading = TableReading::new("refuse_at", &table);

    // Act
    let thresholds = [
        reading.threshold("crossings", 6),
        reading.threshold("knot", 8),
        reading.threshold("reach", 3),
    ];

    // Assert
    assert_eq!(thresholds, [Ok(Some(4)), Ok(None), Ok(Some(3))]);
}

#[test]
fn threshold_of_zero_true_or_a_word_fails_naming_the_key() {
    // Arrange
    let table = table("crossings = 0\nknot = true\nreach = \"high\"");
    let reading = TableReading::new("refuse_at", &table);

    // Act
    let thresholds = [
        reading.threshold("crossings", 6),
        reading.threshold("knot", 8),
        reading.threshold("reach", 3),
    ];

    // Assert
    let reason = |key: &str| {
        refused(&format!(
            "refuse_at.{key} must be a count of 1 or more, or false to switch it off"
        ))
    };
    assert_eq!(
        thresholds,
        [
            Err(reason("crossings")),
            Err(reason("knot")),
            Err(reason("reach"))
        ]
    );
}
