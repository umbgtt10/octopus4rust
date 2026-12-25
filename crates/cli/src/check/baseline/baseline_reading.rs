// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::failures::run_failure::RunFailure;
use octopus4rust::verdict::baseline::Baseline;
use octopus4rust::verdict::recorded_body::RecordedBody;
use serde_json::Value;
use serde_json::from_str;

const VERSION: u64 = 1;

pub struct BaselineReading {
    text: Option<String>,
}

impl BaselineReading {
    pub fn new(text: Option<String>) -> Self {
        Self { text }
    }

    pub fn baseline(&self) -> Result<Baseline, RunFailure> {
        let Some(text) = &self.text else {
            return Ok(Baseline::default());
        };
        let value: Value = from_str(text).map_err(|error| RunFailure::Baseline {
            reason: error.to_string(),
        })?;
        let version = value["version"].as_u64().unwrap_or_default();
        let bodies = value["bodies"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|body| {
                let text = |key: &str| body[key].as_str().map(String::from);
                let count = |key: &str| {
                    body[key]
                        .as_u64()
                        .and_then(|count| usize::try_from(count).ok())
                };
                Some(RecordedBody {
                    file: text("file")?,
                    name: text("name")?,
                    crossings: count("crossings")?,
                    knot: count("knot")?,
                })
            })
            .collect::<Option<Vec<RecordedBody>>>();
        match (version, bodies) {
            (VERSION, Some(bodies)) => Ok(Baseline { bodies }),
            (VERSION, None) => Err(RunFailure::Baseline {
                reason: String::from("it holds an entry this release cannot read"),
            }),
            (other, _) => Err(RunFailure::Baseline {
                reason: format!("version {other}, this release reads version {VERSION}"),
            }),
        }
    }
}
