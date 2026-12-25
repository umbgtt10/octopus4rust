// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::arm_pair::ArmPair;
use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust::measures::body_measure::BodyMeasure;
use octopus4rust::measures::method_kind::MethodKind;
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
fn figures_of_a_body_count_as_exposed_steps_public_methods_only_the_body_calls() {
    // Arrange
    let mut step = method("step", vec![path(&[(0, W)])], &[]);
    step.called_outside = false;
    let mut unused = method("unused", vec![path(&[(0, W)])], &[]);
    unused.called_outside = false;
    let body = body(
        1,
        vec![
            method("entry", vec![MethodPath::default()], &["step"]),
            step,
            unused,
        ],
    );

    // Act
    let figures = BodyMeasure::new(&body).figures();

    // Assert
    assert_eq!(figures.exposed_steps, 1);
}

#[test]
fn figures_of_a_body_count_every_kind_of_method() {
    // Arrange
    let mut private = method("helper", vec![MethodPath::default()], &[]);
    private.public = false;
    let body = body(
        3,
        vec![
            method("cross", vec![path(&[(0, W), (1, W), (2, W)])], &[]),
            method("cross_again", vec![path(&[(0, W), (1, W)])], &[]),
            method("join", vec![path(&[(0, W), (2, R)])], &[]),
            method("pass", vec![path(&[(2, W)])], &[]),
            method("route", vec![path(&[(0, W)]), path(&[(1, W)])], &[]),
            private,
        ],
    );

    // Act
    let figures = BodyMeasure::new(&body).figures();

    // Assert
    assert_eq!(
        figures,
        BodyFigures {
            arms: 3,
            crossings: 2,
            knot: 3,
            pairs: 3,
            methods: 6,
            public: 5,
            joins: 1,
            pass_throughs: 1,
            routes: 1,
            exposed_steps: 0,
            reach: 3,
        }
    );
}

#[test]
fn figures_of_a_body_with_no_crossing_have_a_knot_of_zero() {
    // Arrange
    let body = body(
        2,
        vec![
            method("left", vec![path(&[(0, W), (1, R)])], &[]),
            method("right", vec![path(&[(1, W)])], &[]),
        ],
    );

    // Act
    let figures = BodyMeasure::new(&body).figures();

    // Assert
    assert_eq!(figures.knot, 0);
    assert_eq!(figures.crossings, 0);
}

#[test]
fn kinds_of_a_body_give_each_method_s_kind_in_order() {
    // Arrange
    let body = body(
        2,
        vec![
            method("cross", vec![path(&[(0, W), (1, W)])], &[]),
            method("own", vec![MethodPath::default()], &[]),
        ],
    );

    // Act
    let kinds = BodyMeasure::new(&body).kinds();

    // Assert
    assert_eq!(kinds, vec![MethodKind::Crossing, MethodKind::Own]);
}

#[test]
fn pairs_of_a_body_are_ranked_by_how_many_methods_write_them() {
    // Arrange
    let body = body(
        3,
        vec![
            method("first", vec![path(&[(0, W), (1, W)])], &[]),
            method("second", vec![path(&[(1, W), (2, W)])], &[]),
            method("third", vec![path(&[(2, W), (1, W)])], &[]),
        ],
    );

    // Act
    let pairs = BodyMeasure::new(&body).pairs();

    // Assert
    let ranked: Vec<(usize, usize, usize)> = pairs
        .iter()
        .map(|pair| (pair.first, pair.second, pair.methods.len()))
        .collect();
    assert_eq!(ranked, vec![(1, 2, 2), (0, 1, 1)]);
}

#[test]
fn pairs_of_a_body_name_the_methods_writing_both_arms() {
    // Arrange
    let body = body(
        3,
        vec![
            method("first", vec![path(&[(0, W), (1, W)])], &[]),
            method(
                "second",
                vec![path(&[(2, W)]), path(&[(1, W), (0, W)])],
                &[],
            ),
            method("third", vec![path(&[(0, W), (2, R)])], &[]),
        ],
    );

    // Act
    let pairs = BodyMeasure::new(&body).pairs();

    // Assert
    assert_eq!(
        pairs,
        vec![ArmPair {
            first: 0,
            second: 1,
            methods: vec![0, 1],
        }]
    );
}
