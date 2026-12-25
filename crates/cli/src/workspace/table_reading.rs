// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use toml::Table;
use toml::Value;

pub struct TableReading<'a> {
    name: &'a str,
    table: &'a Table,
}

impl<'a> TableReading<'a> {
    pub fn new(name: &'a str, table: &'a Table) -> Self {
        Self { name, table }
    }

    pub fn count(&self, key: &str, default: usize) -> Result<usize, RunFailure> {
        match self.table.get(key) {
            None => Ok(default),
            Some(value) => Self::positive(value).ok_or_else(|| RunFailure::Config {
                reason: format!("{}.{key} must be a count of 1 or more", self.name),
            }),
        }
    }

    pub fn known(&self, keys: &[&str]) -> Result<(), RunFailure> {
        match self.table.keys().find(|key| !keys.contains(&key.as_str())) {
            Some(key) => Err(RunFailure::Config {
                reason: format!(
                    "unknown key {}.{key}: the keys of {} are {}",
                    self.name,
                    self.name,
                    keys.join(", ")
                ),
            }),
            None => Ok(()),
        }
    }

    pub fn names(&self, key: &str) -> Result<Vec<String>, RunFailure> {
        let refused = || RunFailure::Config {
            reason: format!("{}.{key} must be a list of names", self.name),
        };
        match self.table.get(key) {
            None => Ok(Vec::new()),
            Some(Value::Array(items)) => items
                .iter()
                .map(|item| item.as_str().map(String::from))
                .collect::<Option<Vec<String>>>()
                .ok_or_else(refused),
            Some(_) => Err(refused()),
        }
    }

    pub fn threshold(&self, key: &str, default: usize) -> Result<Option<usize>, RunFailure> {
        match self.table.get(key) {
            None => Ok(Some(default)),
            Some(Value::Boolean(false)) => Ok(None),
            Some(value) => Self::positive(value)
                .map(Some)
                .ok_or_else(|| RunFailure::Config {
                    reason: format!(
                        "{}.{key} must be a count of 1 or more, or false to switch it off",
                        self.name
                    ),
                }),
        }
    }

    fn positive(value: &Value) -> Option<usize> {
        value
            .as_integer()
            .and_then(|count| usize::try_from(count).ok())
            .filter(|count| *count >= 1)
    }
}
