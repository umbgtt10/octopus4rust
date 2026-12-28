// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::receiver_reading::ReceiverReading;
use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::types::marker_traits::MARKER_TRAITS;
use octopus4rust::model::access::Access;
use octopus4rust::model::receiver::Receiver;
use std::collections::BTreeSet;

pub struct AccessReading<'a> {
    index: &'a WorkspaceIndex,
    member: usize,
}

impl<'a> AccessReading<'a> {
    pub fn new(index: &'a WorkspaceIndex, member: usize) -> Self {
        Self { index, member }
    }

    pub fn access(&self, contract: &str, method: &str) -> Access {
        if let Some(taken) = self.index.taken(contract) {
            return taken;
        }
        if self.index.trait_named(contract).is_some() {
            return match self.declared(contract, method, &BTreeSet::new()) {
                Some(receiver) => self.by_receiver(receiver, contract),
                None if self.outside_supertrait(contract, &BTreeSet::new()) => Access::Write,
                None => Access::Read,
            };
        }
        match self.index.struct_named(contract, self.member) {
            Some(found) => self
                .index
                .assoc_named(contract, method, found.member)
                .map_or(Access::Write, |function| {
                    self.by_receiver(ReceiverReading::new(&function.sig).receiver(), contract)
                }),
            None => Access::Write,
        }
    }

    pub fn borrowed(&self, contract: &str) -> Access {
        if let Some(taken) = self.index.taken(contract) {
            return taken;
        }
        let known = self.index.trait_named(contract).is_some()
            || self.index.struct_named(contract, self.member).is_some();
        if !known
            || self.index.interior(contract)
            || self.outside_supertrait(contract, &BTreeSet::new())
        {
            Access::Write
        } else {
            Access::Read
        }
    }

    fn by_receiver(&self, receiver: Receiver, contract: &str) -> Access {
        match receiver {
            Receiver::Borrowed if self.index.interior(contract) => Access::Write,
            Receiver::Borrowed | Receiver::Absent => Access::Read,
            Receiver::Mutable | Receiver::Owned => Access::Write,
        }
    }

    fn declared(&self, name: &str, method: &str, visited: &BTreeSet<String>) -> Option<Receiver> {
        let found = self
            .index
            .trait_named(name)
            .filter(|_| !visited.contains(name))?;
        let deeper: BTreeSet<String> = visited
            .iter()
            .cloned()
            .chain([String::from(name)])
            .collect();
        found.methods.get(method).copied().or_else(|| {
            found
                .supertraits
                .iter()
                .find_map(|supertrait| self.declared(supertrait, method, &deeper))
        })
    }

    fn outside_supertrait(&self, name: &str, visited: &BTreeSet<String>) -> bool {
        let Some(found) = self
            .index
            .trait_named(name)
            .filter(|_| !visited.contains(name))
        else {
            return false;
        };
        let deeper: BTreeSet<String> = visited
            .iter()
            .cloned()
            .chain([String::from(name)])
            .collect();
        found
            .supertraits
            .iter()
            .any(|supertrait| match self.index.trait_named(supertrait) {
                Some(_) => self.outside_supertrait(supertrait, &deeper),
                None => !MARKER_TRAITS.contains(&supertrait.as_str()),
            })
    }
}
