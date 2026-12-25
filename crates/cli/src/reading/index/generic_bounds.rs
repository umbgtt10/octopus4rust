// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::bound_names::BoundNames;
use crate::reading::index::type_name::TypeName;
use std::collections::BTreeMap;
use syn::GenericParam;
use syn::Generics;
use syn::WherePredicate;

pub struct GenericBounds<'a> {
    generics: &'a Generics,
}

impl<'a> GenericBounds<'a> {
    pub fn new(generics: &'a Generics) -> Self {
        Self { generics }
    }

    pub fn bounds(&self) -> BTreeMap<String, Vec<String>> {
        let parameters = self
            .generics
            .params
            .iter()
            .filter_map(|parameter| match parameter {
                GenericParam::Type(typed) => Some((
                    typed.ident.to_string(),
                    BoundNames::new(&typed.bounds).names(),
                )),
                _ => None,
            });
        let clauses = self
            .generics
            .where_clause
            .iter()
            .flat_map(|clause| clause.predicates.iter())
            .filter_map(|predicate| match predicate {
                WherePredicate::Type(typed) => TypeName::new(&typed.bounded_ty)
                    .named()
                    .map(|name| (name, BoundNames::new(&typed.bounds).names())),
                _ => None,
            });
        let mut bounds: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (name, traits) in parameters
            .chain(clauses)
            .filter(|(_, traits)| !traits.is_empty())
        {
            bounds.entry(name).or_default().extend(traits);
        }
        bounds
    }
}
