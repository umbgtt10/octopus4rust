// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::arm_lookup::ArmLookup;
use crate::edits::edit_failure::EditFailure;
use crate::edits::write_order::WriteOrder;
use crate::model::access::Access;
use crate::model::arm_touch::ArmTouch;
use crate::model::body::Body;
use crate::model::method::Method;
use crate::model::method_path::MethodPath;
use crate::model::receiver::Receiver;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

const DISPATCH: &str = "dispatch";

pub struct ReactionNaming<'a> {
    from: &'a str,
    to: &'a str,
}

impl<'a> ReactionNaming<'a> {
    pub fn new(from: &'a str, to: &'a str) -> Self {
        Self { from, to }
    }

    pub fn applied(&self, body: Body) -> Result<Body, EditFailure> {
        let lookup = ArmLookup::new(&body.arms);
        let from = lookup.index(self.from)?;
        let to = lookup.index(self.to)?;
        let methods: Vec<Method> = body
            .methods
            .iter()
            .cloned()
            .map(|method| Method {
                paths: method
                    .paths
                    .into_iter()
                    .map(|path| Self::cut(path, from, to))
                    .collect(),
                ..method
            })
            .collect();
        if methods == body.methods {
            return Ok(body);
        }
        Ok(Body {
            methods: Self::dispatched(methods, to),
            ..body
        })
    }

    fn cut(path: MethodPath, from: usize, to: usize) -> MethodPath {
        match WriteOrder::new(&path).before(from, to) {
            true => MethodPath {
                touches: path
                    .touches
                    .into_iter()
                    .filter(|touch| !(touch.arm == to && touch.access == Access::Write))
                    .collect(),
            },
            false => path,
        }
    }

    fn dispatched(methods: Vec<Method>, to: usize) -> Vec<Method> {
        let case = MethodPath {
            touches: vec![ArmTouch {
                arm: to,
                access: Access::Write,
            }],
        };
        let dispatching = methods.iter().any(|method| method.name == DISPATCH);
        let mut methods: Vec<Method> = methods
            .into_iter()
            .map(
                |method| match method.name == DISPATCH && !method.paths.contains(&case) {
                    true => Method {
                        paths: method.paths.into_iter().chain([case.clone()]).collect(),
                        ..method
                    },
                    false => method,
                },
            )
            .collect();
        if !dispatching {
            methods.push(Method {
                name: String::from(DISPATCH),
                line: 0,
                public: false,
                receiver: Receiver::Mutable,
                paths: vec![case],
                calls: Vec::new(),
                called_outside: false,
                unresolved: Vec::new(),
                helpers: Vec::new(),
            });
        }
        methods
    }
}
