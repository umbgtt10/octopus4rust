// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::arm_lookup::ArmLookup;
use crate::edits::arm_renumbering::ArmRenumbering;
use crate::edits::edit_failure::EditFailure;
use crate::model::body::Body;
use alloc::vec::Vec;

pub struct ArmHandOut<'a> {
    arm: &'a str,
}

impl<'a> ArmHandOut<'a> {
    pub fn new(arm: &'a str) -> Self {
        Self { arm }
    }

    pub fn applied(&self, body: Body) -> Result<Body, EditFailure> {
        let handed = ArmLookup::new(&body.arms).index(self.arm)?;
        let kept: Vec<usize> = (0..body.arms.len()).filter(|arm| *arm != handed).collect();
        Ok(Body {
            arms: kept.iter().map(|arm| body.arms[*arm].clone()).collect(),
            methods: ArmRenumbering::new(&kept).methods(body.methods),
            ..body
        })
    }
}
