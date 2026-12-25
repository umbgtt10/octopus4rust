// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::report::ranked_body::RankedBody;
use octopus4rust::measures::body_measure::BodyMeasure;
use octopus4rust::measures::composition_root::CompositionRoot;
use octopus4rust::model::body::Body;
use std::cmp::Reverse;
use std::collections::BTreeSet;

pub struct BodyRanking<'a> {
    bodies: &'a [Body],
}

impl<'a> BodyRanking<'a> {
    pub fn new(bodies: &'a [Body]) -> Self {
        Self { bodies }
    }

    pub fn ranked(&self) -> Vec<RankedBody<'a>> {
        let mut ranked: Vec<RankedBody<'a>> = self
            .bodies
            .iter()
            .map(|body| RankedBody {
                body,
                figures: BodyMeasure::new(body).figures(),
                root: CompositionRoot::new(body).is_root(),
                unresolved: body
                    .methods
                    .iter()
                    .flat_map(|method| method.unresolved.iter().cloned())
                    .collect::<BTreeSet<String>>()
                    .into_iter()
                    .collect(),
            })
            .collect();
        ranked.sort_by_key(|each| {
            (
                Reverse(each.figures.knot),
                Reverse(each.figures.crossings),
                each.body.file.clone(),
                each.body.line,
            )
        });
        ranked
    }
}
