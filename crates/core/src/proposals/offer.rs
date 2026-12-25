// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit::Edit;
use crate::proposals::proposal_kind::ProposalKind;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Offer {
    pub kind: ProposalKind,
    pub edits: Vec<Edit>,
    pub methods: Vec<String>,
    pub design: bool,
}
