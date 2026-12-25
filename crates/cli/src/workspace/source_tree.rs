// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use std::path::Path;

pub trait SourceTree {
    fn files(&self, folder: &Path) -> Result<Vec<String>, RunFailure>;

    fn read(&self, file: &Path) -> Result<String, RunFailure>;
}
