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
use alloc::vec;
use alloc::vec::Vec;

pub struct ReaderOffers<'a> {
    body: &'a Body,
}

impl<'a> ReaderOffers<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn offers(&self) -> Vec<Offer> {
        let crossings: Vec<&Method> = self
            .body
            .methods
            .iter()
            .enumerate()
            .filter(|(index, _)| {
                MethodMeasure::new(self.body, *index).kind() == MethodKind::Crossing
            })
            .map(|(_, method)| method)
            .collect();
        (0..self.body.arms.len())
            .filter(|arm| !self.written(*arm))
            .filter_map(|arm| {
                let met: Vec<&&Method> = crossings
                    .iter()
                    .filter(|method| {
                        method
                            .paths
                            .iter()
                            .flat_map(|path| path.touches.iter())
                            .any(|touch| touch.arm == arm)
                    })
                    .collect();
                (met.len() * 2 > crossings.len()).then(|| Offer {
                    kind: ProposalKind::HandOutReader,
                    edits: vec![Edit::HandOut {
                        arm: self.body.arms[arm].name.clone(),
                    }],
                    methods: met.iter().map(|method| method.name.clone()).collect(),
                    design: false,
                })
            })
            .collect()
    }

    fn written(&self, arm: usize) -> bool {
        self.body
            .methods
            .iter()
            .flat_map(|method| method.paths.iter())
            .flat_map(|path| path.touches.iter())
            .any(|touch| touch.arm == arm && touch.access == Access::Write)
    }
}
