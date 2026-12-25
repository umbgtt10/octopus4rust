// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::walking::effects::body_frame::BodyFrame;
use crate::reading::walking::effects::step_reading::StepReading;
use crate::reading::walking::effects::walked_method::WalkedMethod;
use crate::reading::walking::steps::step_walker::StepWalker;
use std::collections::BTreeMap;
use syn::Block;

pub struct MethodWalker<'a> {
    index: &'a WorkspaceIndex,
    frame: &'a BodyFrame,
    scope: BTreeMap<String, Vec<String>>,
    depth: usize,
}

impl<'a> MethodWalker<'a> {
    pub fn new(
        index: &'a WorkspaceIndex,
        frame: &'a BodyFrame,
        scope: BTreeMap<String, Vec<String>>,
        depth: usize,
    ) -> Self {
        Self {
            index,
            frame,
            scope,
            depth,
        }
    }

    pub fn walk(self, block: &Block) -> WalkedMethod {
        let run = StepWalker::new(self.scope).walk(block);
        StepReading::new(self.index, self.frame, self.depth).read(&run)
    }
}
