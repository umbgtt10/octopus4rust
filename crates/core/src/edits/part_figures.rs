// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::measures::body_figures::BodyFigures;
use alloc::string::String;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PartFigures {
    pub name: String,
    pub figures: BodyFigures,
}
