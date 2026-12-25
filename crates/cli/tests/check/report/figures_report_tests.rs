// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust_cli::check::report::figures_report::FiguresReport;
use serde_json::json;

#[test]
fn value_of_figures_names_each_of_them() {
    // Arrange
    let figures = BodyFigures {
        arms: 1,
        crossings: 2,
        knot: 3,
        pairs: 4,
        methods: 5,
        public: 6,
        joins: 7,
        pass_throughs: 8,
        routes: 9,
        exposed_steps: 10,
        wide_hand_offs: 11,
        reach: 12,
    };

    // Act
    let value = FiguresReport::new(figures).value();

    // Assert
    assert_eq!(
        value,
        json!({
            "arms": 1, "crossings": 2, "knot": 3, "pairs": 4, "methods": 5, "public": 6,
            "joins": 7, "pass_throughs": 8, "routes": 9, "exposed_steps": 10,
            "wide_hand_offs": 11, "reach": 12
        })
    );
}
