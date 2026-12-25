// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit::Edit;
use crate::measures::body_figures::BodyFigures;
use crate::proposals::proposal_kind::ProposalKind;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Proposal {
    pub kind: ProposalKind,
    pub edits: Vec<Edit>,
    pub methods: Vec<String>,
    pub design: bool,
    pub after: Vec<BodyFigures>,
    pub knot_after: usize,
}
