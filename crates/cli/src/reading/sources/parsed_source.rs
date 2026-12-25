// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use syn::File;

#[derive(Clone)]
pub struct ParsedSource {
    pub path: String,
    pub member: usize,
    pub syntax: File,
}
