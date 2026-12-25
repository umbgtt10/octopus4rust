// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::body_figures::BodyFigures;
use octopus4rust::model::body::Body;
use octopus4rust::verdict::refusal::Refusal;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankedBody<'a> {
    pub body: &'a Body,
    pub figures: BodyFigures,
    pub root: bool,
    pub unresolved: Vec<String>,
    pub refusals: Vec<Refusal>,
}
