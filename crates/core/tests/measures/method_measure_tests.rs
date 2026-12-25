// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::method_kind::MethodKind;
use octopus4rust::measures::method_measure::MethodMeasure;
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
fn all_written_of_a_method_gathers_the_arms_any_of_its_paths_writes() {
    // Arrange
    let body = body(
        3,
        vec![method(
            "step",
            vec![path(&[(0, W), (1, R)]), path(&[(2, W), (0, W)])],
            &[],
        )],
    );

    // Act
    let written = MethodMeasure::new(&body, 0).all_written();

    // Assert
    assert_eq!(written, vec![0, 2]);
}

#[test]
fn kind_of_a_dispatch_writing_one_arm_per_path_is_a_route() {
    // Arrange
    let body = body(
        3,
        vec![method(
            "dispatch",
            vec![path(&[(0, W)]), path(&[(1, W)]), path(&[(2, W)])],
            &[],
        )],
    );

    // Act
    let kind = MethodMeasure::new(&body, 0).kind();

    // Assert
    assert_eq!(kind, MethodKind::Route);
}

#[test]
fn kind_of_a_method_calling_two_methods_each_writing_one_arm_is_a_route() {
    // Arrange
    let body = body(
        2,
        vec![
            method("outer", vec![MethodPath::default()], &["left", "right"]),
            method("left", vec![path(&[(0, W)])], &[]),
            method("right", vec![path(&[(1, W)])], &[]),
        ],
    );

    // Act
    let kind = MethodMeasure::new(&body, 0).kind();

    // Assert
    assert_eq!(kind, MethodKind::Route);
}

#[test]
fn kind_of_a_method_reaching_one_arm_through_the_body_s_calls_is_a_pass_through() {
    // Arrange
    let body = body(
        2,
        vec![
            method("outer", vec![MethodPath::default()], &["inner"]),
            method("inner", vec![path(&[(1, W)])], &[]),
        ],
    );

    // Act
    let kind = MethodMeasure::new(&body, 0).kind();

    // Assert
    assert_eq!(kind, MethodKind::PassThrough);
}

#[test]
fn kind_of_a_method_touching_no_arm_is_own() {
    // Arrange
    let body = body(1, vec![method("count", vec![MethodPath::default()], &[])]);

    // Act
    let kind = MethodMeasure::new(&body, 0).kind();

    // Assert
    assert_eq!(kind, MethodKind::Own);
}

#[test]
fn kind_of_a_path_writing_one_arm_and_reading_another_is_a_join() {
    // Arrange
    let body = body(2, vec![method("step", vec![path(&[(0, W), (1, R)])], &[])]);

    // Act
    let kind = MethodMeasure::new(&body, 0).kind();

    // Assert
    assert_eq!(kind, MethodKind::Join);
}

#[test]
fn kind_of_a_path_writing_two_arms_is_a_crossing() {
    // Arrange
    let body = body(2, vec![method("step", vec![path(&[(0, W), (1, W)])], &[])]);

    // Act
    let kind = MethodMeasure::new(&body, 0).kind();

    // Assert
    assert_eq!(kind, MethodKind::Crossing);
}

#[test]
fn knot_of_a_method_counts_its_most_writing_path_only() {
    // Arrange
    let body = body(
        3,
        vec![method(
            "step",
            vec![path(&[(0, W), (1, W)]), path(&[(0, W), (1, W), (2, W)])],
            &[],
        )],
    );

    // Act
    let knot = MethodMeasure::new(&body, 0).knot();

    // Assert
    assert_eq!(knot, 2);
}

#[test]
fn knot_of_a_path_writing_three_arms_counts_two() {
    // Arrange
    let body = body(
        3,
        vec![method("step", vec![path(&[(0, W), (1, W), (2, W)])], &[])],
    );

    // Act
    let knot = MethodMeasure::new(&body, 0).knot();

    // Assert
    assert_eq!(knot, 2);
}

#[test]
fn only_read_of_a_method_gives_the_arms_it_reads_and_never_writes() {
    // Arrange
    let body = body(
        4,
        vec![method(
            "step",
            vec![path(&[(0, W), (1, R), (3, R)]), path(&[(3, W), (2, R)])],
            &[],
        )],
    );

    // Act
    let read = MethodMeasure::new(&body, 0).only_read();

    // Assert
    assert_eq!(read, vec![1, 2]);
}

#[test]
fn written_of_a_path_writing_one_arm_twice_counts_it_once() {
    // Arrange
    let body = body(2, vec![method("step", vec![path(&[(1, W), (1, W)])], &[])]);

    // Act
    let written = MethodMeasure::new(&body, 0).written();

    // Assert
    assert_eq!(written, vec![1]);
}
