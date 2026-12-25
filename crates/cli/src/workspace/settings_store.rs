// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use std::path::Path;

pub trait SettingsStore {
    fn text(&self, file: &Path) -> Result<Option<String>, RunFailure>;
    fn write(&self, file: &Path, text: &str) -> Result<(), RunFailure>;
}
