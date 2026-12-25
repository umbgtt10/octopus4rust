// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::edit_flag::EditFlag;
use crate::failures::run_failure::RunFailure;
use octopus4rust::edits::body_edit::BodyEdit;
use octopus4rust::edits::edit::Edit;

const BODY_SEPARATOR: &str = "::";
const FILE_SEPARATOR: &str = "@";
const REACTION_SEPARATOR: &str = ":";

pub struct EditWord<'a> {
    flag: EditFlag,
    value: &'a str,
}

impl<'a> EditWord<'a> {
    pub fn new(flag: EditFlag, value: &'a str) -> Self {
        Self { flag, value }
    }

    pub fn body_edit(&self) -> Result<BodyEdit, RunFailure> {
        match self.flag {
            EditFlag::Split => self.at(self.value, Edit::Split { groups: Vec::new() }),
            EditFlag::Reaction => self.edited(&|arms| self.reaction(arms)),
            EditFlag::MoveMethod => self.edited(&|method| {
                Ok(Edit::MoveMethod {
                    method: String::from(method),
                })
            }),
            EditFlag::HandOut => self.edited(&|arm| {
                Ok(Edit::HandOut {
                    arm: String::from(arm),
                })
            }),
            EditFlag::Narrow => self.edited(&|method| {
                Ok(Edit::Narrow {
                    method: String::from(method),
                })
            }),
        }
    }

    fn at(&self, body: &str, edit: Edit) -> Result<BodyEdit, RunFailure> {
        match body.split_once(FILE_SEPARATOR) {
            None if !body.is_empty() => Ok(BodyEdit {
                body: String::from(body),
                file: None,
                edit,
            }),
            Some((name, file)) if !name.is_empty() && !file.is_empty() => Ok(BodyEdit {
                body: String::from(name),
                file: Some(String::from(file)),
                edit,
            }),
            _ => Err(self.misshapen()),
        }
    }

    fn edited(
        &self,
        edit: &dyn Fn(&str) -> Result<Edit, RunFailure>,
    ) -> Result<BodyEdit, RunFailure> {
        match self.value.split_once(BODY_SEPARATOR) {
            Some((body, rest)) if !rest.is_empty() => self.at(body, edit(rest)?),
            _ => Err(self.misshapen()),
        }
    }

    fn misshapen(&self) -> RunFailure {
        RunFailure::Arguments {
            reason: format!(
                "{} needs {}, not {}",
                self.flag.word(),
                self.flag.shape(),
                self.value
            ),
        }
    }

    fn reaction(&self, arms: &str) -> Result<Edit, RunFailure> {
        match arms.split_once(REACTION_SEPARATOR) {
            Some((from, to)) if !from.is_empty() && !to.is_empty() => Ok(Edit::Reaction {
                from: String::from(from),
                to: String::from(to),
            }),
            _ => Err(self.misshapen()),
        }
    }
}
