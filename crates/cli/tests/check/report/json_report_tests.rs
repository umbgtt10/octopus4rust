// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::body_measure::BodyMeasure;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use octopus4rust::verdict::figure::Figure;
use octopus4rust::verdict::refusal::Refusal;
use octopus4rust_cli::check::report::json_report::JsonReport;
use octopus4rust_cli::check::report::ranked_body::RankedBody;
use serde_json::Value;
use serde_json::from_str;
use serde_json::json;

fn hub() -> Body {
    Body {
        name: String::from("Hub"),
        file: String::from("one/src/hub.rs"),
        line: 3,
        arms: vec![Arm {
            name: String::from("store"),
            contract: String::from("Store"),
        }],
        methods: vec![Method {
            name: String::from("step"),
            line: 5,
            public: true,
            receiver: Receiver::Mutable,
            paths: vec![MethodPath::default()],
            calls: Vec::new(),
            called_outside: true,
            unresolved: vec![String::from("settle")],
        }],
        builder: false,
    }
}

fn ranked(body: &Body, refusals: Vec<Refusal>) -> RankedBody<'_> {
    RankedBody {
        body,
        figures: BodyMeasure::new(body).figures(),
        root: false,
        unresolved: vec![String::from("settle")],
        refusals,
    }
}

#[test]
fn text_of_a_refused_body_lists_its_refusals_and_counts_the_bodies_refused() {
    // Arrange
    let body = hub();
    let refusals = vec![
        Refusal::Reached {
            figure: Figure::Crossings,
            value: 7,
            threshold: 6,
        },
        Refusal::Risen {
            figure: Figure::Knot,
            value: 12,
            recorded: 10,
        },
    ];

    // Act
    let text = JsonReport::new(&[ranked(&body, refusals)]).text();

    // Assert
    let value: Value = from_str(&text).expect("the report is JSON");
    assert_eq!(
        (&value["bodies"][0]["refused"], &value["refused"]),
        (
            &json!([
                { "figure": "crossings", "value": 7, "threshold": 6 },
                { "figure": "knot", "value": 12, "recorded": 10 }
            ]),
            &json!(1)
        )
    );
}

#[test]
fn text_of_bodies_is_json_naming_each_body_its_figures_and_the_total_knot() {
    // Arrange
    let body = hub();

    // Act
    let text = JsonReport::new(&[ranked(&body, Vec::new())]).text();

    // Assert
    let value: Value = from_str(&text).expect("the report is JSON");
    assert_eq!(
        value,
        json!({
            "bodies": [{
                "name": "Hub",
                "file": "one/src/hub.rs",
                "line": 3,
                "composition_root": false,
                "figures": {
                    "arms": 1, "crossings": 0, "knot": 0, "pairs": 0, "methods": 1, "public": 1,
                    "joins": 0, "pass_throughs": 0, "routes": 0, "exposed_steps": 0, "reach": 0
                },
                "unresolved": ["settle"],
                "refused": []
            }],
            "knot": 0,
            "refused": 0
        })
    );
}
