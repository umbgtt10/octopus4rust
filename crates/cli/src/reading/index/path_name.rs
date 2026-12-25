// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use syn::Path;

pub struct PathName<'a> {
    path: &'a Path,
}

impl<'a> PathName<'a> {
    pub fn new(path: &'a Path) -> Self {
        Self { path }
    }

    pub fn last(&self) -> String {
        self.path
            .segments
            .last()
            .map(|segment| segment.ident.to_string())
            .unwrap_or_default()
    }
}
