// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::proposals::folder_count::FolderCount;
use crate::proposals::placement_limits::PlacementLimits;
use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::string::String;

pub struct LimitCheck<'a> {
    paths: &'a [String],
    limits: PlacementLimits,
}

impl<'a> LimitCheck<'a> {
    pub fn new(paths: &'a [String], limits: PlacementLimits) -> Self {
        Self { paths, limits }
    }

    pub fn within(&self, wanted: &[String]) -> bool {
        let count = FolderCount::new(self.paths);
        let mut files: BTreeMap<&str, usize> = BTreeMap::new();
        let mut subfolders: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for file in wanted {
            let mut folder = FolderCount::parent(file);
            *files.entry(folder).or_default() += 1;
            while !count.exists(folder) {
                let parent = FolderCount::parent(folder);
                subfolders.entry(parent).or_default().insert(folder);
                folder = parent;
            }
        }
        files
            .iter()
            .all(|(folder, added)| count.files(folder) + added <= self.limits.files)
            && subfolders.iter().all(|(folder, added)| {
                count.subfolders(folder).len() + added.len() <= self.limits.subfolders
            })
    }
}
