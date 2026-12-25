// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit_failure::EditFailure;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TrialFailure {
    UnknownBody { name: String },
    SharedName { name: String, places: Vec<String> },
    Edit { body: String, failure: EditFailure },
}
