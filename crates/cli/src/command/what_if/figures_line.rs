// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::body_figures::BodyFigures;

pub struct FiguresLine {
    figures: BodyFigures,
}

impl FiguresLine {
    pub fn new(figures: BodyFigures) -> Self {
        Self { figures }
    }

    pub fn line(&self) -> String {
        let figures = &self.figures;
        format!(
            "arms {}   crossings {}   knot {}   pairs {}   methods {}   reach {}",
            figures.arms,
            figures.crossings,
            figures.knot,
            figures.pairs,
            figures.methods,
            figures.reach,
        )
    }
}
