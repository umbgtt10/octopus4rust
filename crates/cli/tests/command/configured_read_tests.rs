// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::verdict::thresholds::Thresholds;
use octopus4rust_cli::command::configured_read::ConfiguredRead;
use octopus4rust_cli::failures::run_failure::RunFailure;
use octopus4rust_cli::workspace::metadata_source::MetadataSource;
use octopus4rust_cli::workspace::settings_store::SettingsStore;
use octopus4rust_cli::workspace::source_tree::SourceTree;
use octopus4rust_cli::workspace::workspace_reader::WorkspaceReader;
use serde_json::json;
use std::cell::RefCell;
use std::path::Path;
use std::path::PathBuf;

const CONFIG: &str = "/w/octopus4rust.toml";
const ONE_ARM: &str = "pub trait Store { fn put(&mut self); }\npub struct Hub { store: Box<dyn Store> }\nimpl Hub { pub fn step(&mut self) { self.store.put(); } }";

struct FixedMetadata;

impl MetadataSource for FixedMetadata {
    fn metadata(&self, _manifest: &Path) -> Result<String, RunFailure> {
        Ok(json!({
            "workspace_root": "/w",
            "packages": [{
                "name": "one",
                "manifest_path": "/w/Cargo.toml",
                "targets": [{ "kind": ["lib"], "src_path": "/w/src/lib.rs" }]
            }]
        })
        .to_string())
    }
}

struct OneFile;

impl SourceTree for OneFile {
    fn files(&self, _folder: &Path) -> Result<Vec<String>, RunFailure> {
        Ok(vec![String::from("lib.rs")])
    }

    fn read(&self, _file: &Path) -> Result<String, RunFailure> {
        Ok(String::from(ONE_ARM))
    }
}

struct OneSetting {
    config: Option<String>,
    asked: RefCell<Vec<PathBuf>>,
}

impl SettingsStore for OneSetting {
    fn text(&self, file: &Path) -> Result<Option<String>, RunFailure> {
        self.asked.borrow_mut().push(file.to_path_buf());
        Ok(self.config.clone())
    }

    fn write(&self, _file: &Path, _text: &str) -> Result<(), RunFailure> {
        Ok(())
    }
}

fn reader() -> WorkspaceReader {
    WorkspaceReader::new(Box::new(FixedMetadata), Box::new(OneFile))
}

fn settings(config: Option<&str>) -> OneSetting {
    OneSetting {
        config: config.map(String::from),
        asked: RefCell::new(Vec::new()),
    }
}

#[test]
fn read_with_a_config_naming_an_unknown_table_fails_saying_so() {
    // Arrange
    let reader = reader();
    let settings = settings(Some("[limits]\n"));

    // Act
    let read = ConfiguredRead::new(&reader, &settings).read(Path::new("/w/Cargo.toml"));

    // Assert
    assert_eq!(
        read.map(|configured| configured.config),
        Err(RunFailure::Config {
            reason: String::from(
                "unknown table limits: the tables are refuse_at, arms, placement, scope"
            )
        })
    );
}

#[test]
fn read_with_no_config_takes_the_defaults_and_the_workspace_s_bodies() {
    // Arrange
    let reader = reader();
    let settings = settings(None);

    // Act
    let read = ConfiguredRead::new(&reader, &settings).read(Path::new("/w/Cargo.toml"));

    // Assert
    let configured = read.expect("the workspace reads");
    assert_eq!(
        (
            configured.config.thresholds,
            configured
                .workspace
                .bodies
                .iter()
                .map(|body| body.name.as_str())
                .collect::<Vec<&str>>(),
            settings.asked.borrow().clone(),
        ),
        (
            Thresholds {
                crossings: Some(6),
                knot: Some(8)
            },
            vec!["Hub"],
            vec![PathBuf::from(CONFIG)]
        )
    );
}
