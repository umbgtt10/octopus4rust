// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit_failure::EditFailure;
use crate::model::body::Body;
use crate::model::helper_call::HelperCall;
use crate::model::method::Method;
use alloc::string::String;

pub struct HandOffNarrowing<'a> {
    method: &'a str,
}

impl<'a> HandOffNarrowing<'a> {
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
            .map(|method| match method.name == self.method {
                true => Method {
                    helpers: method
                        .helpers
                        .into_iter()
                        .map(|helper| HelperCall {
                            given: helper.touched.clone(),
                            ..helper
                        })
                        .collect(),
                    ..method
                },
                false => method,
            })
            .collect();
        Ok(Body { methods, ..body })
    }
}
