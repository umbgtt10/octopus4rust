// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::steps::step::Step;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepRun {
    pub steps: Vec<Step>,
    pub branches: Vec<Vec<StepRun>>,
    pub from: usize,
    pub exited: bool,
}
