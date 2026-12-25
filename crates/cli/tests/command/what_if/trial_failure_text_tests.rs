// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit_failure::EditFailure;
use octopus4rust::edits::trial_failure::TrialFailure;
use octopus4rust_cli::command::what_if::trial_failure_text::TrialFailureText;

#[test]
fn reason_of_each_failure_says_what_it_did_not_find() {
    // Arrange
    let failures = [
        TrialFailure::UnknownBody {
            name: String::from("Nowhere"),
        },
        TrialFailure::SharedName {
            name: String::from("Hub"),
            places: vec![String::from("src/a.rs:1"), String::from("src/b.rs:7")],
        },
        TrialFailure::Edit {
            body: String::from("Hub"),
            failure: EditFailure::UnknownMethod {
                name: String::from("settle"),
            },
        },
        TrialFailure::Edit {
            body: String::from("Hub"),
            failure: EditFailure::UnknownArm {
                name: String::from("queue"),
            },
        },
    ];

    // Act
    let reasons = failures
        .each_ref()
        .map(|failure| TrialFailureText::new(failure).reason());

    // Assert
    assert_eq!(
        reasons,
        [
            String::from("no body named Nowhere"),
            String::from("Hub names 2 bodies: src/a.rs:1, src/b.rs:7; name one as Hub@<file>"),
            String::from("Hub has no method settle"),
            String::from("Hub has no arm queue"),
        ]
    );
}
