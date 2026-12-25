// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::verdict::baseline::Baseline;
use serde_json::Value;
use serde_json::json;
use serde_json::to_string_pretty;

const VERSION: u64 = 1;

pub struct BaselineWriting<'a> {
    baseline: &'a Baseline,
}

impl<'a> BaselineWriting<'a> {
    pub fn new(baseline: &'a Baseline) -> Self {
        Self { baseline }
    }

    pub fn text(&self) -> String {
        let value = json!({
            "version": VERSION,
            "bodies": self
                .baseline
                .bodies
                .iter()
                .map(|body| json!({
                    "file": body.file,
                    "name": body.name,
                    "crossings": body.crossings,
                    "knot": body.knot,
                }))
                .collect::<Vec<Value>>(),
        });
        format!("{}\n", to_string_pretty(&value).unwrap_or_default())
    }
}
