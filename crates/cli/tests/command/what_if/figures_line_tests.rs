// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust_cli::command::what_if::figures_line::FiguresLine;

#[test]
fn line_of_figures_names_the_six_that_steer_a_split() {
    // Arrange
    let figures = BodyFigures {
        arms: 2,
        crossings: 1,
        knot: 4,
        pairs: 1,
        methods: 3,
        reach: 2,
        ..BodyFigures::default()
    };

    // Act
    let line = FiguresLine::new(figures).line();

    // Assert
    assert_eq!(
        line,
        "arms 2   crossings 1   knot 4   pairs 1   methods 3   reach 2"
    );
}
