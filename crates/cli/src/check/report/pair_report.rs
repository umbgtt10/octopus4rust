// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::report::method_list::MethodList;
use octopus4rust::measures::arm_pair::ArmPair;
use octopus4rust::model::body::Body;
use serde_json::Value;
use serde_json::json;

pub struct PairReport<'a> {
    pair: &'a ArmPair,
    body: &'a Body,
}

impl<'a> PairReport<'a> {
    pub fn new(pair: &'a ArmPair, body: &'a Body) -> Self {
        Self { pair, body }
    }

    pub fn line(&self) -> String {
        format!(
            "{} + {}   {}",
            self.arm(self.pair.first),
            self.arm(self.pair.second),
            MethodList::new(&self.names()).text()
        )
    }

    pub fn value(&self) -> Value {
        json!({
            "arms": [self.arm(self.pair.first), self.arm(self.pair.second)],
            "methods": self.names(),
        })
    }

    fn arm(&self, index: usize) -> &str {
        &self.body.arms[index].name
    }

    fn names(&self) -> Vec<String> {
        self.pair
            .methods
            .iter()
            .map(|index| self.body.methods[*index].name.clone())
            .collect()
    }
}
