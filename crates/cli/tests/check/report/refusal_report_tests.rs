// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::verdict::figure::Figure;
use octopus4rust::verdict::refusal::Refusal;
use octopus4rust_cli::check::report::refusal_report::RefusalReport;
use serde_json::json;

const REACHED: Refusal = Refusal::Reached {
    figure: Figure::Crossings,
    value: 7,
    threshold: 6,
};
const RISEN: Refusal = Refusal::Risen {
    figure: Figure::Knot,
    value: 12,
    recorded: 10,
};

#[test]
fn line_of_a_figure_reaching_its_threshold_names_both() {
    // Arrange & Act
    let line = RefusalReport::new(REACHED).line();

    // Assert
    assert_eq!(line, "crossings 7 reaches the threshold 6");
}

#[test]
fn line_of_a_figure_risen_names_what_was_recorded() {
    // Arrange & Act
    let line = RefusalReport::new(RISEN).line();

    // Assert
    assert_eq!(line, "knot 12 rose from the recorded 10");
}

#[test]
fn value_of_a_figure_reaching_its_threshold_names_both() {
    // Arrange & Act
    let value = RefusalReport::new(REACHED).value();

    // Assert
    assert_eq!(
        value,
        json!({ "figure": "crossings", "value": 7, "threshold": 6 })
    );
}

#[test]
fn value_of_a_figure_risen_names_what_was_recorded() {
    // Arrange & Act
    let value = RefusalReport::new(RISEN).value();

    // Assert
    assert_eq!(
        value,
        json!({ "figure": "knot", "value": 12, "recorded": 10 })
    );
}
