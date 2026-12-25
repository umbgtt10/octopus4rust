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
use octopus4rust_cli::report::body_ranking::BodyRanking;

fn body(name: &str, file: &str, line: usize, methods: Vec<Method>) -> Body {
    Body {
        name: String::from(name),
        file: String::from(file),
        line,
        arms: (0..3)
            .map(|arm| Arm {
                name: format!("arm{arm}"),
                contract: String::from("Door"),
            })
            .collect(),
        methods,
        builder: false,
    }
}

fn method(name: &str, writes: &[usize], unresolved: &[&str], receiver: Receiver) -> Method {
    Method {
        name: String::from(name),
        line: 1,
        public: true,
        receiver,
        paths: vec![MethodPath {
            touches: writes
                .iter()
                .map(|arm| ArmTouch {
                    arm: *arm,
                    access: Access::Write,
                })
                .collect(),
        }],
        calls: Vec::new(),
        called_outside: true,
        unresolved: unresolved.iter().map(|name| String::from(*name)).collect(),
    }
}

#[test]
fn ranked_bodies_carry_their_figures_whether_they_are_roots_and_their_unresolved_hand_offs() {
    // Arrange
    let bodies = vec![body(
        "Builder",
        "a.rs",
        1,
        vec![
            method("new", &[0, 1], &["settle", "apply"], Receiver::Absent),
            method("build", &[], &["settle"], Receiver::Owned),
        ],
    )];

    // Act
    let ranked = BodyRanking::new(&bodies).ranked().remove(0);

    // Assert
    assert_eq!((ranked.figures.knot, ranked.figures.crossings), (1, 1));
    assert!(ranked.root);
    assert_eq!(
        ranked.unresolved,
        vec![String::from("apply"), String::from("settle")]
    );
}

#[test]
fn ranked_bodies_come_by_knot_then_crossings_then_place() {
    // Arrange
    let bodies = vec![
        body(
            "Low",
            "a.rs",
            1,
            vec![method("m", &[0], &[], Receiver::Mutable)],
        ),
        body(
            "Second",
            "b.rs",
            9,
            vec![method("m", &[0, 1], &[], Receiver::Mutable)],
        ),
        body(
            "First",
            "b.rs",
            2,
            vec![method("m", &[0, 1], &[], Receiver::Mutable)],
        ),
        body(
            "Top",
            "c.rs",
            1,
            vec![method("m", &[0, 1, 2], &[], Receiver::Mutable)],
        ),
    ];

    // Act
    let names: Vec<String> = BodyRanking::new(&bodies)
        .ranked()
        .iter()
        .map(|ranked| ranked.body.name.clone())
        .collect();

    // Assert
    assert_eq!(names, vec!["Top", "First", "Second", "Low"]);
}
