// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust::verdict::figure::Figure;
use octopus4rust::verdict::thresholds::Thresholds;

const FIGURES: [Figure; 2] = [Figure::Crossings, Figure::Knot];

#[test]
fn name_of_each_figure_is_its_key() {
    // Arrange & Act
    let names = FIGURES.map(|figure| figure.name());

    // Assert
    assert_eq!(names, ["crossings", "knot"]);
}

#[test]
fn pick_of_each_figure_gives_its_own_count() {
    // Arrange
    let figures = BodyFigures {
        crossings: 3,
        knot: 5,
        ..BodyFigures::default()
    };

    // Act
    let counts = FIGURES.map(|figure| figure.pick(figures.crossings, figures.knot));

    // Assert
    assert_eq!(counts, [3, 5]);
}

#[test]
fn pick_of_each_figure_gives_its_own_threshold_or_none() {
    // Arrange
    let thresholds = Thresholds {
        crossings: Some(6),
        knot: None,
    };

    // Act
    let found = FIGURES.map(|figure| figure.pick(thresholds.crossings, thresholds.knot));

    // Assert
    assert_eq!(found, [Some(6), None]);
}
