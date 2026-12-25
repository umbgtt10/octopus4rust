// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::arm_renumbering::ArmRenumbering;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::helper_call::HelperCall;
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
fn methods_keep_the_helpers_given_an_arm_kept_their_arms_numbered_in_their_new_order() {
    // Arrange
    let mut step = method("step", vec![path(&[(2, W)])], &[]);
    step.helpers = vec![
        helper("apply", &[0, 1, 2], &[2]),
        helper("note", &[1], &[1]),
    ];

    // Act
    let methods = ArmRenumbering::new(&[2, 0]).methods(vec![step]);

    // Assert
    let mut kept = method("step", vec![path(&[(0, W)])], &[]);
    kept.helpers = vec![helper("apply", &[1, 0], &[0])];
    assert_eq!(methods, vec![kept]);
}

#[test]
fn methods_keep_the_touches_of_the_arms_kept_numbered_in_their_new_order() {
    // Arrange
    let hub = body(
        3,
        vec![method(
            "step",
            vec![path(&[(0, W), (1, R), (2, W)])],
            &["tick"],
        )],
    );

    // Act
    let methods = ArmRenumbering::new(&[2, 0]).methods(hub.methods);

    // Assert
    assert_eq!(
        methods,
        vec![method("step", vec![path(&[(1, W), (0, W)])], &["tick"])]
    );
}
