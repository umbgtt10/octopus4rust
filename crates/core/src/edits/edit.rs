// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Edit {
    MoveMethod { method: String },
    HandOut { arm: String },
    Reaction { from: String, to: String },
    Split { groups: Vec<Vec<String>> },
    Narrow { method: String },
}
