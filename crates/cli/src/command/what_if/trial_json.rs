// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::report::edit_report::EditReport;
use crate::check::report::figures_report::FiguresReport;
use octopus4rust::edits::edited_body::EditedBody;
use serde_json::Value;
use serde_json::json;
use serde_json::to_string_pretty;

pub struct TrialJson<'a> {
    edited: &'a [EditedBody<'a>],
}

impl<'a> TrialJson<'a> {
    pub fn new(edited: &'a [EditedBody<'a>]) -> Self {
        Self { edited }
    }

    pub fn text(&self) -> String {
        let edited = self.edited;
        let report = json!({
            "bodies": edited.iter().map(Self::body).collect::<Vec<Value>>(),
            "knot_before": edited.iter().map(|each| each.before.knot).sum::<usize>(),
            "knot_after": edited
                .iter()
                .flat_map(|each| each.after.iter())
                .map(|part| part.figures.knot)
                .sum::<usize>(),
        });
        format!("{}\n", to_string_pretty(&report).unwrap_or_default())
    }

    fn body(edited: &EditedBody) -> Value {
        json!({
            "name": edited.body.name,
            "file": edited.body.file,
            "line": edited.body.line,
            "edits": edited
                .edits
                .iter()
                .map(|edit| EditReport::new(edit).value())
                .collect::<Vec<Value>>(),
            "before": FiguresReport::new(edited.before).value(),
            "after": edited
                .after
                .iter()
                .map(|part| json!({
                    "name": part.name,
                    "figures": FiguresReport::new(part.figures).value(),
                }))
                .collect::<Vec<Value>>(),
        })
    }
}
