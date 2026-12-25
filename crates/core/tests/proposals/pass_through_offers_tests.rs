// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit::Edit;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use octopus4rust::proposals::offer::Offer;
use octopus4rust::proposals::pass_through_offers::PassThroughOffers;
use octopus4rust::proposals::proposal_kind::ProposalKind;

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

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| String::from(*name)).collect()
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
fn offers_for_pass_throughs_move_writes_onto_the_arm_and_queries_into_a_view() {
    // Arrange
    let hub = body(
        2,
        vec![
            method("put", vec![path(&[(0, W)])], &[]),
            method("peek", vec![path(&[(1, R)])], &[]),
            method("step", vec![path(&[(0, W), (1, W)])], &[]),
            method("total", vec![path(&[(1, R)]), path(&[])], &[]),
        ],
    );

    // Act
    let offers = PassThroughOffers::new(&hub).offers();

    // Assert
    let moves = |kind: ProposalKind, moved: &[&str]| Offer {
        kind,
        edits: moved
            .iter()
            .map(|method| Edit::MoveMethod {
                method: String::from(*method),
            })
            .collect(),
        methods: names(moved),
        design: false,
    };
    assert_eq!(
        offers,
        vec![
            moves(ProposalKind::MoveOntoArm, &["put"]),
            moves(ProposalKind::MoveIntoView, &["peek", "total"]),
        ]
    );
}

#[test]
fn offers_of_a_body_with_no_pass_through_are_none() {
    // Arrange
    let hub = body(2, vec![method("step", vec![path(&[(0, W), (1, W)])], &[])]);

    // Act
    let offers = PassThroughOffers::new(&hub).offers();

    // Assert
    assert_eq!(offers, Vec::new());
}
