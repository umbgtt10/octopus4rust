// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit_failure::EditFailure;
use crate::model::arm::Arm;
use alloc::string::String;

pub struct ArmLookup<'a> {
    arms: &'a [Arm],
}

impl<'a> ArmLookup<'a> {
    pub fn new(arms: &'a [Arm]) -> Self {
        Self { arms }
    }

    pub fn index(&self, name: &str) -> Result<usize, EditFailure> {
        self.arms
            .iter()
            .position(|arm| arm.name == name)
            .ok_or_else(|| EditFailure::UnknownArm {
                name: String::from(name),
            })
    }
}
