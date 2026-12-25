// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::types::access_reading::AccessReading;
use crate::reading::walking::chains::arm_chains::ArmChains;
use crate::reading::walking::chains::chain_kind::ChainKind;
use crate::reading::walking::effects::body_frame::BodyFrame;
use octopus4rust::model::arm_touch::ArmTouch;

pub struct ArmTouching<'a> {
    index: &'a WorkspaceIndex,
    frame: &'a BodyFrame,
}

impl<'a> ArmTouching<'a> {
    pub fn new(index: &'a WorkspaceIndex, frame: &'a BodyFrame) -> Self {
        Self { index, frame }
    }

    pub fn touch(&self, chain: &[String], method: &str) -> Option<ArmTouch> {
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
