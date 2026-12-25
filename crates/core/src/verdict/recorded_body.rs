// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedBody {
    pub file: String,
    pub name: String,
    pub crossings: usize,
    pub knot: usize,
}
