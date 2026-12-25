// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::arm::Arm;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use octopus4rust_cli::report::json_report::JsonReport;
use serde_json::Value;
use serde_json::from_str;
use serde_json::json;

#[test]
fn text_of_bodies_is_json_naming_each_body_its_figures_and_the_total_knot() {
    // Arrange
    let bodies = vec![Body {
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
    }];

    // Act
    let text = JsonReport::new(&bodies).text();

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
                "unresolved": ["settle"]
            }],
            "knot": 0
        })
    );
}
