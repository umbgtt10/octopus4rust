// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::callers::call_collector::CallCollector;
use crate::reading::index::workspace_index::WorkspaceIndex;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

pub struct CallerIndex {
    calls: BTreeMap<String, BTreeSet<String>>,
}

impl CallerIndex {
    pub fn new(index: &WorkspaceIndex) -> Self {
        Self {
            calls: CallCollector::default().calls(index),
        }
    }

    pub fn called_outside(&self, method: &str, self_type: &str) -> bool {
        self.calls
            .get(method)
            .is_some_and(|callers| callers.iter().any(|caller| caller != self_type))
    }
}
