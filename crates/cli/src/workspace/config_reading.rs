// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use crate::workspace::config::Config;
use crate::workspace::reading_scope::ReadingScope;
use crate::workspace::table_reading::TableReading;
use octopus4rust::verdict::thresholds::Thresholds;
use toml::Table;
use toml::Value;
use toml::de::Error;

const ARMS: &str = "arms";
const CROSSINGS: usize = 6;
const KNOT: usize = 8;
const MAX_FILES: usize = 20;
const MAX_SUBFOLDERS: usize = 5;
const PLACEMENT: &str = "placement";
const REFUSE_AT: &str = "refuse_at";
const SCOPE: &str = "scope";
const TABLES: [&str; 4] = [REFUSE_AT, ARMS, PLACEMENT, SCOPE];

pub struct ConfigReading {
    text: Option<String>,
}

impl ConfigReading {
    pub fn new(text: Option<String>) -> Self {
        Self { text }
    }

    pub fn config(&self) -> Result<Config, RunFailure> {
        let text = self.text.clone().unwrap_or_default();
        let document: Table = text.parse().map_err(|error: Error| RunFailure::Config {
            reason: error.to_string(),
        })?;
        if let Some((key, _)) = document
            .iter()
            .find(|(key, value)| !TABLES.contains(&key.as_str()) || !value.is_table())
        {
            return Err(RunFailure::Config {
                reason: format!("unknown table {key}: the tables are {}", TABLES.join(", ")),
            });
        }
        let empty = Table::new();
        let table = |name: &'static str| {
            TableReading::new(
                name,
                document
                    .get(name)
                    .and_then(Value::as_table)
                    .unwrap_or(&empty),
            )
        };
        let refuse_at = table(REFUSE_AT);
        let arms = table(ARMS);
        let placement = table(PLACEMENT);
        let scope = table(SCOPE);
        refuse_at.known(&["crossings", "knot"])?;
        arms.known(&["written", "read", "composition_roots"])?;
        placement.known(&["max_files", "max_subfolders"])?;
        scope.known(&["exclude"])?;
        Ok(Config {
            thresholds: Thresholds {
                crossings: refuse_at.threshold("crossings", CROSSINGS)?,
                knot: refuse_at.threshold("knot", KNOT)?,
            },
            composition_roots: arms.names("composition_roots")?,
            max_files: placement.count("max_files", MAX_FILES)?,
            max_subfolders: placement.count("max_subfolders", MAX_SUBFOLDERS)?,
            scope: ReadingScope {
                exclude: scope.names("exclude")?,
                written: arms.names("written")?,
                read: arms.names("read")?,
            },
        })
    }
}
