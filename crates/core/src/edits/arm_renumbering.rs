// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::model::arm_touch::ArmTouch;
use crate::model::helper_call::HelperCall;
use crate::model::method::Method;
use crate::model::method_path::MethodPath;
use alloc::vec::Vec;

pub struct ArmRenumbering<'a> {
    kept: &'a [usize],
}

impl<'a> ArmRenumbering<'a> {
    pub fn new(kept: &'a [usize]) -> Self {
        Self { kept }
    }

    pub fn methods(&self, methods: Vec<Method>) -> Vec<Method> {
        methods
            .into_iter()
            .map(|method| Method {
                paths: method
                    .paths
                    .into_iter()
                    .map(|path| MethodPath {
                        touches: path
                            .touches
                            .into_iter()
                            .filter_map(|touch| {
                                self.kept
                                    .iter()
                                    .position(|kept| *kept == touch.arm)
                                    .map(|arm| ArmTouch { arm, ..touch })
                            })
                            .collect(),
                    })
                    .collect(),
                helpers: method
                    .helpers
                    .into_iter()
                    .map(|helper| HelperCall {
                        given: self.kept_of(&helper.given),
                        touched: self.kept_of(&helper.touched),
                        ..helper
                    })
                    .filter(|helper| !helper.given.is_empty())
                    .collect(),
                ..method
            })
            .collect()
    }

    fn kept_of(&self, arms: &[usize]) -> Vec<usize> {
        arms.iter()
            .filter_map(|arm| self.kept.iter().position(|kept| kept == arm))
            .collect()
    }
}
