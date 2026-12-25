// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::effects::path_run::PathRun;
use crate::reading::walking::effects::run_paths::RunPaths;
use crate::reading::walking::effects::step_effect::StepEffect;
use crate::reading::walking::effects::walked_method::WalkedMethod;

pub struct FollowedRun {
    walked: WalkedMethod,
}

impl FollowedRun {
    pub fn new(walked: WalkedMethod) -> Self {
        Self { walked }
    }

    pub fn effect(self, calls: Vec<String>) -> StepEffect {
        StepEffect {
            followed: Some(
                RunPaths::new(&self.walked.run)
                    .paths()
                    .into_iter()
                    .map(|path| PathRun {
                        touches: path.touches,
                        ..PathRun::default()
                    })
                    .collect(),
            ),
            calls,
            unresolved: self.walked.unresolved,
            ..StepEffect::default()
        }
    }
}
