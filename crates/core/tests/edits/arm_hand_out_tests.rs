// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::arm_hand_out::ArmHandOut;
use octopus4rust::edits::edit_failure::EditFailure;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;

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
fn applied_drops_the_arm_and_its_touches_and_renumbers_the_rest() {
    // Arrange
    let hub = body(
        3,
        vec![method(
            "step",
            vec![path(&[(0, R), (1, W), (2, W)]), path(&[(0, R)])],
            &[],
        )],
    );
    let expected = Body {
        arms: hub.arms[1..].to_vec(),
        ..body(
            3,
            vec![method(
                "step",
                vec![path(&[(0, W), (1, W)]), path(&[])],
                &[],
            )],
        )
    };

    // Act
    let handed = ArmHandOut::new("arm0").applied(hub);

    // Assert
    assert_eq!(handed, Ok(expected));
}

#[test]
fn applied_to_an_arm_the_body_lacks_fails_naming_it() {
    // Arrange & Act
    let handed = ArmHandOut::new("clock").applied(body(1, Vec::new()));

    // Assert
    assert_eq!(
        handed,
        Err(EditFailure::UnknownArm {
            name: String::from("clock")
        })
    );
}
