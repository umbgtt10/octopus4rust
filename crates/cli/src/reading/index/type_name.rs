// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::index::path_name::PathName;
use syn::Type;

pub struct TypeName<'a> {
    ty: &'a Type,
}

impl<'a> TypeName<'a> {
    pub fn new(ty: &'a Type) -> Self {
        Self { ty }
    }

    pub fn named(&self) -> Option<String> {
        match self.ty {
            Type::Path(typed) => Some(PathName::new(&typed.path).last()),
            Type::Reference(reference) => TypeName::new(&reference.elem).named(),
            _ => None,
        }
    }
}
