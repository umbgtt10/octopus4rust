// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::measures::body_figures::BodyFigures;
use crate::model::body::Body;
use crate::verdict::baseline::Baseline;
use crate::verdict::judge::Judge;
use crate::verdict::recorded_body::RecordedBody;
use crate::verdict::thresholds::Thresholds;

pub struct Recording {
    thresholds: Thresholds,
}

impl Recording {
    pub fn new(thresholds: Thresholds) -> Self {
        Self { thresholds }
    }

    pub fn recorded(&self, body: &Body, figures: &BodyFigures, root: bool) -> Option<RecordedBody> {
        let unrecorded = Baseline::default();
        let refused = !Judge::new(self.thresholds, &unrecorded)
            .judge(body, figures, root)
            .is_empty();
        refused.then(|| RecordedBody {
            file: body.file.clone(),
            name: body.name.clone(),
            crossings: figures.crossings,
            knot: figures.knot,
        })
    }
}
