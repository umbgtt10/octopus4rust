// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::configured_read::ConfiguredRead;
use crate::command::failure_text::FailureText;
use crate::command::outcome::Outcome;
use crate::command::what_if::trial_json::TrialJson;
use crate::command::what_if::trial_text::TrialText;
use crate::failures::run_failure::RunFailure;
use crate::workspace::settings_store::SettingsStore;
use crate::workspace::workspace_reader::WorkspaceReader;
use octopus4rust::edits::body_edit::BodyEdit;
use octopus4rust::edits::edit_trial::EditTrial;
use std::path::Path;

const FAILED: u8 = 1;
const PASSED: u8 = 0;

pub struct WhatIfRun {
    reader: WorkspaceReader,
    settings: Box<dyn SettingsStore>,
}

impl WhatIfRun {
    pub fn new(reader: WorkspaceReader, settings: Box<dyn SettingsStore>) -> Self {
        Self { reader, settings }
    }

    pub fn what_if(&self, manifest: &Path, json: bool, edits: &[BodyEdit]) -> Outcome {
        self.outcome(manifest, json, edits)
            .unwrap_or_else(|failure| Outcome {
                code: FAILED,
                text: FailureText::new(&failure).text(),
            })
    }

    fn outcome(
        &self,
        manifest: &Path,
        json: bool,
        edits: &[BodyEdit],
    ) -> Result<Outcome, RunFailure> {
        let configured =
            ConfiguredRead::new(&self.reader, self.settings.as_ref()).read(manifest)?;
        let edited = EditTrial::new(&configured.workspace.bodies)
            .tried(edits)
            .map_err(|failure| RunFailure::Trial { failure })?;
        Ok(Outcome {
            code: PASSED,
            text: match json {
                true => TrialJson::new(&edited).text(),
                false => TrialText::new(&edited).text(),
            },
        })
    }
}
