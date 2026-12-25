// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::reach::Reach;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use std::collections::BTreeSet;

const R: Access = Access::Read;
const W: Access = Access::Write;

fn body(arms: usize, methods: Vec<Method>) -> Body {
    Body {
        name: String::from("Hub"),
        file: String::from("src/hub.rs"),
        line: 1,
        arms: (0..arms)
            .map(|index| Arm {
                name: format!("arm{index}"),
                contract: String::from("Door"),
            })
            .collect(),
        methods,
        builder: false,
    }
}

fn method(name: &str, paths: Vec<MethodPath>, calls: &[&str]) -> Method {
    Method {
        name: String::from(name),
        line: 1,
        public: true,
        receiver: Receiver::Mutable,
        paths,
        calls: calls.iter().map(|call| String::from(*call)).collect(),
        called_outside: true,
        unresolved: Vec::new(),
        helpers: Vec::new(),
    }
}

fn path(touches: &[(usize, Access)]) -> MethodPath {
    MethodPath {
        touches: touches
            .iter()
            .map(|(arm, access)| ArmTouch {
                arm: *arm,
                access: *access,
            })
            .collect(),
    }
}

#[test]
fn of_a_call_to_no_method_of_the_body_is_ignored() {
    // Arrange
    let body = body(
        1,
        vec![method("step", vec![path(&[(0, W)])], &["elsewhere"])],
    );

    // Act
    let reached = Reach::new(&body).of(0);

    // Assert
    assert_eq!(reached, BTreeSet::from([0]));
}

#[test]
fn of_a_method_follows_the_body_s_own_calls() {
    // Arrange
    let body = body(
        3,
        vec![
            method("outer", vec![path(&[(0, R)])], &["middle"]),
            method("middle", vec![path(&[(1, W)])], &["inner"]),
            method("inner", vec![path(&[(2, W)])], &[]),
        ],
    );

    // Act
    let reached = Reach::new(&body).of(0);

    // Assert
    assert_eq!(reached, BTreeSet::from([0, 1, 2]));
}

#[test]
fn of_methods_calling_each_other_stops_at_the_loop() {
    // Arrange
    let body = body(
        2,
        vec![
            method("ping", vec![path(&[(0, W)])], &["pong"]),
            method("pong", vec![path(&[(1, W)])], &["ping"]),
        ],
    );

    // Act
    let reached = Reach::new(&body).of(0);

    // Assert
    assert_eq!(reached, BTreeSet::from([0, 1]));
}
