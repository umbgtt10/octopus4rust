// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust::model::body::Body;
use octopus4rust::verdict::recorded_body::RecordedBody;
use octopus4rust::verdict::recording::Recording;
use octopus4rust::verdict::thresholds::Thresholds;

const DEFAULTS: Thresholds = Thresholds {
    crossings: Some(6),
    knot: Some(8),
};

fn body() -> Body {
    Body {
        name: String::from("Hub"),
        file: String::from("src/hub.rs"),
        line: 1,
        arms: Vec::new(),
        methods: Vec::new(),
        builder: false,
    }
}

fn figures(crossings: usize, knot: usize) -> BodyFigures {
    BodyFigures {
        crossings,
        knot,
        ..BodyFigures::default()
    }
}

#[test]
fn recorded_of_a_body_the_thresholds_pass_is_none() {
    // Arrange & Act
    let recorded = Recording::new(DEFAULTS).recorded(&body(), &figures(5, 7), false);

    // Assert
    assert_eq!(recorded, None);
}

#[test]
fn recorded_of_a_body_the_thresholds_refuse_holds_its_figures() {
    // Arrange & Act
    let recorded = Recording::new(DEFAULTS).recorded(&body(), &figures(7, 3), false);

    // Assert
    assert_eq!(
        recorded,
        Some(RecordedBody {
            file: String::from("src/hub.rs"),
            name: String::from("Hub"),
            crossings: 7,
            knot: 3,
        })
    );
}
