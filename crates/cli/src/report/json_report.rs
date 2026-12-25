// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::report::body_ranking::BodyRanking;
use octopus4rust::model::body::Body;
use serde_json::Value;
use serde_json::json;
use serde_json::to_string_pretty;

pub struct JsonReport<'a> {
    bodies: &'a [Body],
}

impl<'a> JsonReport<'a> {
    pub fn new(bodies: &'a [Body]) -> Self {
        Self { bodies }
    }

    pub fn text(&self) -> String {
        let ranked = BodyRanking::new(self.bodies).ranked();
        let bodies: Vec<Value> = ranked
            .iter()
            .map(|each| {
                let figures = &each.figures;
                json!({
                    "name": each.body.name,
                    "file": each.body.file,
                    "line": each.body.line,
                    "composition_root": each.root,
                    "figures": {
                        "arms": figures.arms,
                        "crossings": figures.crossings,
                        "knot": figures.knot,
                        "pairs": figures.pairs,
                        "methods": figures.methods,
                        "public": figures.public,
                        "joins": figures.joins,
                        "pass_throughs": figures.pass_throughs,
                        "routes": figures.routes,
                        "exposed_steps": figures.exposed_steps,
                        "reach": figures.reach,
                    },
                    "unresolved": each.unresolved,
                })
            })
            .collect();
        let knot: usize = ranked.iter().map(|each| each.figures.knot).sum();
        let report = json!({ "bodies": bodies, "knot": knot });
        format!("{}\n", to_string_pretty(&report).unwrap_or_default())
    }
}
