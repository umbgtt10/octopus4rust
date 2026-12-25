// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::trial_failure::TrialFailure;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunFailure {
    Arguments { reason: String },
    Metadata { reason: String },
    Unreadable { path: String, reason: String },
    Unparsable { path: String, reason: String },
    Unwritable { path: String, reason: String },
    Config { reason: String },
    Baseline { reason: String },
    Trial { failure: TrialFailure },
}
