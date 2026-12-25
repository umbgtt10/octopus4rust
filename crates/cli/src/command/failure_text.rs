// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::what_if::trial_failure_text::TrialFailureText;
use crate::failures::run_failure::RunFailure;

pub struct FailureText<'a> {
    failure: &'a RunFailure,
}

impl<'a> FailureText<'a> {
    pub fn new(failure: &'a RunFailure) -> Self {
        Self { failure }
    }

    pub fn text(&self) -> String {
        let reason = match self.failure {
            RunFailure::Arguments { reason } => reason.clone(),
            RunFailure::Metadata { reason } => format!("cargo metadata failed: {reason}"),
            RunFailure::Unreadable { path, reason } => format!("{path}: {reason}"),
            RunFailure::Unparsable { path, reason } => format!("{path} does not parse: {reason}"),
            RunFailure::Unwritable { path, reason } => {
                format!("{path} cannot be written: {reason}")
            }
            RunFailure::Config { reason } => format!("octopus4rust.toml: {reason}"),
            RunFailure::Baseline { reason } => format!("octopus4rust-baseline.json: {reason}"),
            RunFailure::Trial { failure } => TrialFailureText::new(failure).reason(),
        };
        format!("octopus4rust: {reason}\n")
    }
}
