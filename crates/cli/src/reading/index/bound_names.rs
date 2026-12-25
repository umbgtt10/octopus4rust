// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::path_name::PathName;
use syn::TypeParamBound;

pub struct BoundNames<'a> {
    bounds: Vec<&'a TypeParamBound>,
}

impl<'a> BoundNames<'a> {
    pub fn new(bounds: impl IntoIterator<Item = &'a TypeParamBound>) -> Self {
        Self {
            bounds: bounds.into_iter().collect(),
        }
    }

    pub fn names(&self) -> Vec<String> {
        self.bounds
            .iter()
            .filter_map(|bound| match bound {
                TypeParamBound::Trait(traited) if traited.maybe.is_none() => {
                    Some(PathName::new(&traited.path).last())
                }
                _ => None,
            })
            .collect()
    }
}
