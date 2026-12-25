// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit_failure::EditFailure;
use crate::model::body::Body;
use crate::model::method::Method;
use alloc::string::String;

pub struct MethodMove<'a> {
    method: &'a str,
}

impl<'a> MethodMove<'a> {
    pub fn new(method: &'a str) -> Self {
        Self { method }
    }

    pub fn applied(&self, body: Body) -> Result<Body, EditFailure> {
        if !body.methods.iter().any(|method| method.name == self.method) {
            return Err(EditFailure::UnknownMethod {
                name: String::from(self.method),
            });
        }
        let methods = body
            .methods
            .into_iter()
            .filter(|method| method.name != self.method)
            .map(|method| Method {
                calls: method
                    .calls
                    .into_iter()
                    .filter(|call| call != self.method)
                    .collect(),
                ..method
            })
            .collect();
        Ok(Body { methods, ..body })
    }
}
