// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::types::access_reading::AccessReading;
use crate::reading::walking::chains::argument::Argument;
use crate::reading::walking::effects::arm_touching::ArmTouching;
use crate::reading::walking::effects::body_frame::BodyFrame;
use crate::reading::walking::effects::callee::Callee;
use crate::reading::walking::effects::followed_run::FollowedRun;
use crate::reading::walking::effects::hand_off::HandOff;
use crate::reading::walking::effects::hand_off_reading::HandOffReading;
use crate::reading::walking::effects::hand_off_resolver::HandOffResolver;
use crate::reading::walking::effects::own_calls::OwnCalls;
use crate::reading::walking::effects::resolved_callee::ResolvedCallee;
use crate::reading::walking::effects::run_assembly::RunAssembly;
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
            } => {
                let callee = Callee::Path(segments.clone());
                match own.path(segments) {
                    Some(name) => self.own_call(name, &callee, arguments),
                    None => self.handed(&callee, arguments, Vec::new()),
                }
            }
            Step::Method {
                receiver,
                method,
                arguments,
            } => {
                let chain = receiver.as_deref();
                let callee = Callee::Method(method.clone());
                match (
                    chain.and_then(|chain| {
                        ArmTouching::new(self.index, self.frame).touch(chain, method)
                    }),
                    chain.and_then(|chain| own.method(chain, method)),
                ) {
                    (Some(touch), _) => self.handed(&callee, arguments, vec![touch]),
                    (None, Some(name)) => self.own_call(name, &callee, arguments),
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

    fn followed(
        &self,
        resolved: Option<ResolvedCallee>,
        frame: &BodyFrame,
    ) -> Option<WalkedMethod> {
        let resolved = resolved.filter(|_| self.depth < DEEPEST)?;
        let run = StepWalker::new(resolved.scope).walk(&resolved.block);
        Some(StepReading::new(self.index, frame, self.depth + 1).read(&run))
    }

    fn given(
        &self,
        callee: &Callee,
        arguments: &[Argument],
        arms: Vec<usize>,
        unresolved: impl Fn(usize) -> Access,
    ) -> StepEffect {
        let given: Vec<Option<Vec<String>>> = arguments
            .iter()
            .map(|argument| argument.chain.clone())
            .collect();
        let resolved = HandOffResolver::new(self.index, self.frame.member).resolve(callee, &given);
        let frame = BodyFrame {
            own: BTreeSet::new(),
            ..self.frame.clone()
        };
        match self.followed(resolved, &frame) {
            Some(walked) => FollowedRun::new(walked).handed(
                callee.name(),
                arms.iter()
                    .copied()
                    .collect::<BTreeSet<usize>>()
                    .into_iter()
                    .collect(),
            ),
            None => StepEffect {
                touches: arms
                    .into_iter()
                    .map(|arm| ArmTouch {
                        arm,
                        access: unresolved(arm),
                    })
                    .collect(),
                unresolved: vec![callee.name()],
                ..StepEffect::default()
            },
        }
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
            HandOff::Shared(arms) => self.given(callee, arguments, arms, |_| Access::Write),
            HandOff::Borrowed(arms) => {
                let reading = AccessReading::new(self.index, self.frame.member);
                self.given(callee, arguments, arms, |arm| {
                    reading.borrowed(&self.frame.arms[arm].contract)
                })
            }
        };
        StepEffect {
            touches: touched.into_iter().chain(handed.touches).collect(),
            ..handed
        }
    }

    fn own_call(&self, name: String, callee: &Callee, arguments: &[Argument]) -> StepEffect {
        let given: Vec<Option<Vec<String>>> = arguments
            .iter()
            .map(|argument| argument.chain.clone())
            .collect();
        let resolved = HandOffResolver::new(self.index, self.frame.member).own(
            &self.frame.self_type,
            callee,
            &given,
        );
        match self.followed(resolved, self.frame) {
            Some(walked) => FollowedRun::new(walked).effect(vec![name]),
            None => StepEffect {
                calls: vec![name],
                ..StepEffect::default()
            },
        }
    }
}
