// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::failure_text::FailureText;
use crate::command::invocation::Invocation;
use crate::command::outcome::Outcome;
use crate::report::json_report::JsonReport;
use crate::report::text_report::TextReport;
use crate::workspace::workspace_reader::WorkspaceReader;

const FAILED: u8 = 1;
const PASSED: u8 = 0;

pub struct CheckRun {
    reader: WorkspaceReader,
}

impl CheckRun {
    pub fn new(reader: WorkspaceReader) -> Self {
        Self { reader }
    }

    pub fn check(&self, invocation: &Invocation) -> Outcome {
        match self.reader.read(&invocation.manifest) {
            Ok(bodies) => Outcome {
                code: PASSED,
                text: match invocation.json {
                    true => JsonReport::new(&bodies).text(),
                    false => TextReport::new(&bodies).text(),
                },
            },
            Err(failure) => Outcome {
                code: FAILED,
                text: FailureText::new(&failure).text(),
            },
        }
    }
}
