// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::measures::body_figures::BodyFigures;
use crate::model::body::Body;
use crate::verdict::baseline::Baseline;
use crate::verdict::figure::Figure;
use crate::verdict::refusal::Refusal;
use crate::verdict::thresholds::Thresholds;
use alloc::vec::Vec;

pub struct Judge<'a> {
    thresholds: Thresholds,
    baseline: &'a Baseline,
}

impl<'a> Judge<'a> {
    pub fn new(thresholds: Thresholds, baseline: &'a Baseline) -> Self {
        Self {
            thresholds,
            baseline,
        }
    }

    pub fn judge(&self, body: &Body, figures: &BodyFigures, root: bool) -> Vec<Refusal> {
        let judged = [Figure::Crossings, Figure::Knot]
            .into_iter()
            .filter(|figure| !(root && *figure == Figure::Crossings));
        let recorded = self
            .baseline
            .bodies
            .iter()
            .find(|recorded| recorded.file == body.file && recorded.name == body.name);
        judged
            .filter_map(|figure| {
                let value = figure.pick(figures.crossings, figures.knot);
                match recorded {
                    Some(recorded) => {
                        let was = figure.pick(recorded.crossings, recorded.knot);
                        (value > was).then_some(Refusal::Risen {
                            figure,
                            value,
                            recorded: was,
                        })
                    }
                    None => figure
                        .pick(self.thresholds.crossings, self.thresholds.knot)
                        .filter(|threshold| value >= *threshold)
                        .map(|threshold| Refusal::Reached {
                            figure,
                            value,
                            threshold,
                        }),
                }
            })
            .collect()
    }
}
