// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use syn::PathSegment;
use syn::Type;
use syn::visit::Visit;
use syn::visit::visit_path_segment;
use syn::visit::visit_type;

const ATOMIC: &str = "Atomic";
const INTERIOR: [&str; 5] = ["Cell", "Mutex", "OnceCell", "RefCell", "RwLock"];

#[derive(Default)]
pub struct InteriorTypes {
    found: bool,
}

impl InteriorTypes {
    pub fn found(self, ty: &Type) -> bool {
        let mut types = self;
        visit_type(&mut types, ty);
        types.found
    }
}

impl<'ast> Visit<'ast> for InteriorTypes {
    fn visit_path_segment(&mut self, segment: &'ast PathSegment) {
        let name = segment.ident.to_string();
        self.found |= INTERIOR.contains(&name.as_str()) || name.starts_with(ATOMIC);
        visit_path_segment(self, segment);
    }
}
