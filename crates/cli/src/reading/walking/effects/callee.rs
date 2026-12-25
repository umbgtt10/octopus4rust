// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Callee {
    Path(Vec<String>),
    Method(String),
}

impl Callee {
    pub fn name(&self) -> String {
        match self {
            Callee::Path(segments) => segments.join("::"),
            Callee::Method(name) => name.clone(),
        }
    }
}
