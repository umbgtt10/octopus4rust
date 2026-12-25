// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::workspace::reading_scope::ReadingScope;
use octopus4rust::verdict::thresholds::Thresholds;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub thresholds: Thresholds,
    pub composition_roots: Vec<String>,
    pub max_files: usize,
    pub max_subfolders: usize,
    pub scope: ReadingScope,
}
