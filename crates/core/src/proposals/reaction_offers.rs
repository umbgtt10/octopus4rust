// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit::Edit;
use crate::edits::write_order::WriteOrder;
use crate::measures::arm_pair::ArmPair;
use crate::measures::body_measure::BodyMeasure;
use crate::model::body::Body;
use crate::proposals::offer::Offer;
use crate::proposals::proposal_kind::ProposalKind;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

pub struct ReactionOffers<'a> {
    body: &'a Body,
}

impl<'a> ReactionOffers<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn offers(&self) -> Vec<Offer> {
        BodyMeasure::new(self.body)
            .pairs()
            .iter()
            .flat_map(|pair| self.directed(pair))
            .collect()
    }

    fn directed(&self, pair: &ArmPair) -> Vec<Offer> {
        let mut found: Vec<(usize, usize, Vec<String>)> =
            [(pair.first, pair.second), (pair.second, pair.first)]
                .into_iter()
                .map(|(from, to)| {
                    let methods: Vec<String> = pair
                        .methods
                        .iter()
                        .map(|index| &self.body.methods[*index])
                        .filter(|method| {
                            method
                                .paths
                                .iter()
                                .any(|path| WriteOrder::new(path).before(from, to))
                        })
                        .map(|method| method.name.clone())
                        .collect();
                    (from, to, methods)
                })
                .filter(|(_, _, methods)| !methods.is_empty())
                .collect();
        found.sort_by_key(|(_, _, methods)| Reverse(methods.len()));
        found
            .into_iter()
            .map(|(from, to, methods)| Offer {
                kind: ProposalKind::NameReaction,
                edits: vec![Edit::Reaction {
                    from: self.body.arms[from].name.clone(),
                    to: self.body.arms[to].name.clone(),
                }],
                methods,
                design: true,
            })
            .collect()
    }
}
