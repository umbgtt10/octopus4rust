// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::function_entry::FunctionEntry;
use crate::reading::index::impl_entry::ImplEntry;
use crate::reading::index::struct_entry::StructEntry;
use crate::reading::index::trait_entry::TraitEntry;

#[derive(Clone, Default)]
pub struct IndexedItems {
    pub structs: Vec<StructEntry>,
    pub traits: Vec<TraitEntry>,
    pub impls: Vec<ImplEntry>,
    pub functions: Vec<FunctionEntry>,
}
