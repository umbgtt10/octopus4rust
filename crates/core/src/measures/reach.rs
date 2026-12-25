// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::model::body::Body;
use crate::model::method::Method;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

pub struct Reach<'a> {
    body: &'a Body,
}

impl<'a> Reach<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn of(&self, method: usize) -> BTreeSet<usize> {
        let mut visited = BTreeSet::new();
        let mut reached = BTreeSet::new();
        let mut pending: Vec<&Method> = self.body.methods.get(method).into_iter().collect();
        while let Some(visiting) = pending.pop() {
            if !visited.insert(visiting.name.as_str()) {
                continue;
            }
            reached.extend(
                visiting
                    .paths
                    .iter()
                    .flat_map(|path| path.touches.iter().map(|touch| touch.arm)),
            );
            pending.extend(visiting.calls.iter().filter_map(|name| self.named(name)));
        }
        reached
    }

    fn named(&self, name: &str) -> Option<&'a Method> {
        self.body.methods.iter().find(|method| method.name == name)
    }
}
