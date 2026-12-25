// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::workspace::config::Config;
use crate::workspace::read_workspace::ReadWorkspace;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfiguredWorkspace {
    pub config: Config,
    pub workspace: ReadWorkspace,
}
