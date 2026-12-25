// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::report::edit_report::EditReport;
use crate::check::report::figures_report::FiguresReport;
use crate::check::report::method_list::MethodList;
use crate::check::report::placed_proposal::PlacedProposal;
use octopus4rust::edits::edit::Edit;
use octopus4rust::proposals::proposal_kind::ProposalKind;
use serde_json::Value;
use serde_json::json;

pub struct ProposalReport<'a> {
    placed: &'a PlacedProposal,
    knot: usize,
}

impl<'a> ProposalReport<'a> {
    pub fn new(placed: &'a PlacedProposal, knot: usize) -> Self {
        Self { placed, knot }
    }

    pub fn lines(&self) -> Vec<String> {
        let proposal = &self.placed.proposal;
        let files = &self.placed.placed.files;
        let decision = match proposal.design {
            true => "design",
            false => "mechanical",
        };
        let past = match self.placed.placed.within {
            true => "",
            false => ", past the placement limits",
        };
        let first = format!(
            "{}  {}   knot {} -> {}   {decision}",
            proposal.kind.code(),
            self.what(),
            self.knot,
            proposal.knot_after
        );
        match files.is_empty() {
            true => vec![first],
            false => vec![first, format!("files {}{past}", files.join(", "))],
        }
    }

    pub fn value(&self) -> Value {
        let proposal = &self.placed.proposal;
        json!({
            "code": proposal.kind.code(),
            "kind": proposal.kind.name(),
            "edits": proposal
                .edits
                .iter()
                .map(|edit| EditReport::new(edit).value())
                .collect::<Vec<Value>>(),
            "methods": proposal.methods,
            "design": proposal.design,
            "knot_before": self.knot,
            "knot_after": proposal.knot_after,
            "after": proposal
                .after
                .iter()
                .map(|figures| FiguresReport::new(*figures).value())
                .collect::<Vec<Value>>(),
            "files": self.placed.placed.files,
            "within": self.placed.placed.within,
        })
    }

    fn what(&self) -> String {
        let methods = MethodList::new(&self.placed.proposal.methods).text();
        let edits = &self.placed.proposal.edits;
        let subject = edits
            .iter()
            .filter_map(|edit| EditReport::new(edit).subject())
            .collect::<Vec<String>>()
            .join(", ");
        let parts: usize = edits
            .iter()
            .map(|edit| match edit {
                Edit::Split { groups } => groups.len(),
                _ => 0,
            })
            .sum();
        match self.placed.proposal.kind {
            ProposalKind::HandOutReader => format!("hand out {subject}, {methods}"),
            ProposalKind::MoveOntoArm => format!("pass-throughs onto their arms, {methods}"),
            ProposalKind::MoveIntoView => format!("queries into a view, {methods}"),
            ProposalKind::NameReaction => format!("reaction {subject}, {methods}"),
            ProposalKind::SplitBody => format!("split into {parts} bodies: {subject}"),
            ProposalKind::OneGroup => String::from("one group: no split would help"),
            ProposalKind::NarrowHandOff => format!("narrow the hand-offs, {methods}"),
            ProposalKind::TestThroughArm => format!("exposed steps through their arms, {methods}"),
        }
    }
}
