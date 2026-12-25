// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit::Edit;
use crate::model::body::Body;
use crate::model::method::Method;
use crate::proposals::offer::Offer;
use crate::proposals::proposal_kind::ProposalKind;
use alloc::vec;
use alloc::vec::Vec;

pub struct NarrowingOffers<'a> {
    body: &'a Body,
}

impl<'a> NarrowingOffers<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn offers(&self) -> Vec<Offer> {
        let handing: Vec<&Method> = self
            .body
            .methods
            .iter()
            .filter(|method| {
                method
                    .helpers
                    .iter()
                    .any(|helper| helper.touched.len() < helper.given.len())
            })
            .collect();
        match handing.is_empty() {
            true => Vec::new(),
            false => vec![Offer {
                kind: ProposalKind::NarrowHandOff,
                edits: handing
                    .iter()
                    .map(|method| Edit::Narrow {
                        method: method.name.clone(),
                    })
                    .collect(),
                methods: handing.iter().map(|method| method.name.clone()).collect(),
                design: false,
            }],
        }
    }
}
