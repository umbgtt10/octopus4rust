// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use syn::ItemFn;

#[derive(Clone)]
pub struct FunctionEntry {
    pub name: String,
    pub member: usize,
    pub path: String,
    pub item: ItemFn,
}
