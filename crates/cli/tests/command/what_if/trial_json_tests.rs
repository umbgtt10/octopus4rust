// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit::Edit;
use octopus4rust::edits::edited_body::EditedBody;
use octopus4rust::edits::part_figures::PartFigures;
use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust::model::body::Body;
use octopus4rust_cli::check::report::figures_report::FiguresReport;
use octopus4rust_cli::command::what_if::trial_json::TrialJson;
use serde_json::Value;
use serde_json::from_str;
use serde_json::json;

#[test]
fn text_of_a_trial_gives_each_body_its_edits_and_its_figures() {
    // Arrange
    let hub = Body {
        name: String::from("Hub"),
        file: String::from("src/hub.rs"),
        line: 3,
        arms: Vec::new(),
        methods: Vec::new(),
        builder: false,
    };
    let before = BodyFigures {
        arms: 2,
        crossings: 1,
        knot: 1,
        ..BodyFigures::default()
    };
    let after = BodyFigures {
        arms: 1,
        ..BodyFigures::default()
    };
    let edited = [EditedBody {
        body: &hub,
        edits: vec![Edit::HandOut {
            arm: String::from("log"),
        }],
        before,
        after: vec![PartFigures {
            name: String::from("Hub"),
            figures: after,
        }],
    }];

    // Act
    let text = TrialJson::new(&edited).text();

    // Assert
    let report: Value = from_str(&text).expect("the report is JSON");
    assert_eq!(
        report,
        json!({
            "bodies": [{
                "name": "Hub",
                "file": "src/hub.rs",
                "line": 3,
                "edits": [{ "hand_out": "log" }],
                "before": FiguresReport::new(before).value(),
                "after": [{ "name": "Hub", "figures": FiguresReport::new(after).value() }]
            }],
            "knot_before": 1,
            "knot_after": 0
        })
    );
    assert!(text.ends_with("}\n"));
}
