// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::mode::Mode;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    pub manifest: PathBuf,
    pub json: bool,
    pub mode: Mode,
}
