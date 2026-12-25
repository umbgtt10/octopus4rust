// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use syn::Member;
use syn::Pat;

pub struct PatternBinding<'a> {
    pattern: &'a Pat,
}

impl<'a> PatternBinding<'a> {
    pub fn new(pattern: &'a Pat) -> Self {
        Self { pattern }
    }

    pub fn bindings(&self, chain: Option<Vec<String>>) -> Vec<(String, Vec<String>)> {
        let Some(chain) = chain else {
            return Vec::new();
        };
        match self.pattern {
            Pat::Ident(ident) => vec![(ident.ident.to_string(), chain)],
            Pat::Type(typed) => PatternBinding::new(&typed.pat).bindings(Some(chain)),
            Pat::Reference(reference) => PatternBinding::new(&reference.pat).bindings(Some(chain)),
            Pat::TupleStruct(tuple) if tuple.elems.len() == 1 => tuple
                .elems
                .iter()
                .flat_map(|inner| PatternBinding::new(inner).bindings(Some(chain.clone())))
                .collect(),
            Pat::Struct(fields) => fields
                .fields
                .iter()
                .flat_map(|field| {
                    let name = match &field.member {
                        Member::Named(ident) => ident.to_string(),
                        Member::Unnamed(index) => index.index.to_string(),
                    };
                    let below = chain.iter().cloned().chain([name]).collect();
                    PatternBinding::new(&field.pat).bindings(Some(below))
                })
                .collect(),
            _ => Vec::new(),
        }
    }
}
