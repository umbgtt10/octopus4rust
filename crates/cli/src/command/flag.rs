// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::edit_flag::EditFlag;

const GROUP: &str = "--group";
const MANIFEST_PATH: &str = "--manifest-path";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    ManifestPath,
    Group,
    Edit(EditFlag),
}

impl Flag {
    pub fn of(word: &str) -> Option<Flag> {
        match word {
            MANIFEST_PATH => Some(Flag::ManifestPath),
            GROUP => Some(Flag::Group),
            other => EditFlag::of(other).map(Flag::Edit),
        }
    }

    pub fn needs(&self) -> String {
        match self {
            Flag::ManifestPath => format!("{MANIFEST_PATH} needs the path of a manifest"),
            Flag::Group => format!("{GROUP} needs arms, comma-separated"),
            Flag::Edit(flag) => format!("{} needs {}", flag.word(), flag.shape()),
        }
    }
}
