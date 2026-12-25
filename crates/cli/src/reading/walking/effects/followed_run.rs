// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::effects::path_run::PathRun;
use crate::reading::walking::effects::run_paths::RunPaths;
use crate::reading::walking::effects::step_effect::StepEffect;
use crate::reading::walking::effects::walked_method::WalkedMethod;
use octopus4rust::model::helper_call::HelperCall;
use std::collections::BTreeSet;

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

    pub fn handed(self, callee: String, given: Vec<usize>) -> StepEffect {
        let effect = self.effect(Vec::new());
        let touched: BTreeSet<usize> = effect
            .followed
            .iter()
            .flatten()
            .flat_map(|run| run.touches.iter().map(|touch| touch.arm))
            .collect();
        StepEffect {
            helpers: vec![HelperCall {
                callee,
                given,
                touched: touched.into_iter().collect(),
            }],
            ..effect
        }
    }
}
