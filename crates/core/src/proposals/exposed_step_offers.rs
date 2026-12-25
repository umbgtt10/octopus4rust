// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit::Edit;
use crate::measures::body_measure::BodyMeasure;
use crate::measures::method_kind::MethodKind;
use crate::measures::method_measure::MethodMeasure;
use crate::model::body::Body;
use crate::proposals::offer::Offer;
use crate::proposals::proposal_kind::ProposalKind;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub struct ExposedStepOffers<'a> {
    body: &'a Body,
}

impl<'a> ExposedStepOffers<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn offers(&self) -> Vec<Offer> {
        let measure = BodyMeasure::new(self.body);
        let exposed: Vec<String> = (0..self.body.methods.len())
            .filter(|index| measure.exposed(*index))
            .filter(|index| MethodMeasure::new(self.body, *index).kind() == MethodKind::PassThrough)
            .map(|index| self.body.methods[index].name.clone())
            .collect();
        match exposed.is_empty() {
            true => Vec::new(),
            false => vec![Offer {
                kind: ProposalKind::TestThroughArm,
                edits: exposed
                    .iter()
                    .map(|method| Edit::MoveMethod {
                        method: method.clone(),
                    })
                    .collect(),
                methods: exposed,
                design: false,
            }],
        }
    }
}
