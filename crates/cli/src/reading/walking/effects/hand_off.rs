// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::arm_touch::ArmTouch;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandOff {
    Nothing,
    Lent(ArmTouch),
    Shared(Vec<usize>),
    Borrowed(Vec<usize>),
}
