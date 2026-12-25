// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::body_split::BodySplit;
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

fn groups(groups: &[&[&str]]) -> Vec<Vec<String>> {
    groups
        .iter()
        .map(|group| group.iter().map(|arm| String::from(*arm)).collect())
        .collect()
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

fn part(name: &str, arms: &[&str], methods: Vec<Method>) -> Body {
    Body {
        name: String::from(name),
        arms: arms
            .iter()
            .map(|arm| Arm {
                name: String::from(*arm),
                contract: String::from("Door"),
            })
            .collect(),
        ..body(0, methods)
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
fn applied_gives_a_body_per_group_each_path_kept_to_the_group_s_arms() {
    // Arrange
    let hub = body(
        4,
        vec![
            method("step", vec![path(&[(0, W), (1, W), (2, W)])], &[]),
            method("tick", vec![path(&[(2, W), (3, W)])], &[]),
        ],
    );

    // Act
    let parts = BodySplit::new(&groups(&[&["arm0", "arm1"], &["arm2", "arm3"]])).applied(hub);

    // Assert
    assert_eq!(
        parts,
        Ok(vec![
            part(
                "Hub[arm0, arm1]",
                &["arm0", "arm1"],
                vec![method("step", vec![path(&[(0, W), (1, W)])], &[])]
            ),
            part(
                "Hub[arm2, arm3]",
                &["arm2", "arm3"],
                vec![
                    method("step", vec![path(&[(0, W)])], &[]),
                    method("tick", vec![path(&[(0, W), (1, W)])], &[]),
                ]
            ),
        ])
    );
}

#[test]
fn applied_naming_an_arm_the_body_lacks_fails_naming_it() {
    // Arrange & Act
    let parts = BodySplit::new(&groups(&[&["arm0"], &["clock"]])).applied(body(1, Vec::new()));

    // Assert
    assert_eq!(
        parts,
        Err(EditFailure::UnknownArm {
            name: String::from("clock")
        })
    );
}

#[test]
fn applied_puts_the_methods_touching_no_group_in_the_first_part() {
    // Arrange
    let hub = body(
        2,
        vec![
            method("step", vec![path(&[(0, W)])], &[]),
            method("name", vec![path(&[])], &[]),
            method("tick", vec![path(&[(1, W)])], &[]),
        ],
    );

    // Act
    let parts = BodySplit::new(&groups(&[&["arm0"], &["arm1"]])).applied(hub);

    // Assert
    assert_eq!(
        parts,
        Ok(vec![
            part(
                "Hub[arm0]",
                &["arm0"],
                vec![
                    method("step", vec![path(&[(0, W)])], &[]),
                    method("name", vec![path(&[])], &[]),
                ]
            ),
            part(
                "Hub[arm1]",
                &["arm1"],
                vec![method("tick", vec![path(&[(0, W)])], &[])]
            ),
        ])
    );
}

#[test]
fn applied_shares_an_arm_named_in_no_group_with_every_part_touching_it() {
    // Arrange
    let hub = body(
        3,
        vec![
            method("step", vec![path(&[(2, R), (0, W)])], &[]),
            method("tick", vec![path(&[(2, R), (1, W)])], &[]),
        ],
    );

    // Act
    let parts = BodySplit::new(&groups(&[&["arm0"], &["arm1"]])).applied(hub);

    // Assert
    assert_eq!(
        parts,
        Ok(vec![
            part(
                "Hub[arm0]",
                &["arm0", "arm2"],
                vec![method("step", vec![path(&[(1, R), (0, W)])], &[])]
            ),
            part(
                "Hub[arm1]",
                &["arm1", "arm2"],
                vec![method("tick", vec![path(&[(1, R), (0, W)])], &[])]
            ),
        ])
    );
}

#[test]
fn applied_with_no_group_leaves_the_body_whole() {
    // Arrange
    let hub = body(1, vec![method("step", vec![path(&[(0, W)])], &[])]);

    // Act
    let parts = BodySplit::new(&[]).applied(hub.clone());

    // Assert
    assert_eq!(parts, Ok(vec![hub]));
}
