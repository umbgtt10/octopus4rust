// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit::Edit;
use crate::measures::body_measure::BodyMeasure;
use crate::model::access::Access;
use crate::model::body::Body;
use crate::proposals::offer::Offer;
use crate::proposals::proposal_kind::ProposalKind;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

const FREQUENT: usize = 2;

pub struct SplitOffers<'a> {
    body: &'a Body,
}

impl<'a> SplitOffers<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn offers(&self) -> Vec<Offer> {
        let groups = self.groups();
        match groups.len() {
            1 if groups[0].len() >= FREQUENT => vec![Offer {
                kind: ProposalKind::OneGroup,
                edits: Vec::new(),
                methods: Vec::new(),
                design: false,
            }],
            count if count >= FREQUENT => vec![Offer {
                kind: ProposalKind::SplitBody,
                edits: vec![Edit::Split {
                    groups: groups
                        .iter()
                        .map(|group| {
                            group
                                .iter()
                                .map(|arm| self.body.arms[*arm].name.clone())
                                .collect::<Vec<String>>()
                        })
                        .collect(),
                }],
                methods: Vec::new(),
                design: true,
            }],
            _ => Vec::new(),
        }
    }

    fn groups(&self) -> Vec<Vec<usize>> {
        let written: Vec<usize> = (0..self.body.arms.len())
            .filter(|arm| {
                self.body
                    .methods
                    .iter()
                    .flat_map(|method| method.paths.iter())
                    .flat_map(|path| path.touches.iter())
                    .any(|touch| touch.arm == *arm && touch.access == Access::Write)
            })
            .collect();
        let mut labels: Vec<usize> = (0..self.body.arms.len()).collect();
        for pair in BodyMeasure::new(self.body)
            .pairs()
            .iter()
            .filter(|pair| pair.methods.len() >= FREQUENT)
        {
            let (kept, merged) = (labels[pair.first], labels[pair.second]);
            labels = labels
                .into_iter()
                .map(|label| if label == merged { kept } else { label })
                .collect();
        }
        let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for arm in written {
            groups.entry(labels[arm]).or_default().push(arm);
        }
        let mut groups: Vec<Vec<usize>> = groups.into_values().collect();
        groups.sort();
        groups
    }
}
