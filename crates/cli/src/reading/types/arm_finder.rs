// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::struct_entry::StructEntry;
use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::types::type_reading::TypeReading;
use crate::reading::types::type_shape::TypeShape;
use octopus4rust::model::arm::Arm;
use std::collections::BTreeSet;

pub struct ArmFinder<'a> {
    index: &'a WorkspaceIndex,
}

impl<'a> ArmFinder<'a> {
    pub fn new(index: &'a WorkspaceIndex) -> Self {
        Self { index }
    }

    pub fn arms(&self, entry: &StructEntry) -> Vec<Arm> {
        self.collected(entry, &[], &BTreeSet::from([entry.name.clone()]))
    }

    fn collected(
        &self,
        entry: &StructEntry,
        prefix: &[String],
        visited: &BTreeSet<String>,
    ) -> Vec<Arm> {
        let reading = TypeReading::new(self.index, &entry.bounds, entry.member);
        entry
            .fields
            .iter()
            .flat_map(|field| {
                let chain: Vec<String> =
                    prefix.iter().cloned().chain([field.name.clone()]).collect();
                match reading.shape(&field.ty) {
                    TypeShape::Trait(contract) => vec![Arm {
                        name: chain.join("."),
                        contract,
                    }],
                    TypeShape::Struct(name) => self.held(&name, entry.member, &chain, visited),
                    TypeShape::Data => Vec::new(),
                }
            })
            .collect()
    }

    fn held(
        &self,
        name: &str,
        member: usize,
        chain: &[String],
        visited: &BTreeSet<String>,
    ) -> Vec<Arm> {
        let Some(target) = self
            .index
            .struct_named(name, member)
            .filter(|_| !visited.contains(name))
        else {
            return Vec::new();
        };
        let deeper: BTreeSet<String> = visited
            .iter()
            .cloned()
            .chain([String::from(name)])
            .collect();
        match self.index.behaves(name, target.member) {
            false => self.collected(target, chain, &deeper),
            true if self.collected(target, &[], &deeper).is_empty() => Vec::new(),
            true => vec![Arm {
                name: chain.join("."),
                contract: String::from(name),
            }],
        }
    }
}
