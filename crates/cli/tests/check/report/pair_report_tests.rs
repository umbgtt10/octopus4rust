// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::arm_pair::ArmPair;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use octopus4rust_cli::check::report::pair_report::PairReport;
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
fn line_of_a_pair_names_its_arms_and_its_methods() {
    // Arrange
    let body = ledger();
    let pair = ArmPair {
        first: 0,
        second: 2,
        methods: vec![0, 1, 2, 3],
    };

    // Act
    let line = PairReport::new(&pair, &body).line();

    // Assert
    assert_eq!(line, "store + log   4 methods: record, replay, settle, ...");
}

#[test]
fn value_of_a_pair_names_its_arms_and_every_method() {
    // Arrange
    let body = ledger();
    let pair = ArmPair {
        first: 1,
        second: 0,
        methods: vec![3, 1],
    };

    // Act
    let value = PairReport::new(&pair, &body).value();

    // Assert
    assert_eq!(
        value,
        json!({ "arms": ["clock", "store"], "methods": ["tick", "replay"] })
    );
}
