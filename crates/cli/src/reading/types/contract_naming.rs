// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::types::marker_traits::MARKER_TRAITS;
use crate::reading::types::type_shape::TypeShape;

pub struct ContractNaming<'a> {
    index: &'a WorkspaceIndex,
}

impl<'a> ContractNaming<'a> {
    pub fn new(index: &'a WorkspaceIndex) -> Self {
        Self { index }
    }

    pub fn first(&self, names: Vec<String>) -> TypeShape {
        names
            .into_iter()
            .find(|name| !self.marker(name))
            .map_or(TypeShape::Data, TypeShape::Trait)
    }

    pub fn marker(&self, name: &str) -> bool {
        MARKER_TRAITS.contains(&name)
            || self
                .index
                .trait_named(name)
                .is_some_and(|found| found.methods.is_empty() && found.supertraits.is_empty())
    }
}
