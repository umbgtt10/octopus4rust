// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit_failure::EditFailure;
use octopus4rust::edits::reaction_naming::ReactionNaming;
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

fn dispatch(paths: Vec<MethodPath>) -> Method {
    Method {
        name: String::from("dispatch"),
        line: 0,
        public: false,
        receiver: Receiver::Mutable,
        paths,
        calls: Vec::new(),
        called_outside: false,
        unresolved: Vec::new(),
        helpers: Vec::new(),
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
fn applied_cuts_the_second_arm_s_writes_from_paths_stepping_the_first_and_dispatches_them() {
    // Arrange
    let hub = body(
        3,
        vec![method(
            "step",
            vec![path(&[(0, W), (2, R), (1, W), (1, R)]), path(&[(1, W)])],
            &[],
        )],
    );

    // Act
    let named = ReactionNaming::new("arm0", "arm1").applied(hub);

    // Assert
    assert_eq!(
        named,
        Ok(body(
            3,
            vec![
                method(
                    "step",
                    vec![path(&[(0, W), (2, R), (1, R)]), path(&[(1, W)])],
                    &[]
                ),
                dispatch(vec![path(&[(1, W)])]),
            ]
        ))
    );
}

#[test]
fn applied_from_an_arm_the_body_lacks_fails_naming_it() {
    // Arrange & Act
    let named = ReactionNaming::new("clock", "arm0").applied(body(1, Vec::new()));

    // Assert
    assert_eq!(
        named,
        Err(EditFailure::UnknownArm {
            name: String::from("clock")
        })
    );
}

#[test]
fn applied_leaves_the_paths_writing_the_second_arm_first() {
    // Arrange
    let hub = body(2, vec![method("step", vec![path(&[(1, W), (0, W)])], &[])]);

    // Act
    let named = ReactionNaming::new("arm0", "arm1").applied(hub.clone());

    // Assert
    assert_eq!(named, Ok(hub));
}

#[test]
fn applied_to_a_body_already_dispatching_adds_its_case_once() {
    // Arrange
    let hub = body(
        3,
        vec![
            method(
                "step",
                vec![path(&[(0, W), (1, W)]), path(&[(0, W), (1, W), (1, W)])],
                &[],
            ),
            dispatch(vec![path(&[(2, W)])]),
        ],
    );

    // Act
    let named = ReactionNaming::new("arm0", "arm1").applied(hub);

    // Assert
    assert_eq!(
        named,
        Ok(body(
            3,
            vec![
                method("step", vec![path(&[(0, W)]), path(&[(0, W)])], &[]),
                dispatch(vec![path(&[(2, W)]), path(&[(1, W)])]),
            ]
        ))
    );
}

#[test]
fn applied_to_an_arm_the_body_lacks_fails_naming_it() {
    // Arrange & Act
    let named = ReactionNaming::new("arm0", "clock").applied(body(1, Vec::new()));

    // Assert
    assert_eq!(
        named,
        Err(EditFailure::UnknownArm {
            name: String::from("clock")
        })
    );
}
