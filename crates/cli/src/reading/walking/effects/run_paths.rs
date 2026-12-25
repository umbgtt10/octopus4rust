// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::effects::path_run::PathRun;
use octopus4rust::model::arm_touch::ArmTouch;
use octopus4rust::model::method_path::MethodPath;

pub struct RunPaths<'a> {
    run: &'a PathRun,
}

impl<'a> RunPaths<'a> {
    pub fn new(run: &'a PathRun) -> Self {
        Self { run }
    }

    pub fn paths(&self) -> Vec<MethodPath> {
        self.walks()
            .into_iter()
            .map(|(touches, _)| MethodPath { touches })
            .collect()
    }

    fn through(&self, branch: &PathRun) -> Vec<(Vec<ArmTouch>, bool)> {
        RunPaths::new(branch)
            .walks()
            .into_iter()
            .map(|(touches, exited)| {
                let before = if exited {
                    &self.run.touches[..branch.from]
                } else {
                    self.run.touches.as_slice()
                };
                (
                    before.iter().copied().chain(touches).collect(),
                    exited || self.run.exited,
                )
            })
            .collect()
    }

    fn walks(&self) -> Vec<(Vec<ArmTouch>, bool)> {
        if self.run.branches.is_empty() {
            return vec![(self.run.touches.clone(), self.run.exited)];
        }
        self.run
            .branches
            .iter()
            .flatten()
            .flat_map(|branch| self.through(branch))
            .collect()
    }
}
