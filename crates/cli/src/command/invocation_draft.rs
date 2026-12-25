// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::edit_word::EditWord;
use crate::command::flag::Flag;
use crate::command::invocation::Invocation;
use crate::command::mode::Mode;
use crate::failures::run_failure::RunFailure;
use octopus4rust::edits::body_edit::BodyEdit;
use octopus4rust::edits::edit::Edit;
use std::path::PathBuf;

const CHECK: &str = "check";
const JSON: &str = "--json";
const SUBCOMMAND: &str = "octopus4rust";
const WHAT_IF: &str = "what-if";
const WRITE_BASELINE: &str = "--write-baseline";

pub struct InvocationDraft {
    manifest: PathBuf,
    json: bool,
    what_if: bool,
    write_baseline: bool,
    edits: Vec<BodyEdit>,
}

impl InvocationDraft {
    pub fn new(manifest: PathBuf) -> Self {
        Self {
            manifest,
            json: false,
            what_if: false,
            write_baseline: false,
            edits: Vec::new(),
        }
    }

    pub fn flagged(&mut self, flag: Flag, value: &str) -> Result<(), RunFailure> {
        match flag {
            Flag::ManifestPath => self.manifest = PathBuf::from(value),
            Flag::Group => self.grouped(value)?,
            Flag::Edit(edit) => self.edits.push(EditWord::new(edit, value).body_edit()?),
        }
        Ok(())
    }

    pub fn invocation(self) -> Result<Invocation, RunFailure> {
        let manifest = self.manifest.clone();
        let json = self.json;
        Ok(Invocation {
            manifest,
            json,
            mode: self.mode()?,
        })
    }

    pub fn word(&mut self, word: &str) -> Result<(), RunFailure> {
        match word {
            SUBCOMMAND => {}
            CHECK => self.what_if = false,
            WHAT_IF => self.what_if = true,
            JSON => self.json = true,
            WRITE_BASELINE => self.write_baseline = true,
            other => return Err(Self::failed(format!("unknown argument {other}"))),
        }
        Ok(())
    }

    fn failed(reason: String) -> RunFailure {
        RunFailure::Arguments { reason }
    }

    fn grouped(&mut self, value: &str) -> Result<(), RunFailure> {
        let arms: Vec<String> = value
            .split(',')
            .map(str::trim)
            .filter(|arm| !arm.is_empty())
            .map(String::from)
            .collect();
        if arms.is_empty() {
            return Err(Self::failed(Flag::Group.needs()));
        }
        match self.edits.last_mut() {
            Some(BodyEdit {
                edit: Edit::Split { groups },
                ..
            }) => {
                groups.push(arms);
                Ok(())
            }
            _ => Err(Self::failed(String::from("--group follows --split"))),
        }
    }

    fn mode(self) -> Result<Mode, RunFailure> {
        if let Some(body) = self.edits.iter().find_map(|each| match &each.edit {
            Edit::Split { groups } if groups.is_empty() => Some(each.body.clone()),
            _ => None,
        }) {
            return Err(Self::failed(format!(
                "--split {body} needs at least one --group"
            )));
        }
        let reason = match (self.what_if, self.write_baseline, self.edits.is_empty()) {
            (false, false, true) => return Ok(Mode::Check),
            (false, true, true) => return Ok(Mode::WriteBaseline),
            (true, false, false) => return Ok(Mode::WhatIf { edits: self.edits }),
            (false, _, false) => "edits belong to what-if",
            (true, true, _) => "what-if writes nothing; --write-baseline belongs to check",
            (true, false, true) => "what-if needs at least one edit",
        };
        Err(Self::failed(String::from(reason)))
    }
}
