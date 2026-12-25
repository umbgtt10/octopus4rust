// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProposalKind {
    HandOutReader,
    MoveOntoArm,
    MoveIntoView,
    NameReaction,
    SplitBody,
    OneGroup,
    NarrowHandOff,
    TestThroughArm,
}

impl ProposalKind {
    pub fn code(&self) -> &'static str {
        match self {
            ProposalKind::HandOutReader => "P1",
            ProposalKind::MoveOntoArm | ProposalKind::MoveIntoView => "P2",
            ProposalKind::NameReaction => "P3",
            ProposalKind::SplitBody | ProposalKind::OneGroup => "P4",
            ProposalKind::NarrowHandOff => "P5",
            ProposalKind::TestThroughArm => "P6",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            ProposalKind::HandOutReader => "hand_out_reader",
            ProposalKind::MoveOntoArm => "move_onto_arm",
            ProposalKind::MoveIntoView => "move_into_view",
            ProposalKind::NameReaction => "name_reaction",
            ProposalKind::SplitBody => "split_body",
            ProposalKind::OneGroup => "one_group",
            ProposalKind::NarrowHandOff => "narrow_hand_off",
            ProposalKind::TestThroughArm => "test_through_arm",
        }
    }
}
