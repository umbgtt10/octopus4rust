// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::body_edit::BodyEdit;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Check,
    WriteBaseline,
    WhatIf { edits: Vec<BodyEdit> },
}
