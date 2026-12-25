// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use syn::Expr;
use syn::Macro;
use syn::Token;
use syn::punctuated::Punctuated;

pub struct MacroArguments<'a> {
    mac: &'a Macro,
}

impl<'a> MacroArguments<'a> {
    pub fn new(mac: &'a Macro) -> Self {
        Self { mac }
    }

    pub fn each(&self, visit: impl FnMut(&Expr)) {
        self.expressions().iter().for_each(visit);
    }

    pub fn expressions(&self) -> Vec<Expr> {
        self.mac
            .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
            .map(|arguments| arguments.into_iter().collect())
            .unwrap_or_default()
    }
}
