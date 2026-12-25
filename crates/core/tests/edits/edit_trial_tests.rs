// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::body_edit::BodyEdit;
use octopus4rust::edits::edit::Edit;
use octopus4rust::edits::edit_failure::EditFailure;
use octopus4rust::edits::edit_trial::EditTrial;
use octopus4rust::edits::trial_failure::TrialFailure;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;

const W: Access = Access::Write;

fn body(name: &str, file: &str, line: usize, methods: Vec<Method>) -> Body {
    Body {
        name: String::from(name),
        file: String::from(file),
        line,
        arms: ["store", "log"]
            .iter()
            .map(|arm| Arm {
                name: String::from(*arm),
                contract: String::from("Door"),
            })
            .collect(),
        methods,
        builder: false,
    }
}

fn crossing(name: &str, file: &str, line: usize) -> Body {
    body(
        name,
        file,
        line,
        vec![
            method("record", &[(0, W), (1, W)]),
            method("keep", &[(0, W)]),
            method("tick", &[(1, W)]),
        ],
    )
}

fn edit(body: &str, edit: Edit) -> BodyEdit {
    BodyEdit {
        body: String::from(body),
        file: None,
        edit,
    }
}

fn edit_at(body: &str, file: &str, edit: Edit) -> BodyEdit {
    BodyEdit {
        body: String::from(body),
        file: Some(String::from(file)),
        edit,
    }
}

fn hand_out(arm: &str) -> Edit {
    Edit::HandOut {
        arm: String::from(arm),
    }
}

fn method(name: &str, touches: &[(usize, Access)]) -> Method {
    Method {
        name: String::from(name),
        line: 1,
        public: true,
        receiver: Receiver::Mutable,
        paths: vec![MethodPath {
            touches: touches
                .iter()
                .map(|(arm, access)| ArmTouch {
                    arm: *arm,
                    access: *access,
                })
                .collect(),
        }],
        calls: Vec::new(),
        called_outside: true,
        unresolved: Vec::new(),
        helpers: Vec::new(),
    }
}

fn move_method(method: &str) -> Edit {
    Edit::MoveMethod {
        method: String::from(method),
    }
}

#[test]
fn tried_naming_a_body_two_share_fails_listing_their_places() {
    // Arrange
    let bodies = [
        crossing("Hub", "src/a.rs", 1),
        crossing("Hub", "src/b.rs", 7),
    ];

    // Act
    let edited = EditTrial::new(&bodies).tried(&[edit("Hub", hand_out("log"))]);

    // Assert
    assert_eq!(
        edited,
        Err(TrialFailure::SharedName {
            name: String::from("Hub"),
            places: vec![String::from("src/a.rs:1"), String::from("src/b.rs:7")],
        })
    );
}

#[test]
fn tried_naming_a_file_holding_no_body_of_that_name_fails_naming_both() {
    // Arrange
    let bodies = [crossing("Hub", "src/a.rs", 1)];

    // Act
    let edited = EditTrial::new(&bodies).tried(&[edit_at("Hub", "src/c.rs", hand_out("log"))]);

    // Assert
    assert_eq!(
        edited,
        Err(TrialFailure::UnknownBody {
            name: String::from("Hub@src/c.rs")
        })
    );
}

#[test]
fn tried_naming_a_shared_body_with_its_file_measures_that_one() {
    // Arrange
    let bodies = [
        crossing("Hub", "src/a.rs", 1),
        crossing("Hub", "src/b.rs", 7),
    ];

    // Act
    let edited = EditTrial::new(&bodies).tried(&[
        edit_at("Hub", "src/b.rs", hand_out("log")),
        edit_at("Hub", "src/b.rs", move_method("record")),
    ]);

    // Assert
    let edited = edited.expect("the body at src/b.rs takes both edits");
    assert_eq!(
        edited
            .iter()
            .map(|each| (each.body.line, each.edits.len()))
            .collect::<Vec<_>>(),
        vec![(7, 2)]
    );
}

#[test]
fn tried_naming_no_body_fails_naming_it() {
    // Arrange
    let bodies = [crossing("Hub", "src/hub.rs", 3)];

    // Act
    let edited = EditTrial::new(&bodies).tried(&[edit("Nowhere", hand_out("log"))]);

    // Assert
    assert_eq!(
        edited,
        Err(TrialFailure::UnknownBody {
            name: String::from("Nowhere")
        })
    );
}

#[test]
fn tried_with_a_split_measures_the_body_before_and_each_part_after() {
    // Arrange
    let bodies = [crossing("Hub", "src/hub.rs", 3)];
    let split = Edit::Split {
        groups: vec![vec![String::from("store")], vec![String::from("log")]],
    };

    // Act
    let edited = EditTrial::new(&bodies).tried(&[edit("Hub", split.clone())]);

    // Assert
    let edited = edited.expect("the split applies");
    assert_eq!(edited.len(), 1);
    assert_eq!(edited[0].body.file, "src/hub.rs");
    assert_eq!(edited[0].edits, vec![split]);
    assert_eq!(
        (
            edited[0].before.arms,
            edited[0].before.crossings,
            edited[0].before.knot
        ),
        (2, 1, 1)
    );
    assert_eq!(
        edited[0]
            .after
            .iter()
            .map(|part| (
                part.name.as_str(),
                part.figures.arms,
                part.figures.crossings,
                part.figures.knot,
                part.figures.methods
            ))
            .collect::<Vec<_>>(),
        vec![("Hub[store]", 1, 0, 0, 2), ("Hub[log]", 1, 0, 0, 2)]
    );
}

#[test]
fn tried_with_an_edit_the_body_refuses_fails_naming_the_body_and_the_failure() {
    // Arrange
    let bodies = [crossing("Hub", "src/hub.rs", 3)];

    // Act
    let edited = EditTrial::new(&bodies).tried(&[edit("Hub", hand_out("queue"))]);

    // Assert
    assert_eq!(
        edited,
        Err(TrialFailure::Edit {
            body: String::from("Hub"),
            failure: EditFailure::UnknownArm {
                name: String::from("queue")
            },
        })
    );
}

#[test]
fn tried_with_edits_for_two_bodies_measures_each_in_the_order_first_named() {
    // Arrange
    let bodies = [
        crossing("Hub", "src/hub.rs", 3),
        crossing("Ledger", "src/ledger.rs", 9),
    ];
    let edits = [
        edit("Ledger", move_method("record")),
        edit("Hub", hand_out("log")),
        edit("Ledger", move_method("tick")),
    ];

    // Act
    let edited = EditTrial::new(&bodies).tried(&edits);

    // Assert
    let edited = edited.expect("every edit applies");
    assert_eq!(
        edited
            .iter()
            .map(|each| (each.body.name.as_str(), each.edits.clone()))
            .collect::<Vec<_>>(),
        vec![
            ("Ledger", vec![move_method("record"), move_method("tick")]),
            ("Hub", vec![hand_out("log")]),
        ]
    );
    assert_eq!(
        edited
            .iter()
            .map(|each| (
                each.after[0].name.as_str(),
                each.after[0].figures.methods,
                each.after[0].figures.knot
            ))
            .collect::<Vec<_>>(),
        vec![("Ledger", 1, 0), ("Hub", 3, 0)]
    );
}

#[test]
fn tried_with_no_edits_measures_no_body() {
    // Arrange
    let bodies = [crossing("Hub", "src/hub.rs", 3)];

    // Act
    let edited = EditTrial::new(&bodies).tried(&[]);

    // Assert
    assert_eq!(edited, Ok(Vec::new()));
}
