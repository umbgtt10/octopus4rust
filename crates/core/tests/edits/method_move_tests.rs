// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit_failure::EditFailure;
use octopus4rust::edits::method_move::MethodMove;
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

#[test]
fn applied_removes_the_method_and_the_calls_made_to_it() {
    // Arrange
    let hub = body(
        2,
        vec![
            method("record", vec![path(&[(0, W), (1, W)])], &["store"]),
            method("store", vec![path(&[(0, W)])], &[]),
        ],
    );

    // Act
    let moved = MethodMove::new("store").applied(hub);

    // Assert
    assert_eq!(
        moved,
        Ok(body(
            2,
            vec![method("record", vec![path(&[(0, W), (1, W)])], &[])]
        ))
    );
}

#[test]
fn applied_to_a_method_the_body_lacks_fails_naming_it() {
    // Arrange & Act
    let moved = MethodMove::new("absent").applied(body(1, Vec::new()));

    // Assert
    assert_eq!(
        moved,
        Err(EditFailure::UnknownMethod {
            name: String::from("absent")
        })
    );
}
