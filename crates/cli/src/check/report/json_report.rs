// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::report::figures_report::FiguresReport;
use crate::check::report::method_report::MethodReport;
use crate::check::report::pair_report::PairReport;
use crate::check::report::proposal_report::ProposalReport;
use crate::check::report::ranked_body::RankedBody;
use crate::check::report::refusal_report::RefusalReport;
use serde_json::Value;
use serde_json::json;
use serde_json::to_string_pretty;

pub struct JsonReport<'a> {
    ranked: &'a [RankedBody<'a>],
}

impl<'a> JsonReport<'a> {
    pub fn new(ranked: &'a [RankedBody<'a>]) -> Self {
        Self { ranked }
    }

    pub fn text(&self) -> String {
        let ranked = self.ranked;
        let bodies: Vec<Value> = ranked
            .iter()
            .map(|each| {
                let figures = &each.figures;
                let mut value = json!({
                    "name": each.body.name,
                    "file": each.body.file,
                    "line": each.body.line,
                    "composition_root": each.root,
                    "figures": FiguresReport::new(*figures).value(),
                    "unresolved": each.unresolved,
                    "refused": each
                        .refusals
                        .iter()
                        .map(|refusal| RefusalReport::new(*refusal).value())
                        .collect::<Vec<Value>>(),
                });
                if !each.refusals.is_empty() {
                    value["methods"] = (0..each.body.methods.len())
                        .map(|index| MethodReport::new(each.body, index).value())
                        .collect();
                    value["pairs"] = each
                        .pairs
                        .iter()
                        .map(|pair| PairReport::new(pair, each.body).value())
                        .collect();
                    value["proposals"] = each
                        .proposals
                        .iter()
                        .map(|placed| ProposalReport::new(placed, figures.knot).value())
                        .collect();
                }
                value
            })
            .collect();
        let knot: usize = ranked.iter().map(|each| each.figures.knot).sum();
        let refused = ranked
            .iter()
            .filter(|each| !each.refusals.is_empty())
            .count();
        let report = json!({ "bodies": bodies, "knot": knot, "refused": refused });
        format!("{}\n", to_string_pretty(&report).unwrap_or_default())
    }
}
