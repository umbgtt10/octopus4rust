// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::chains::argument::Argument;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Call {
        segments: Vec<String>,
        arguments: Vec<Argument>,
    },
    Method {
        receiver: Option<Vec<String>>,
        method: String,
        arguments: Vec<Argument>,
    },
}
