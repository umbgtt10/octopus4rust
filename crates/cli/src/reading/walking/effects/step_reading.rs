// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::types::access_reading::AccessReading;
use crate::reading::walking::chains::argument::Argument;
use crate::reading::walking::chains::arm_chains::ArmChains;
use crate::reading::walking::chains::chain_kind::ChainKind;
use crate::reading::walking::effects::body_frame::BodyFrame;
use crate::reading::walking::effects::callee::Callee;
use crate::reading::walking::effects::hand_off::HandOff;
use crate::reading::walking::effects::hand_off_reading::HandOffReading;
use crate::reading::walking::effects::hand_off_resolver::HandOffResolver;
use crate::reading::walking::effects::own_calls::OwnCalls;
use crate::reading::walking::effects::path_run::PathRun;
use crate::reading::walking::effects::run_assembly::RunAssembly;
use crate::reading::walking::effects::run_paths::RunPaths;
use crate::reading::walking::effects::step_effect::StepEffect;
use crate::reading::walking::effects::walked_method::WalkedMethod;
use crate::reading::walking::steps::step::Step;
use crate::reading::walking::steps::step_run::StepRun;
use crate::reading::walking::steps::step_walker::StepWalker;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm_touch::ArmTouch;
use std::collections::BTreeSet;

const DEEPEST: usize = 4;

pub struct StepReading<'a> {
    index: &'a WorkspaceIndex,
    frame: &'a BodyFrame,
    depth: usize,
}

impl<'a> StepReading<'a> {
    pub fn new(index: &'a WorkspaceIndex, frame: &'a BodyFrame, depth: usize) -> Self {
        Self {
            index,
            frame,
            depth,
        }
    }

    pub fn effect(&self, step: &Step) -> StepEffect {
        let own = OwnCalls::new(self.frame);
        match step {
            Step::Call {
                segments,
                arguments,
            } => match own.path(segments) {
                Some(name) => StepEffect {
                    calls: vec![name],
                    ..StepEffect::default()
                },
                None => self.handed(&Callee::Path(segments.clone()), arguments, Vec::new()),
            },
            Step::Method {
                receiver,
                method,
                arguments,
            } => {
                let chain = receiver.as_deref();
                let callee = Callee::Method(method.clone());
                match (
                    chain.and_then(|chain| self.touched(chain, method)),
                    chain.and_then(|chain| own.method(chain, method)),
                ) {
                    (Some(touch), _) => self.handed(&callee, arguments, vec![touch]),
                    (None, Some(name)) => StepEffect {
                        calls: vec![name],
                        ..StepEffect::default()
                    },
                    (None, None) => self.handed(&callee, arguments, Vec::new()),
                }
            }
        }
    }

    pub fn read(&self, run: &StepRun) -> WalkedMethod {
        let mut assembly = RunAssembly::default();
        let mut groups = run.branches.iter().peekable();
        for position in 0..=run.steps.len() {
            while let Some(group) =
                groups.next_if(|group| group.first().is_none_or(|first| first.from <= position))
            {
                assembly.branched(group.iter().map(|branch| self.read(branch)).collect());
            }
            if let Some(step) = run.steps.get(position) {
                assembly.added(self.effect(step));
            }
        }
        assembly.finished(run.exited)
    }

    fn followed(&self, callee: &Callee, arguments: &[Argument]) -> Option<WalkedMethod> {
        let given: Vec<Option<Vec<String>>> = arguments
            .iter()
            .map(|argument| argument.chain.clone())
            .collect();
        let resolved = HandOffResolver::new(self.index, self.frame.member)
            .resolve(callee, &given)
            .filter(|_| self.depth < DEEPEST)?;
        let frame = BodyFrame {
            own: BTreeSet::new(),
            ..self.frame.clone()
        };
        let run = StepWalker::new(resolved.scope).walk(&resolved.block);
        Some(StepReading::new(self.index, &frame, self.depth + 1).read(&run))
    }

    fn handed(
        &self,
        callee: &Callee,
        arguments: &[Argument],
        touched: Vec<ArmTouch>,
    ) -> StepEffect {
        let handed = match HandOffReading::new(&self.frame.arms).read(arguments) {
            HandOff::Nothing => StepEffect::default(),
            HandOff::Lent(touch) => StepEffect {
                touches: vec![touch],
                ..StepEffect::default()
            },
            HandOff::Shared(arms) => match self.followed(callee, arguments) {
                Some(walked) => StepEffect {
                    followed: Some(
                        RunPaths::new(&walked.run)
                            .paths()
                            .into_iter()
                            .map(|path| PathRun {
                                touches: path.touches,
                                ..PathRun::default()
                            })
                            .collect(),
                    ),
                    unresolved: walked.unresolved,
                    ..StepEffect::default()
                },
                None => StepEffect {
                    touches: arms
                        .into_iter()
                        .map(|arm| ArmTouch {
                            arm,
                            access: Access::Write,
                        })
                        .collect(),
                    unresolved: vec![callee.name()],
                    ..StepEffect::default()
                },
            },
        };
        StepEffect {
            touches: touched.into_iter().chain(handed.touches).collect(),
            ..handed
        }
    }

    fn touched(&self, chain: &[String], method: &str) -> Option<ArmTouch> {
        match ArmChains::new(&self.frame.arms).kind(chain) {
            ChainKind::Arm(arm) => Some(ArmTouch {
                arm,
                access: AccessReading::new(self.index, self.frame.member)
                    .access(&self.frame.arms[arm].contract, method),
            }),
            _ => None,
        }
    }
}
