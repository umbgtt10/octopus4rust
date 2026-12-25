// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit::Edit;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::helper_call::HelperCall;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use octopus4rust::proposals::narrowing_offers::NarrowingOffers;
use octopus4rust::proposals::offer::Offer;
use octopus4rust::proposals::proposal_kind::ProposalKind;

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
fn offers_for_a_record_handed_whole_narrow_each_method_handing_it() {
    // Arrange
    let mut settle = method("settle", vec![path(&[(1, W)])], &[]);
    settle.helpers = vec![helper("apply", &[0, 1, 2], &[1])];
    let mut replay = method("replay", vec![path(&[(0, W)])], &[]);
    replay.helpers = vec![helper("redo", &[0, 1, 2], &[0])];
    let mut note = method("note", vec![path(&[(2, W)])], &[]);
    note.helpers = vec![helper("record", &[2], &[2])];
    let hub = body(3, vec![settle, replay, note]);

    // Act
    let offers = NarrowingOffers::new(&hub).offers();

    // Assert
    assert_eq!(
        offers,
        vec![Offer {
            kind: ProposalKind::NarrowHandOff,
            edits: vec![
                Edit::Narrow {
                    method: String::from("settle"),
                },
                Edit::Narrow {
                    method: String::from("replay"),
                },
            ],
            methods: names(&["settle", "replay"]),
            design: false,
        }]
    );
}

#[test]
fn offers_of_a_body_handing_no_arm_beyond_those_touched_are_none() {
    // Arrange
    let mut note = method("note", vec![path(&[(0, W)])], &[]);
    note.helpers = vec![helper("record", &[0], &[0])];
    let hub = body(1, vec![note]);

    // Act
    let offers = NarrowingOffers::new(&hub).offers();

    // Assert
    assert_eq!(offers, Vec::new());
}
