// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::arm_touch::ArmTouch;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PathRun {
    pub touches: Vec<ArmTouch>,
    pub branches: Vec<Vec<PathRun>>,
    pub from: usize,
    pub exited: bool,
}
