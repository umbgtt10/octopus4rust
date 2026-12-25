// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::proposals::placed::Placed;
use octopus4rust::proposals::proposal::Proposal;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlacedProposal {
    pub proposal: Proposal,
    pub placed: Placed,
}
