// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::edits::edit_failure::EditFailure;
use octopus4rust::edits::trial_failure::TrialFailure;

pub struct TrialFailureText<'a> {
    failure: &'a TrialFailure,
}

impl<'a> TrialFailureText<'a> {
    pub fn new(failure: &'a TrialFailure) -> Self {
        Self { failure }
    }

    pub fn reason(&self) -> String {
        match self.failure {
            TrialFailure::UnknownBody { name } => format!("no body named {name}"),
            TrialFailure::SharedName { name, places } => format!(
                "{name} names {} bodies: {}; name one as {name}@<file>",
                places.len(),
                places.join(", ")
            ),
            TrialFailure::Edit {
                body,
                failure: EditFailure::UnknownMethod { name },
            } => format!("{body} has no method {name}"),
            TrialFailure::Edit {
                body,
                failure: EditFailure::UnknownArm { name },
            } => format!("{body} has no arm {name}"),
        }
    }
}
