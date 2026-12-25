// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::body_editor::BodyEditor;
use octopus4rust::edits::edit::Edit;
use octopus4rust::edits::edit_failure::EditFailure;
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

fn hub() -> Body {
    body(
        2,
        vec![
            method("record", vec![path(&[(0, W), (1, W)])], &["store"]),
            method("store", vec![path(&[(0, W)])], &[]),
            method("tick", vec![path(&[(1, W)])], &[]),
        ],
    )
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
fn edited_after_a_split_applies_each_edit_to_the_parts_naming_it() {
    // Arrange
    let edits = [
        Edit::Split {
            groups: vec![vec![String::from("arm0")], vec![String::from("arm1")]],
        },
        Edit::MoveMethod {
            method: String::from("tick"),
        },
    ];

    // Act
    let parts = BodyEditor::new(&hub()).edited(&edits);

    // Assert
    let names: Result<Vec<Vec<String>>, EditFailure> = parts.map(|parts| {
        parts
            .into_iter()
            .map(|part| part.methods.into_iter().map(|method| method.name).collect())
            .collect()
    });
    assert_eq!(
        names,
        Ok(vec![
            vec![String::from("record"), String::from("store")],
            vec![String::from("record")],
        ])
    );
}

#[test]
fn edited_with_a_name_no_part_holds_fails_naming_it() {
    // Arrange
    let edits = [
        Edit::Split {
            groups: vec![vec![String::from("arm0")], vec![String::from("arm1")]],
        },
        Edit::MoveMethod {
            method: String::from("absent"),
        },
    ];

    // Act
    let parts = BodyEditor::new(&hub()).edited(&edits);

    // Assert
    assert_eq!(
        parts,
        Err(EditFailure::UnknownMethod {
            name: String::from("absent")
        })
    );
}

#[test]
fn edited_with_a_narrowing_narrows_the_method_s_helpers() {
    // Arrange
    let mut settle = method("settle", vec![path(&[(1, W)])], &[]);
    settle.helpers = vec![helper("apply", &[0, 1], &[1])];
    let hub = body(2, vec![settle]);
    let edits = [Edit::Narrow {
        method: String::from("settle"),
    }];

    // Act
    let parts = BodyEditor::new(&hub).edited(&edits);

    // Assert
    let mut narrowed = method("settle", vec![path(&[(1, W)])], &[]);
    narrowed.helpers = vec![helper("apply", &[1], &[1])];
    assert_eq!(
        parts.map(|parts| parts
            .into_iter()
            .flat_map(|part| part.methods)
            .collect::<Vec<Method>>()),
        Ok(vec![narrowed])
    );
}

#[test]
fn edited_with_a_reaction_names_it() {
    // Arrange
    let edits = [Edit::Reaction {
        from: String::from("arm0"),
        to: String::from("arm1"),
    }];

    // Act
    let parts = BodyEditor::new(&hub()).edited(&edits);

    // Assert
    let record = parts.map(|parts| parts[0].methods[0].paths.clone());
    assert_eq!(record, Ok(vec![path(&[(0, W)])]));
}

#[test]
fn edited_with_edits_applies_them_in_order() {
    // Arrange
    let edits = [
        Edit::MoveMethod {
            method: String::from("store"),
        },
        Edit::HandOut {
            arm: String::from("arm0"),
        },
    ];

    // Act
    let parts = BodyEditor::new(&hub()).edited(&edits);

    // Assert
    let expected = Body {
        arms: hub().arms[1..].to_vec(),
        ..body(
            2,
            vec![
                method("record", vec![path(&[(0, W)])], &[]),
                method("tick", vec![path(&[(0, W)])], &[]),
            ],
        )
    };
    assert_eq!(parts, Ok(vec![expected]));
}

#[test]
fn edited_with_no_edit_gives_the_body_alone() {
    // Arrange & Act
    let parts = BodyEditor::new(&hub()).edited(&[]);

    // Assert
    assert_eq!(parts, Ok(vec![hub()]));
}
