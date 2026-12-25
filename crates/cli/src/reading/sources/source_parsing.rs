// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::reading::sources::parsed_source::ParsedSource;
use crate::reading::sources::source_text::SourceText;
use syn::parse_file;

pub struct SourceParsing {
    source: SourceText,
}

impl SourceParsing {
    pub fn new(source: SourceText) -> Self {
        Self { source }
    }

    pub fn parsed(self) -> Result<ParsedSource, RunFailure> {
        match parse_file(&self.source.text) {
            Ok(syntax) => Ok(ParsedSource {
                path: self.source.path,
                member: self.source.member,
                syntax,
            }),
            Err(error) => Err(RunFailure::Unparsable {
                path: self.source.path,
                reason: error.to_string(),
            }),
        }
    }
}
