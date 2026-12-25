// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit_failure::EditFailure;
use octopus4rust::edits::hand_off_narrowing::HandOffNarrowing;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::helper_call::HelperCall;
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

fn helper(callee: &str, given: &[usize], touched: &[usize]) -> HelperCall {
    HelperCall {
        callee: String::from(callee),
        given: given.to_vec(),
        touched: touched.to_vec(),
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
fn applied_gives_each_helper_of_the_method_only_the_arms_it_touches() {
    // Arrange
    let mut settle = method("settle", vec![path(&[(1, W)])], &[]);
    settle.helpers = vec![
        helper("apply", &[0, 1, 2], &[1]),
        helper("note", &[0, 2], &[0, 2]),
    ];
    let mut other = method("other", vec![path(&[(0, W)])], &[]);
    other.helpers = vec![helper("record", &[0, 1], &[0])];
    let hub = body(3, vec![settle, other.clone()]);

    // Act
    let narrowed = HandOffNarrowing::new("settle").applied(hub);

    // Assert
    let mut expected = method("settle", vec![path(&[(1, W)])], &[]);
    expected.helpers = vec![
        helper("apply", &[1], &[1]),
        helper("note", &[0, 2], &[0, 2]),
    ];
    assert_eq!(narrowed.map(|body| body.methods), Ok(vec![expected, other]));
}

#[test]
fn applied_to_a_method_the_body_lacks_fails_naming_it() {
    // Arrange
    let hub = body(1, vec![method("settle", vec![path(&[(0, W)])], &[])]);

    // Act
    let narrowed = HandOffNarrowing::new("missing").applied(hub);

    // Assert
    assert_eq!(
        narrowed,
        Err(EditFailure::UnknownMethod {
            name: String::from("missing"),
        })
    );
}
