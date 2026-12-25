// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::collections::BTreeMap;
use syn::Block;

#[derive(Clone)]
pub struct ResolvedCallee {
    pub name: String,
    pub block: Block,
    pub scope: BTreeMap<String, Vec<String>>,
}
