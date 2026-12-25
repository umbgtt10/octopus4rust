// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::composition_root::CompositionRoot;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;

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

fn with_receiver(name: &str, receiver: Receiver) -> Method {
    let mut made = method(name, vec![path(&[(0, W)])], &[]);
    made.receiver = receiver;
    made
}

#[test]
fn is_root_of_a_body_whose_methods_construct_or_consume_self_is_true() {
    // Arrange
    let body = body(
        1,
        vec![
            with_receiver("new", Receiver::Absent),
            with_receiver("with_store", Receiver::Owned),
        ],
    );

    // Act
    let root = CompositionRoot::new(&body).is_root();

    // Assert
    assert!(root);
}

#[test]
fn is_root_of_a_body_with_a_method_borrowing_self_is_false() {
    // Arrange
    let body = body(
        1,
        vec![
            with_receiver("new", Receiver::Absent),
            with_receiver("total", Receiver::Borrowed),
        ],
    );

    // Act
    let root = CompositionRoot::new(&body).is_root();

    // Assert
    assert!(!root);
}

#[test]
fn is_root_of_a_body_with_no_method_is_false() {
    // Arrange
    let body = body(1, Vec::new());

    // Act
    let root = CompositionRoot::new(&body).is_root();

    // Assert
    assert!(!root);
}

#[test]
fn is_root_of_a_builder_is_true() {
    // Arrange
    let mut built = body(1, vec![with_receiver("step", Receiver::Mutable)]);
    built.builder = true;

    // Act
    let root = CompositionRoot::new(&built).is_root();

    // Assert
    assert!(root);
}
