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
use octopus4rust::proposals::split_offers::SplitOffers;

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
fn offers_for_arms_in_one_group_say_no_split_helps() {
    // Arrange
    let hub = body(
        3,
        vec![
            method("record", vec![path(&[(0, W), (1, W)])], &[]),
            method("replay", vec![path(&[(1, W), (0, W)])], &[]),
            method("settle", vec![path(&[(1, W), (2, W)])], &[]),
            method("tick", vec![path(&[(2, W), (1, W)])], &[]),
        ],
    );

    // Act
    let offers = SplitOffers::new(&hub).offers();

    // Assert
    assert_eq!(
        offers,
        vec![Offer {
            kind: ProposalKind::OneGroup,
            edits: Vec::new(),
            methods: Vec::new(),
            design: false,
        }]
    );
}

#[test]
fn offers_for_arms_in_two_groups_split_the_body() {
    // Arrange
    let hub = body(
        5,
        vec![
            method("record", vec![path(&[(0, W), (1, W)])], &[]),
            method("replay", vec![path(&[(1, W), (0, W)])], &[]),
            method("settle", vec![path(&[(2, W), (3, W), (4, R)])], &[]),
            method("tick", vec![path(&[(3, W), (2, W)])], &[]),
            method("bridge", vec![path(&[(1, W), (2, W)])], &[]),
        ],
    );

    // Act
    let offers = SplitOffers::new(&hub).offers();

    // Assert
    assert_eq!(
        offers,
        vec![Offer {
            kind: ProposalKind::SplitBody,
            edits: vec![Edit::Split {
                groups: vec![names(&["arm0", "arm1"]), names(&["arm2", "arm3"])],
            }],
            methods: Vec::new(),
            design: true,
        }]
    );
}

#[test]
fn offers_of_a_body_writing_one_arm_are_none() {
    // Arrange
    let hub = body(2, vec![method("put", vec![path(&[(0, W), (1, R)])], &[])]);

    // Act
    let offers = SplitOffers::new(&hub).offers();

    // Assert
    assert_eq!(offers, Vec::new());
}
