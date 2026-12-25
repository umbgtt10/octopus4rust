// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use syn::Attribute;
use syn::Meta;

const CFG: &str = "cfg";
const TEST: &str = "test";

pub struct TestOnly<'a> {
    attributes: &'a [Attribute],
}

impl<'a> TestOnly<'a> {
    pub fn new(attributes: &'a [Attribute]) -> Self {
        Self { attributes }
    }

    pub fn is(&self) -> bool {
        self.attributes.iter().any(|attribute| {
            matches!(&attribute.meta, Meta::List(list)
                if list.path.is_ident(CFG) && list.tokens.to_string() == TEST)
        })
    }
}
