// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;

pub struct FolderCount<'a> {
    paths: &'a [String],
}

impl<'a> FolderCount<'a> {
    pub fn new(paths: &'a [String]) -> Self {
        Self { paths }
    }

    pub fn exists(&self, folder: &str) -> bool {
        let inside = format!("{folder}/");
        folder.is_empty() || self.paths.iter().any(|path| path.starts_with(&inside))
    }

    pub fn files(&self, folder: &str) -> usize {
        self.paths
            .iter()
            .filter(|path| Self::parent(path) == folder)
            .count()
    }

    pub fn joined(folder: &str, name: &str) -> String {
        match folder.is_empty() {
            true => String::from(name),
            false => format!("{folder}/{name}"),
        }
    }

    pub fn parent(path: &str) -> &str {
        path.rsplit_once('/').map_or("", |(parent, _)| parent)
    }

    pub fn subfolders(&self, folder: &str) -> BTreeSet<String> {
        let inside = Self::joined(folder, "");
        self.paths
            .iter()
            .filter_map(|path| {
                let (child, _) = path.strip_prefix(&inside)?.split_once('/')?;
                Some(Self::joined(folder, child))
            })
            .collect()
    }
}
