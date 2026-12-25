// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

const FLAGS: [EditFlag; 5] = [
    EditFlag::MoveMethod,
    EditFlag::HandOut,
    EditFlag::Reaction,
    EditFlag::Split,
    EditFlag::Narrow,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditFlag {
    MoveMethod,
    HandOut,
    Reaction,
    Split,
    Narrow,
}

impl EditFlag {
    pub fn of(word: &str) -> Option<EditFlag> {
        FLAGS.iter().find(|flag| flag.word() == word).copied()
    }

    pub fn shape(&self) -> &'static str {
        match self {
            EditFlag::MoveMethod | EditFlag::Narrow => "Body::method",
            EditFlag::HandOut => "Body::arm",
            EditFlag::Reaction => "Body::from:to",
            EditFlag::Split => "Body",
        }
    }

    pub fn word(&self) -> &'static str {
        match self {
            EditFlag::MoveMethod => "--move-method",
            EditFlag::HandOut => "--hand-out",
            EditFlag::Reaction => "--reaction",
            EditFlag::Split => "--split",
            EditFlag::Narrow => "--narrow",
        }
    }
}
