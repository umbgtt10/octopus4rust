// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::verdict::baseline::Baseline;
use octopus4rust::verdict::recorded_body::RecordedBody;
use octopus4rust_cli::check::baseline::baseline_reading::BaselineReading;
use octopus4rust_cli::failures::run_failure::RunFailure;

#[test]
fn baseline_of_a_file_absent_records_nothing() {
    // Arrange & Act
    let baseline = BaselineReading::new(None).baseline();

    // Assert
    assert_eq!(baseline, Ok(Baseline::default()));
}

#[test]
fn baseline_of_a_file_of_this_version_holds_each_recorded_body() {
    // Arrange
    let text = r#"{"version": 1, "bodies": [{"file": "src/hub.rs", "name": "Hub", "crossings": 9, "knot": 20}]}"#;

    // Act
    let baseline = BaselineReading::new(Some(String::from(text))).baseline();

    // Assert
    assert_eq!(
        baseline,
        Ok(Baseline {
            bodies: vec![RecordedBody {
                file: String::from("src/hub.rs"),
                name: String::from("Hub"),
                crossings: 9,
                knot: 20,
            }],
        })
    );
}

#[test]
fn baseline_of_a_file_that_is_not_json_fails_saying_why() {
    // Arrange & Act
    let baseline = BaselineReading::new(Some(String::from("not json"))).baseline();

    // Assert
    assert_eq!(
        baseline,
        Err(RunFailure::Baseline {
            reason: String::from("expected ident at line 1 column 2"),
        })
    );
}

#[test]
fn baseline_of_an_entry_missing_a_field_or_its_count_fails_saying_so() {
    // Arrange & Act
    let baselines = [
        r#"{"name": "Hub", "crossings": 1, "knot": 1}"#,
        r#"{"file": "src/hub.rs", "name": "Hub", "knot": 1}"#,
        r#"{"file": "src/hub.rs", "name": "Hub", "crossings": 1}"#,
        r#"{"file": "src/hub.rs", "name": "Hub", "crossings": -1, "knot": 1}"#,
    ]
    .map(|entry| {
        BaselineReading::new(Some(format!(r#"{{"version": 1, "bodies": [{entry}]}}"#))).baseline()
    });

    // Assert
    let unread = || {
        Err(RunFailure::Baseline {
            reason: String::from("it holds an entry this release cannot read"),
        })
    };
    assert_eq!(baselines, [unread(), unread(), unread(), unread()]);
}

#[test]
fn baseline_of_another_version_or_an_entry_unread_fails_saying_which() {
    // Arrange & Act
    let baselines = [
        BaselineReading::new(Some(String::from(r#"{"version": 2, "bodies": []}"#))).baseline(),
        BaselineReading::new(Some(String::from(
            r#"{"version": 1, "bodies": [{"file": "src/hub.rs"}]}"#,
        )))
        .baseline(),
    ];

    // Assert
    assert_eq!(
        baselines,
        [
            Err(RunFailure::Baseline {
                reason: String::from("version 2, this release reads version 1"),
            }),
            Err(RunFailure::Baseline {
                reason: String::from("it holds an entry this release cannot read"),
            }),
        ]
    );
}
