// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::model::access::Access;
use crate::model::method_path::MethodPath;

pub struct WriteOrder<'a> {
    path: &'a MethodPath,
}

impl<'a> WriteOrder<'a> {
    pub fn new(path: &'a MethodPath) -> Self {
        Self { path }
    }

    pub fn before(&self, first: usize, second: usize) -> bool {
        let written = |arm: usize| {
            self.path
                .touches
                .iter()
                .position(|touch| touch.arm == arm && touch.access == Access::Write)
        };
        matches!((written(first), written(second)), (Some(stepped), Some(next)) if stepped < next)
    }
}
