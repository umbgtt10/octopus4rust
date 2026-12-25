// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::model::body::Body;
use crate::model::receiver::Receiver;

pub struct CompositionRoot<'a> {
    body: &'a Body,
}

impl<'a> CompositionRoot<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn is_root(&self) -> bool {
        self.body.builder
            || (!self.body.methods.is_empty()
                && self
                    .body
                    .methods
                    .iter()
                    .all(|method| matches!(method.receiver, Receiver::Absent | Receiver::Owned)))
    }
}
