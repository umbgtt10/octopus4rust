// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::effects::path_run::PathRun;
use crate::reading::walking::effects::ways::Ways;
use octopus4rust::model::method_path::MethodPath;

pub struct RunPaths<'a> {
    run: &'a PathRun,
}

impl<'a> RunPaths<'a> {
    pub fn new(run: &'a PathRun) -> Self {
        Self { run }
    }

    pub fn paths(&self) -> Vec<MethodPath> {
        self.ways()
            .finished()
            .into_iter()
            .map(|touches| MethodPath { touches })
            .collect()
    }

    fn ways(&self) -> Ways {
        let length = self.run.touches.len();
        let mut ways = Ways::new(vec![(Vec::new(), false)]);
        let mut at = 0;
        for point in &self.run.branches {
            let from = point
                .first()
                .map_or(at, |branch| branch.from)
                .clamp(at, length);
            let branches = point
                .iter()
                .map(|branch| RunPaths::new(branch).ways())
                .collect();
            ways = ways.through(&self.run.touches[at..from], branches);
            at = from;
        }
        ways.ended(&self.run.touches[at..], self.run.exited)
    }
}
