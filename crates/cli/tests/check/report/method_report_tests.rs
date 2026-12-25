// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use octopus4rust_cli::check::report::method_report::MethodReport;
use serde_json::json;

fn ledger() -> Body {
    Body {
        name: String::from("Ledger"),
        file: String::from("one/src/lib.rs"),
        line: 4,
        arms: ["store", "clock", "log"]
            .iter()
            .map(|name| Arm {
                name: String::from(*name),
                contract: String::from("Door"),
            })
            .collect(),
        methods: ["record", "replay", "settle", "tick"]
            .iter()
            .enumerate()
            .map(|(at, name)| Method {
                name: String::from(*name),
                line: 7 + at,
                public: true,
                receiver: Receiver::Mutable,
                paths: vec![
                    MethodPath {
                        touches: vec![
                            ArmTouch {
                                arm: 0,
                                access: Access::Write,
                            },
                            ArmTouch {
                                arm: 1,
                                access: Access::Read,
                            },
                        ],
                    },
                    MethodPath {
                        touches: vec![ArmTouch {
                            arm: 0,
                            access: Access::Write,
                        }],
                    },
                ],
                calls: Vec::new(),
                called_outside: true,
                unresolved: Vec::new(),
                helpers: Vec::new(),
            })
            .collect(),
        builder: false,
    }
}

#[test]
fn value_of_a_method_names_its_kind_the_arms_it_writes_and_reads_its_reach_and_line() {
    // Arrange
    let body = ledger();

    // Act
    let value = MethodReport::new(&body, 1).value();

    // Assert
    assert_eq!(
        value,
        json!({
            "name": "replay", "line": 8, "kind": "join",
            "writes": ["store"], "reads": ["clock"], "reach": 2
        })
    );
}

#[test]
fn value_of_each_kind_of_method_names_it() {
    // Arrange
    let write = |arm: usize| ArmTouch {
        arm,
        access: Access::Write,
    };
    let base = ledger();
    let paths = [
        vec![MethodPath {
            touches: vec![write(0), write(1)],
        }],
        vec![MethodPath {
            touches: vec![write(0)],
        }],
        vec![
            MethodPath {
                touches: vec![write(0)],
            },
            MethodPath {
                touches: vec![write(1)],
            },
        ],
        vec![MethodPath::default()],
    ];
    let bodies = paths.map(|paths| Body {
        methods: vec![Method {
            paths,
            ..base.methods[0].clone()
        }],
        ..base.clone()
    });

    // Act
    let kinds = bodies
        .iter()
        .map(|body| MethodReport::new(body, 0).value()["kind"].clone())
        .collect::<Vec<_>>();

    // Assert
    assert_eq!(
        kinds,
        vec![
            json!("crossing"),
            json!("pass_through"),
            json!("route"),
            json!("own")
        ]
    );
}
