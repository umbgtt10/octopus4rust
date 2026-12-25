// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::measures::method_kind::MethodKind;
use octopus4rust::measures::method_measure::MethodMeasure;
use octopus4rust::measures::reach::Reach;
use octopus4rust::model::body::Body;
use serde_json::Value;
use serde_json::json;

pub struct MethodReport<'a> {
    body: &'a Body,
    method: usize,
}

impl<'a> MethodReport<'a> {
    pub fn new(body: &'a Body, method: usize) -> Self {
        Self { body, method }
    }

    pub fn value(&self) -> Value {
        let measure = MethodMeasure::new(self.body, self.method);
        let method = &self.body.methods[self.method];
        let kind = match measure.kind() {
            MethodKind::Crossing => "crossing",
            MethodKind::Join => "join",
            MethodKind::PassThrough => "pass_through",
            MethodKind::Route => "route",
            MethodKind::Own => "own",
        };
        json!({
            "name": method.name,
            "line": method.line,
            "kind": kind,
            "writes": self.named(measure.all_written()),
            "reads": self.named(measure.only_read()),
            "reach": Reach::new(self.body).of(self.method).len(),
        })
    }

    fn named(&self, arms: Vec<usize>) -> Vec<String> {
        arms.into_iter()
            .map(|arm| self.body.arms[arm].name.clone())
            .collect()
    }
}
