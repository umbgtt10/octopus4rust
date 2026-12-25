// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::edit::Edit;
use crate::proposals::folder_count::FolderCount;
use crate::proposals::limit_check::LimitCheck;
use crate::proposals::placed::Placed;
use crate::proposals::placement_limits::PlacementLimits;
use crate::proposals::proposal::Proposal;
use crate::proposals::proposal_kind::ProposalKind;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

const COMMANDS: &str = "facts_and_commands";
const REACTIONS: &str = "reactions";

pub struct Placement<'a> {
    paths: &'a [String],
    limits: PlacementLimits,
}

impl<'a> Placement<'a> {
    pub fn new(paths: &'a [String], limits: PlacementLimits) -> Self {
        Self { paths, limits }
    }

    pub fn placed(&self, body_file: &str, proposal: &Proposal) -> Placed {
        let folder = FolderCount::parent(body_file);
        let stem = body_file
            .rsplit('/')
            .next()
            .unwrap_or(body_file)
            .trim_end_matches(".rs");
        let wanted: Vec<String> = proposal
            .edits
            .iter()
            .flat_map(|edit| self.wanted(folder, stem, proposal.kind, edit))
            .chain(match proposal.kind {
                ProposalKind::MoveIntoView => {
                    vec![FolderCount::joined(folder, &format!("{stem}_view.rs"))]
                }
                _ => Vec::new(),
            })
            .filter(|file| !self.paths.contains(file))
            .collect();
        Placed {
            within: LimitCheck::new(self.paths, self.limits).within(&wanted),
            files: wanted,
        }
    }

    fn field(arm: &str) -> &str {
        arm.rsplit('.').next().unwrap_or(arm)
    }

    fn wanted(&self, folder: &str, stem: &str, kind: ProposalKind, edit: &Edit) -> Vec<String> {
        match (kind, edit) {
            (ProposalKind::NameReaction, Edit::Reaction { from, to }) => {
                let (from, to) = (Self::field(from), Self::field(to));
                let reactions = FolderCount::joined(folder, REACTIONS);
                let reactions =
                    match FolderCount::new(self.paths).files(&reactions) < self.limits.files {
                        true => reactions,
                        false => FolderCount::joined(&reactions, from),
                    };
                let commands = FolderCount::joined(folder, COMMANDS);
                vec![
                    FolderCount::joined(&reactions, &format!("{from}_to_{to}.rs")),
                    FolderCount::joined(&commands, &format!("{from}_fact.rs")),
                    FolderCount::joined(&commands, &format!("{to}_command.rs")),
                ]
            }
            (ProposalKind::SplitBody, Edit::Split { groups }) => groups
                .iter()
                .filter_map(|group| group.first())
                .map(|arm| FolderCount::joined(folder, &format!("{stem}_{}.rs", Self::field(arm))))
                .collect(),
            _ => Vec::new(),
        }
    }
}
