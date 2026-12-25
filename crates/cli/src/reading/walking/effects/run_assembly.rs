// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::effects::path_run::PathRun;
use crate::reading::walking::effects::step_effect::StepEffect;
use crate::reading::walking::effects::walked_method::WalkedMethod;
use octopus4rust::model::helper_call::HelperCall;

#[derive(Default)]
pub struct RunAssembly {
    run: PathRun,
    calls: Vec<String>,
    unresolved: Vec<String>,
    helpers: Vec<HelperCall>,
}

impl RunAssembly {
    pub fn added(&mut self, effect: StepEffect) {
        self.run.touches.extend(effect.touches);
        match effect.followed {
            Some(runs) if runs.len() == 1 => {
                self.run
                    .touches
                    .extend(runs.into_iter().flat_map(|run| run.touches));
            }
            followed => {
                let from = self.run.touches.len();
                self.run.branches.extend(followed.map(|runs| {
                    runs.into_iter()
                        .map(|run| PathRun { from, ..run })
                        .collect()
                }));
            }
        }
        self.called(effect.calls);
        self.unresolved.extend(effect.unresolved);
        self.helpers.extend(effect.helpers);
    }

    pub fn branched(&mut self, walked: Vec<WalkedMethod>) {
        let from = self.run.touches.len();
        let mut runs = Vec::new();
        for method in walked {
            runs.push(PathRun { from, ..method.run });
            self.called(method.calls);
            self.unresolved.extend(method.unresolved);
            self.helpers.extend(method.helpers);
        }
        self.run.branches.push(runs);
    }

    pub fn finished(self, exited: bool) -> WalkedMethod {
        WalkedMethod {
            run: PathRun { exited, ..self.run },
            calls: self.calls,
            unresolved: self.unresolved,
            helpers: self.helpers,
        }
    }

    fn called(&mut self, names: Vec<String>) {
        for name in names {
            if !self.calls.contains(&name) {
                self.calls.push(name);
            }
        }
    }
}
