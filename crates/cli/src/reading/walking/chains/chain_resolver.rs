// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::chains::argument::Argument;
use std::collections::BTreeMap;
use syn::Expr;
use syn::Member;
use syn::UnOp;
use syn::punctuated::Punctuated;
use syn::token::Comma;

const UNWRAPPING: [&str; 13] = [
    "as_deref",
    "as_deref_mut",
    "as_mut",
    "as_ref",
    "borrow",
    "borrow_mut",
    "clone",
    "deref",
    "deref_mut",
    "expect",
    "get_mut",
    "lock",
    "unwrap",
];

const SHARED_LENDING: [&str; 2] = ["as_deref", "as_ref"];

pub struct ChainResolver<'a> {
    scope: &'a BTreeMap<String, Vec<String>>,
}

impl<'a> ChainResolver<'a> {
    pub fn new(scope: &'a BTreeMap<String, Vec<String>>) -> Self {
        Self { scope }
    }

    pub fn arguments(&self, arguments: &Punctuated<Expr, Comma>) -> Vec<Argument> {
        arguments
            .iter()
            .map(|argument| Argument {
                chain: self.chain(argument),
                shared: self.shared(argument),
            })
            .collect()
    }

    pub fn chain(&self, expr: &Expr) -> Option<Vec<String>> {
        match expr {
            Expr::Path(path) => path
                .path
                .get_ident()
                .and_then(|ident| self.scope.get(&ident.to_string()).cloned()),
            Expr::Field(field) => self.chain(&field.base).map(|chain| {
                let name = match &field.member {
                    Member::Named(ident) => ident.to_string(),
                    Member::Unnamed(index) => index.index.to_string(),
                };
                chain.into_iter().chain([name]).collect()
            }),
            Expr::Reference(reference) => self.chain(&reference.expr),
            Expr::Paren(paren) => self.chain(&paren.expr),
            Expr::Unary(unary) if matches!(unary.op, UnOp::Deref(_)) => self.chain(&unary.expr),
            Expr::Try(tried) => self.chain(&tried.expr),
            Expr::MethodCall(call) if UNWRAPPING.contains(&call.method.to_string().as_str()) => {
                self.chain(&call.receiver)
            }
            _ => None,
        }
    }

    fn shared(&self, argument: &Expr) -> bool {
        match argument {
            Expr::Reference(reference) => reference.mutability.is_none(),
            Expr::MethodCall(call) => SHARED_LENDING.contains(&call.method.to_string().as_str()),
            _ => false,
        }
    }
}
