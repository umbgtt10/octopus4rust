// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit::Edit;
use crate::measures::method_kind::MethodKind;
use crate::measures::method_measure::MethodMeasure;
use crate::model::access::Access;
use crate::model::body::Body;
use crate::model::method::Method;
use crate::proposals::offer::Offer;
use crate::proposals::proposal_kind::ProposalKind;
use alloc::vec::Vec;

pub struct PassThroughOffers<'a> {
    body: &'a Body,
}

impl<'a> PassThroughOffers<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn offers(&self) -> Vec<Offer> {
        let (writing, reading): (Vec<&Method>, Vec<&Method>) = self
            .body
            .methods
            .iter()
            .enumerate()
            .filter(|(index, _)| {
                MethodMeasure::new(self.body, *index).kind() == MethodKind::PassThrough
            })
            .map(|(_, method)| method)
            .partition(|method| {
                method
                    .paths
                    .iter()
                    .flat_map(|path| path.touches.iter())
                    .any(|touch| touch.access == Access::Write)
            });
        [
            (ProposalKind::MoveOntoArm, writing),
            (ProposalKind::MoveIntoView, reading),
        ]
        .into_iter()
        .filter(|(_, moved)| !moved.is_empty())
        .map(|(kind, moved)| Offer {
            kind,
            edits: moved
                .iter()
                .map(|method| Edit::MoveMethod {
                    method: method.name.clone(),
                })
                .collect(),
            methods: moved.iter().map(|method| method.name.clone()).collect(),
            design: false,
        })
        .collect()
    }
}
