// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::arguments::Arguments;
use crate::command::check_run::CheckRun;
use crate::command::failure_text::FailureText;
use crate::command::invocation::Invocation;
use crate::command::mode::Mode;
use crate::command::outcome::Outcome;
use crate::command::what_if_run::WhatIfRun;
use crate::workspace::cargo_metadata::CargoMetadata;
use crate::workspace::disk_settings::DiskSettings;
use crate::workspace::disk_tree::DiskTree;
use crate::workspace::workspace_reader::WorkspaceReader;

const FAILED: u8 = 1;

pub struct Cli {
    arguments: Vec<String>,
    cargo: String,
}

impl Cli {
    pub fn new(arguments: Vec<String>, cargo: String) -> Self {
        Self { arguments, cargo }
    }

    pub fn run(&self) -> Outcome {
        match Arguments::new(self.arguments.clone()).invocation() {
            Ok(invocation) => self.outcome(&invocation),
            Err(failure) => Outcome {
                code: FAILED,
                text: FailureText::new(&failure).text(),
            },
        }
    }

    fn outcome(&self, invocation: &Invocation) -> Outcome {
        match &invocation.mode {
            Mode::WhatIf { edits } => WhatIfRun::new(self.reader(), Box::new(DiskSettings))
                .what_if(&invocation.manifest, invocation.json, edits),
            Mode::Check | Mode::WriteBaseline => {
                CheckRun::new(self.reader(), Box::new(DiskSettings)).check(invocation)
            }
        }
    }

    fn reader(&self) -> WorkspaceReader {
        WorkspaceReader::new(
            Box::new(CargoMetadata::new(self.cargo.clone())),
            Box::new(DiskTree),
        )
    }
}
