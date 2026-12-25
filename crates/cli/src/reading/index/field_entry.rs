// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use syn::Type;

#[derive(Clone)]
pub struct FieldEntry {
    pub name: String,
    pub public: bool,
    pub ty: Type,
}
