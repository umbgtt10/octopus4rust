// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::reading::body_reader::BodyReader;
use crate::reading::callers::caller_index::CallerIndex;
use crate::reading::index::workspace_index::WorkspaceIndex;
use crate::reading::sources::parsed_source::ParsedSource;
use crate::reading::sources::source_parsing::SourceParsing;
use crate::reading::sources::source_text::SourceText;
use crate::workspace::layout_reading::LayoutReading;
use crate::workspace::metadata_source::MetadataSource;
use crate::workspace::read_workspace::ReadWorkspace;
use crate::workspace::reading_scope::ReadingScope;
use crate::workspace::source_tree::SourceTree;
use std::path::Path;

pub struct WorkspaceReader {
    metadata: Box<dyn MetadataSource>,
    tree: Box<dyn SourceTree>,
}

impl WorkspaceReader {
    pub fn new(metadata: Box<dyn MetadataSource>, tree: Box<dyn SourceTree>) -> Self {
        Self { metadata, tree }
    }

    pub fn read(&self, manifest: &Path, scope: &ReadingScope) -> Result<ReadWorkspace, RunFailure> {
        let layout = LayoutReading::new(self.metadata.metadata(manifest)?).layout()?;
        let mut sources: Vec<ParsedSource> = Vec::new();
        let mut files: Vec<String> = Vec::new();
        for (member, source) in layout
            .members
            .iter()
            .enumerate()
            .filter_map(|(member, found)| found.source.as_ref().map(|source| (member, source)))
        {
            let folder = layout.root.join(source);
            for file in self.tree.files(&folder)? {
                let path = format!("{source}/{file}");
                if scope
                    .exclude
                    .iter()
                    .any(|pattern| path.starts_with(pattern))
                {
                    continue;
                }
                let text = self.tree.read(&folder.join(&file))?;
                files.push(path.clone());
                sources.push(SourceParsing::new(SourceText { path, member, text }).parsed()?);
            }
        }
        let index = WorkspaceIndex::new(&sources).with_taken(&scope.written, &scope.read);
        let callers = CallerIndex::new(&index);
        Ok(ReadWorkspace {
            bodies: BodyReader::new(&index, &callers).bodies(),
            files,
        })
    }
}
