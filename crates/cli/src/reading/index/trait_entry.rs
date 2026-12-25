// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::receiver::Receiver;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraitEntry {
    pub name: String,
    pub member: usize,
    pub methods: BTreeMap<String, Receiver>,
    pub supertraits: Vec<String>,
}
