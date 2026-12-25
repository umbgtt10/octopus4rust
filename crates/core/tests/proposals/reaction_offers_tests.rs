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
use octopus4rust::proposals::proposal_kind::ProposalKind;
use octopus4rust::proposals::reaction_offers::ReactionOffers;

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
fn offers_for_a_frequent_pair_name_a_reaction_in_the_direction_of_the_calls() {
    // Arrange
    let hub = body(
        3,
        vec![
            method("record", vec![path(&[(0, W), (1, W)])], &[]),
            method("replay", vec![path(&[(0, W), (2, R), (1, W)])], &[]),
            method("settle", vec![path(&[(1, W), (0, W)])], &[]),
        ],
    );

    // Act
    let offers = ReactionOffers::new(&hub).offers();

    // Assert
    let reaction = |from: &str, to: &str, methods: &[&str]| Offer {
        kind: ProposalKind::NameReaction,
        edits: vec![Edit::Reaction {
            from: String::from(from),
            to: String::from(to),
        }],
        methods: names(methods),
        design: true,
    };
    assert_eq!(
        offers,
        vec![
            reaction("arm0", "arm1", &["record", "replay"]),
            reaction("arm1", "arm0", &["settle"]),
        ]
    );
}

#[test]
fn offers_of_a_body_writing_no_two_arms_together_are_none() {
    // Arrange
    let hub = body(
        2,
        vec![method("put", vec![path(&[(0, W)]), path(&[(1, W)])], &[])],
    );

    // Act
    let offers = ReactionOffers::new(&hub).offers();

    // Assert
    assert_eq!(offers, Vec::new());
}
