// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::verdict::refusal::Refusal;
use serde_json::Value;
use serde_json::json;

pub struct RefusalReport {
    refusal: Refusal,
}

impl RefusalReport {
    pub fn new(refusal: Refusal) -> Self {
        Self { refusal }
    }

    pub fn line(&self) -> String {
        match self.refusal {
            Refusal::Reached {
                figure,
                value,
                threshold,
            } => format!(
                "{} {value} reaches the threshold {threshold}",
                figure.name()
            ),
            Refusal::Risen {
                figure,
                value,
                recorded,
            } => format!(
                "{} {value} rose from the recorded {recorded}",
                figure.name()
            ),
        }
    }

    pub fn value(&self) -> Value {
        match self.refusal {
            Refusal::Reached {
                figure,
                value,
                threshold,
            } => json!({ "figure": figure.name(), "value": value, "threshold": threshold }),
            Refusal::Risen {
                figure,
                value,
                recorded,
            } => json!({ "figure": figure.name(), "value": value, "recorded": recorded }),
        }
    }
}
