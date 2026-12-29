// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::arm_touch::ArmTouch;

type Walk = (Vec<ArmTouch>, bool);

pub struct Ways {
    walks: Vec<Walk>,
}

impl Ways {
    pub fn new(walks: Vec<Walk>) -> Self {
        Self { walks }
    }

    pub fn ended(self, rest: &[ArmTouch], exited: bool) -> Self {
        let walks = self
            .walks
            .into_iter()
            .map(|(touches, gone)| match gone {
                true => (touches, true),
                false => (Self::joined(&touches, rest), exited),
            })
            .collect();
        Self { walks }.pruned()
    }

    pub fn finished(self) -> Vec<Vec<ArmTouch>> {
        let walks = self
            .walks
            .into_iter()
            .map(|(touches, _)| (touches, true))
            .collect();
        Self { walks }
            .pruned()
            .walks
            .into_iter()
            .map(|(touches, _)| touches)
            .collect()
    }

    pub fn pruned(self) -> Self {
        let walks = &self.walks;
        let kept = walks
            .iter()
            .enumerate()
            .filter(|(index, walk)| {
                !walks.iter().enumerate().any(|(other, wider)| {
                    other != *index && Self::covers(wider, walk, other < *index)
                })
            })
            .map(|(_, walk)| walk.clone())
            .collect();
        Self { walks: kept }
    }

    pub fn through(self, between: &[ArmTouch], point: Vec<Ways>) -> Self {
        let walks = self
            .walks
            .into_iter()
            .flat_map(|(touches, exited)| match exited {
                true => vec![(touches, true)],
                false => {
                    let before = Self::joined(&touches, between);
                    point
                        .iter()
                        .flat_map(|branch| branch.walks.iter())
                        .map(|(more, gone)| (Self::joined(&before, more), *gone))
                        .collect()
                }
            })
            .collect();
        Self { walks }.pruned()
    }

    pub fn walks(self) -> Vec<Walk> {
        self.walks
    }

    fn covers(wider: &Walk, walk: &Walk, earlier: bool) -> bool {
        let within = walk.0.iter().all(|touch| wider.0.contains(touch));
        let alike = within && wider.0.iter().all(|touch| walk.0.contains(touch));
        within && (walk.1 || !wider.1) && (!alike || walk.1 != wider.1 || earlier)
    }

    fn joined(touches: &[ArmTouch], more: &[ArmTouch]) -> Vec<ArmTouch> {
        touches.iter().chain(more).copied().collect()
    }
}
