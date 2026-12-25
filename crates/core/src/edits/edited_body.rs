// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit::Edit;
use crate::edits::part_figures::PartFigures;
use crate::measures::body_figures::BodyFigures;
use crate::model::body::Body;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditedBody<'a> {
    pub body: &'a Body,
    pub edits: Vec<Edit>,
    pub before: BodyFigures,
    pub after: Vec<PartFigures>,
}
