// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::body_editor::BodyEditor;
use crate::measures::body_figures::BodyFigures;
use crate::measures::body_measure::BodyMeasure;
use crate::model::body::Body;
use crate::proposals::exposed_step_offers::ExposedStepOffers;
use crate::proposals::narrowing_offers::NarrowingOffers;
use crate::proposals::offer::Offer;
use crate::proposals::pass_through_offers::PassThroughOffers;
use crate::proposals::proposal::Proposal;
use crate::proposals::reaction_offers::ReactionOffers;
use crate::proposals::reader_offers::ReaderOffers;
use crate::proposals::split_offers::SplitOffers;
use alloc::vec::Vec;
use core::cmp::Reverse;

pub struct Proposer<'a> {
    body: &'a Body,
}

impl<'a> Proposer<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn propose(&self) -> Vec<Proposal> {
        let before = BodyMeasure::new(self.body).figures().knot;
        let offers: Vec<Offer> = [
            ReaderOffers::new(self.body).offers(),
            PassThroughOffers::new(self.body).offers(),
            ReactionOffers::new(self.body).offers(),
            SplitOffers::new(self.body).offers(),
            NarrowingOffers::new(self.body).offers(),
            ExposedStepOffers::new(self.body).offers(),
        ]
        .concat();
        let mut proposals: Vec<Proposal> = offers
            .into_iter()
            .map(|offer| {
                let after: Vec<BodyFigures> = BodyEditor::new(self.body)
                    .edited(&offer.edits)
                    .unwrap_or_default()
                    .iter()
                    .map(|part| BodyMeasure::new(part).figures())
                    .collect();
                Proposal {
                    knot_after: after.iter().map(|figures| figures.knot).sum(),
                    after,
                    kind: offer.kind,
                    edits: offer.edits,
                    methods: offer.methods,
                    design: offer.design,
                }
            })
            .collect();
        proposals.sort_by_key(|proposal| {
            (
                Reverse(before.saturating_sub(proposal.knot_after)),
                proposal.kind,
            )
        });
        proposals
    }
}
