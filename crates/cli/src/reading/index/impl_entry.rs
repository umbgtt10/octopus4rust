// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use syn::ImplItemFn;

#[derive(Clone)]
pub struct ImplEntry {
    pub self_type: String,
    pub trait_name: Option<String>,
    pub member: usize,
    pub path: String,
    pub methods: Vec<ImplItemFn>,
}
