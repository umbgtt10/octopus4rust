// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::function_entry::FunctionEntry;
use crate::reading::index::impl_entry::ImplEntry;
use crate::reading::index::indexed_items::IndexedItems;
use crate::reading::index::interior_types::InteriorTypes;
use crate::reading::index::item_collector::ItemCollector;
use crate::reading::index::struct_entry::StructEntry;
use crate::reading::index::trait_entry::TraitEntry;
use crate::reading::sources::parsed_source::ParsedSource;
use octopus4rust::model::access::Access;
use std::collections::BTreeMap;
use syn::ImplItemFn;

pub struct WorkspaceIndex {
    items: IndexedItems,
    traits: BTreeMap<String, TraitEntry>,
    taken: BTreeMap<String, Access>,
}

impl WorkspaceIndex {
    pub fn new(sources: &[ParsedSource]) -> Self {
        let mut items = IndexedItems::default();
        let mut traits = BTreeMap::new();
        for source in sources {
            let found =
                ItemCollector::new(source.path.clone(), source.member).items(&source.syntax);
            items.structs.extend(found.structs);
            items.impls.extend(found.impls);
            items.functions.extend(found.functions);
            for entry in found.traits {
                traits.entry(entry.name.clone()).or_insert(entry);
            }
        }
        Self {
            items,
            traits,
            taken: BTreeMap::new(),
        }
    }

    pub fn assoc_named(&self, type_name: &str, name: &str, member: usize) -> Option<&ImplItemFn> {
        self.impls_of(type_name, member)
            .into_iter()
            .flat_map(|entry| entry.methods.iter())
            .find(|function| function.sig.ident == name)
    }

    pub fn behaves(&self, name: &str, member: usize) -> bool {
        self.impls_of(name, member).iter().any(|entry| {
            !entry.methods.is_empty()
                && entry
                    .trait_name
                    .as_ref()
                    .is_none_or(|traited| self.trait_named(traited).is_some())
        })
    }

    pub fn function_named(&self, name: &str, member: usize) -> Option<&FunctionEntry> {
        let mut found = self
            .items
            .functions
            .iter()
            .filter(|entry| entry.member == member && entry.name == name);
        found.next().filter(|_| found.next().is_none())
    }

    pub fn functions(&self) -> &[FunctionEntry] {
        &self.items.functions
    }

    pub fn impls(&self) -> &[ImplEntry] {
        &self.items.impls
    }

    pub fn impls_of(&self, name: &str, member: usize) -> Vec<&ImplEntry> {
        self.items
            .impls
            .iter()
            .filter(|entry| entry.member == member && entry.self_type == name)
            .collect()
    }

    pub fn interior(&self, name: &str) -> bool {
        let held = |type_name: &str| {
            self.items
                .structs
                .iter()
                .filter(|entry| entry.name == type_name)
                .flat_map(|entry| entry.fields.iter())
                .any(|field| InteriorTypes::default().found(&field.ty))
        };
        held(name)
            || self
                .items
                .impls
                .iter()
                .filter(|entry| entry.trait_name.as_deref() == Some(name))
                .any(|entry| held(&entry.self_type))
    }

    pub fn method_named(&self, name: &str, member: usize) -> Option<&ImplItemFn> {
        let mut found = self
            .items
            .impls
            .iter()
            .filter(|entry| entry.member == member)
            .flat_map(|entry| entry.methods.iter())
            .filter(|function| function.sig.ident == name);
        found.next().filter(|_| found.next().is_none())
    }

    pub fn struct_named(&self, name: &str, member: usize) -> Option<&StructEntry> {
        let named = || self.items.structs.iter().filter(|entry| entry.name == name);
        named()
            .find(|entry| entry.member == member)
            .or_else(|| named().next())
    }

    pub fn structs(&self) -> &[StructEntry] {
        &self.items.structs
    }

    pub fn taken(&self, name: &str) -> Option<Access> {
        self.taken.get(name).copied()
    }

    pub fn trait_named(&self, name: &str) -> Option<&TraitEntry> {
        self.traits.get(name)
    }

    pub fn with_taken(self, written: &[String], read: &[String]) -> Self {
        let taken = written
            .iter()
            .map(|name| (name.clone(), Access::Write))
            .chain(read.iter().map(|name| (name.clone(), Access::Read)))
            .collect();
        Self { taken, ..self }
    }
}
