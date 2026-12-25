// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit::Edit;
use serde_json::Value;
use serde_json::json;

pub struct EditReport<'a> {
    edit: &'a Edit,
}

impl<'a> EditReport<'a> {
    pub fn new(edit: &'a Edit) -> Self {
        Self { edit }
    }

    pub fn subject(&self) -> Option<String> {
        match self.edit {
            Edit::HandOut { arm } => Some(arm.clone()),
            Edit::Reaction { from, to } => Some(format!("{from} -> {to}")),
            Edit::Split { groups } => Some(
                groups
                    .iter()
                    .map(|group| group.join(", "))
                    .collect::<Vec<String>>()
                    .join(" | "),
            ),
            Edit::MoveMethod { .. } | Edit::Narrow { .. } => None,
        }
    }

    pub fn value(&self) -> Value {
        match self.edit {
            Edit::MoveMethod { method } => json!({ "move_method": method }),
            Edit::HandOut { arm } => json!({ "hand_out": arm }),
            Edit::Reaction { from, to } => json!({ "reaction": { "from": from, "to": to } }),
            Edit::Split { groups } => json!({ "split": groups }),
            Edit::Narrow { method } => json!({ "narrow": method }),
        }
    }
}
