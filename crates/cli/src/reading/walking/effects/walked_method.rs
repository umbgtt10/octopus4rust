// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::effects::path_run::PathRun;
use octopus4rust::model::helper_call::HelperCall;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WalkedMethod {
    pub run: PathRun,
    pub calls: Vec<String>,
    pub unresolved: Vec<String>,
    pub helpers: Vec<HelperCall>,
}
