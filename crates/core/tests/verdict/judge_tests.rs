// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust::model::body::Body;
use octopus4rust::verdict::baseline::Baseline;
use octopus4rust::verdict::figure::Figure;
use octopus4rust::verdict::judge::Judge;
use octopus4rust::verdict::recorded_body::RecordedBody;
use octopus4rust::verdict::refusal::Refusal;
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

fn recorded(crossings: usize, knot: usize) -> Baseline {
    Baseline {
        bodies: vec![RecordedBody {
            file: String::from("src/hub.rs"),
            name: String::from("Hub"),
            crossings,
            knot,
        }],
    }
}

#[test]
fn judge_of_a_body_at_exactly_its_threshold_refuses_it() {
    // Arrange
    let baseline = Baseline::default();

    // Act
    let refusals = Judge::new(DEFAULTS, &baseline).judge(&body(), &figures(6, 8), false);

    // Assert
    assert_eq!(
        refusals,
        vec![
            Refusal::Reached {
                figure: Figure::Crossings,
                value: 6,
                threshold: 6,
            },
            Refusal::Reached {
                figure: Figure::Knot,
                value: 8,
                threshold: 8,
            },
        ]
    );
}

#[test]
fn judge_of_a_body_one_below_its_threshold_passes_it() {
    // Arrange
    let baseline = Baseline::default();

    // Act
    let refusals = Judge::new(DEFAULTS, &baseline).judge(&body(), &figures(5, 7), false);

    // Assert
    assert_eq!(refusals, Vec::new());
}

#[test]
fn judge_of_a_composition_root_ignores_its_crossings() {
    // Arrange
    let baseline = Baseline::default();

    // Act
    let refusals = Judge::new(DEFAULTS, &baseline).judge(&body(), &figures(9, 8), true);

    // Assert
    assert_eq!(
        refusals,
        vec![Refusal::Reached {
            figure: Figure::Knot,
            value: 8,
            threshold: 8,
        }]
    );
}

#[test]
fn judge_of_a_figure_switched_off_never_refuses_it() {
    // Arrange
    let baseline = Baseline::default();
    let thresholds = Thresholds {
        crossings: None,
        knot: Some(8),
    };

    // Act
    let refusals = Judge::new(thresholds, &baseline).judge(&body(), &figures(40, 7), false);

    // Assert
    assert_eq!(refusals, Vec::new());
}

#[test]
fn judge_of_a_recorded_body_with_a_fallen_figure_passes_it() {
    // Arrange
    let baseline = recorded(9, 20);

    // Act
    let refusals = Judge::new(DEFAULTS, &baseline).judge(&body(), &figures(9, 12), false);

    // Assert
    assert_eq!(refusals, Vec::new());
}

#[test]
fn judge_of_a_recorded_body_with_a_risen_figure_refuses_it() {
    // Arrange
    let baseline = recorded(9, 20);

    // Act
    let refusals = Judge::new(DEFAULTS, &baseline).judge(&body(), &figures(10, 20), false);

    // Assert
    assert_eq!(
        refusals,
        vec![Refusal::Risen {
            figure: Figure::Crossings,
            value: 10,
            recorded: 9,
        }]
    );
}

#[test]
fn judge_of_a_recorded_composition_root_ignores_its_crossings() {
    // Arrange
    let baseline = recorded(1, 9);

    // Act
    let refusals = Judge::new(DEFAULTS, &baseline).judge(&body(), &figures(4, 9), true);

    // Assert
    assert_eq!(refusals, Vec::new());
}
