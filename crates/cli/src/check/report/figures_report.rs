// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::body_figures::BodyFigures;
use serde_json::Value;
use serde_json::json;

pub struct FiguresReport {
    figures: BodyFigures,
}

impl FiguresReport {
    pub fn new(figures: BodyFigures) -> Self {
        Self { figures }
    }

    pub fn value(&self) -> Value {
        let figures = &self.figures;
        json!({
            "arms": figures.arms,
            "crossings": figures.crossings,
            "knot": figures.knot,
            "pairs": figures.pairs,
            "methods": figures.methods,
            "public": figures.public,
            "joins": figures.joins,
            "pass_throughs": figures.pass_throughs,
            "routes": figures.routes,
            "exposed_steps": figures.exposed_steps,
            "wide_hand_offs": figures.wide_hand_offs,
            "reach": figures.reach,
        })
    }
}
