// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::field_entry::FieldEntry;
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct StructEntry {
    pub name: String,
    pub path: String,
    pub member: usize,
    pub line: usize,
    pub fields: Vec<FieldEntry>,
    pub bounds: BTreeMap<String, Vec<String>>,
}
