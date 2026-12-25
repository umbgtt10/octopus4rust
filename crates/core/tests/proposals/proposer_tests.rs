// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::body_editor::BodyEditor;
use octopus4rust::measures::body_measure::BodyMeasure;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::body::Body;
use octopus4rust::model::helper_call::HelperCall;
use octopus4rust::model::method::Method;
use octopus4rust::model::method_path::MethodPath;
use octopus4rust::model::receiver::Receiver;
use octopus4rust::proposals::proposal_kind::ProposalKind;
use octopus4rust::proposals::proposer::Proposer;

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

fn hub() -> Body {
    body(
        3,
        vec![
            method("record", vec![path(&[(2, R), (0, W), (1, W)])], &[]),
            method("replay", vec![path(&[(0, W), (2, R), (1, W)])], &[]),
            method("settle", vec![path(&[(1, W), (0, W)])], &[]),
            method("put", vec![path(&[(0, W)])], &[]),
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
fn propose_carries_the_figures_of_each_edited_body() {
    // Arrange
    let hub = hub();

    // Act
    let proposals = Proposer::new(&hub).propose();

    // Assert
    let mismatched: Vec<ProposalKind> = proposals
        .iter()
        .filter(|proposal| {
            let measured: Vec<_> = BodyEditor::new(&hub)
                .edited(&proposal.edits)
                .unwrap_or_default()
                .iter()
                .map(|part| BodyMeasure::new(part).figures())
                .collect();
            measured != proposal.after
                || proposal.knot_after != measured.iter().map(|figures| figures.knot).sum::<usize>()
        })
        .map(|proposal| proposal.kind)
        .collect();
    assert_eq!((proposals.len(), mismatched), (5, Vec::new()));
}

#[test]
fn propose_for_a_wide_hand_off_narrows_it_leaving_the_knot_as_it_was() {
    // Arrange
    let mut settle = method("settle", vec![path(&[(1, W), (0, R)])], &[]);
    settle.helpers = vec![helper("apply", &[0, 1], &[1])];
    let hub = body(2, vec![settle]);

    // Act
    let proposals = Proposer::new(&hub).propose();

    // Assert
    let narrowed: Vec<(ProposalKind, usize, usize)> = proposals
        .iter()
        .map(|proposal| {
            (
                proposal.kind,
                proposal.knot_after,
                proposal
                    .after
                    .iter()
                    .map(|figures| figures.wide_hand_offs)
                    .sum(),
            )
        })
        .collect();
    assert_eq!(narrowed, vec![(ProposalKind::NarrowHandOff, 0, 0)]);
}

#[test]
fn propose_ranks_the_proposals_by_how_far_they_lower_the_knot() {
    // Arrange
    let hub = hub();

    // Act
    let proposals = Proposer::new(&hub).propose();

    // Assert
    let ranked: Vec<(ProposalKind, usize)> = proposals
        .iter()
        .map(|proposal| (proposal.kind, proposal.knot_after))
        .collect();
    assert_eq!(
        ranked,
        vec![
            (ProposalKind::NameReaction, 1),
            (ProposalKind::NameReaction, 2),
            (ProposalKind::HandOutReader, 3),
            (ProposalKind::MoveOntoArm, 3),
            (ProposalKind::OneGroup, 3),
        ]
    );
}
