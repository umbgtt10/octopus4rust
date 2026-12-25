// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::arm::Arm;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BodyFrame {
    pub arms: Vec<Arm>,
    pub own: BTreeSet<String>,
    pub member: usize,
    pub self_type: String,
}
