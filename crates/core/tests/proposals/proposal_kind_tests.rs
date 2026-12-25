// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::proposals::proposal_kind::ProposalKind;

#[test]
fn code_of_each_kind_is_its_proposal_s_number() {
    // Arrange
    let kinds = [
        ProposalKind::HandOutReader,
        ProposalKind::MoveOntoArm,
        ProposalKind::MoveIntoView,
        ProposalKind::NameReaction,
        ProposalKind::SplitBody,
        ProposalKind::OneGroup,
        ProposalKind::NarrowHandOff,
        ProposalKind::TestThroughArm,
    ];

    // Act
    let codes = kinds.map(|kind| kind.code());

    // Assert
    assert_eq!(codes, ["P1", "P2", "P2", "P3", "P4", "P4", "P5", "P6"]);
}

#[test]
fn name_of_each_kind_is_its_name_in_snake_case() {
    // Arrange
    let kinds = [
        ProposalKind::HandOutReader,
        ProposalKind::MoveOntoArm,
        ProposalKind::MoveIntoView,
        ProposalKind::NameReaction,
        ProposalKind::SplitBody,
        ProposalKind::OneGroup,
        ProposalKind::NarrowHandOff,
        ProposalKind::TestThroughArm,
    ];

    // Act
    let names = kinds.map(|kind| kind.name());

    // Assert
    assert_eq!(
        names,
        [
            "hand_out_reader",
            "move_onto_arm",
            "move_into_view",
            "name_reaction",
            "split_body",
            "one_group",
            "narrow_hand_off",
            "test_through_arm",
        ]
    );
}
