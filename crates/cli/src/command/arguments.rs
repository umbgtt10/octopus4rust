// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::flag::Flag;
use crate::command::invocation::Invocation;
use crate::command::invocation_draft::InvocationDraft;
use crate::failures::run_failure::RunFailure;
use std::path::PathBuf;

const DEFAULT_MANIFEST: &str = "Cargo.toml";

pub struct Arguments {
    words: Vec<String>,
}

impl Arguments {
    pub fn new(words: Vec<String>) -> Self {
        Self { words }
    }

    pub fn invocation(&self) -> Result<Invocation, RunFailure> {
        let mut draft = InvocationDraft::new(PathBuf::from(DEFAULT_MANIFEST));
        let mut words = self.words.iter();
        while let Some(word) = words.next() {
            match Flag::of(word) {
                Some(flag) => {
                    let value = words.next().ok_or_else(|| RunFailure::Arguments {
                        reason: flag.needs(),
                    })?;
                    draft.flagged(flag, value)?;
                }
                None => draft.word(word)?,
            }
        }
        draft.invocation()
    }
}
