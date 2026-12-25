// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::command::configured_workspace::ConfiguredWorkspace;
use crate::failures::run_failure::RunFailure;
use crate::workspace::config_reading::ConfigReading;
use crate::workspace::settings_store::SettingsStore;
use crate::workspace::workspace_reader::WorkspaceReader;
use std::path::Path;

const CONFIG: &str = "octopus4rust.toml";

pub struct ConfiguredRead<'a> {
    reader: &'a WorkspaceReader,
    settings: &'a dyn SettingsStore,
}

impl<'a> ConfiguredRead<'a> {
    pub fn new(reader: &'a WorkspaceReader, settings: &'a dyn SettingsStore) -> Self {
        Self { reader, settings }
    }

    pub fn read(&self, manifest: &Path) -> Result<ConfiguredWorkspace, RunFailure> {
        let folder = manifest.parent().unwrap_or(Path::new(""));
        let config = ConfigReading::new(self.settings.text(&folder.join(CONFIG))?).config()?;
        let workspace = self.reader.read(manifest, &config.scope)?;
        Ok(ConfiguredWorkspace { config, workspace })
    }
}
