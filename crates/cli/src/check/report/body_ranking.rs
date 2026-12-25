// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::report::placed_proposal::PlacedProposal;
use crate::check::report::ranked_body::RankedBody;
use octopus4rust::measures::body_measure::BodyMeasure;
use octopus4rust::measures::composition_root::CompositionRoot;
use octopus4rust::model::body::Body;
use octopus4rust::proposals::placement::Placement;
use octopus4rust::proposals::proposer::Proposer;
use octopus4rust::verdict::judge::Judge;
use std::cmp::Reverse;
use std::collections::BTreeSet;

pub struct BodyRanking<'a, 'j> {
    bodies: &'a [Body],
    judge: &'j Judge<'j>,
    roots: &'j [String],
    placement: &'j Placement<'j>,
}

impl<'a, 'j> BodyRanking<'a, 'j> {
    pub fn new(
        bodies: &'a [Body],
        judge: &'j Judge<'j>,
        roots: &'j [String],
        placement: &'j Placement<'j>,
    ) -> Self {
        Self {
            bodies,
            judge,
            roots,
            placement,
        }
    }

    pub fn ranked(&self) -> Vec<RankedBody<'a>> {
        let mut ranked: Vec<RankedBody<'a>> = self
            .bodies
            .iter()
            .map(|body| {
                let figures = BodyMeasure::new(body).figures();
                let root = CompositionRoot::new(body).is_root() || self.roots.contains(&body.name);
                RankedBody {
                    body,
                    refusals: self.judge.judge(body, &figures, root),
                    figures,
                    root,
                    unresolved: body
                        .methods
                        .iter()
                        .flat_map(|method| method.unresolved.iter().cloned())
                        .collect::<BTreeSet<String>>()
                        .into_iter()
                        .collect(),
                    pairs: Vec::new(),
                    proposals: Vec::new(),
                }
            })
            .map(|each| match each.refusals.is_empty() {
                true => each,
                false => RankedBody {
                    pairs: BodyMeasure::new(each.body).pairs(),
                    proposals: Proposer::new(each.body)
                        .propose()
                        .into_iter()
                        .map(|proposal| PlacedProposal {
                            placed: self.placement.placed(&each.body.file, &proposal),
                            proposal,
                        })
                        .collect(),
                    ..each
                },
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
