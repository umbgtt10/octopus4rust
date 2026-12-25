// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::report::edit_report::EditReport;
use crate::command::what_if::figures_line::FiguresLine;
use octopus4rust::edits::edited_body::EditedBody;

pub struct TrialText<'a> {
    edited: &'a [EditedBody<'a>],
}

impl<'a> TrialText<'a> {
    pub fn new(edited: &'a [EditedBody<'a>]) -> Self {
        Self { edited }
    }

    pub fn text(&self) -> String {
        let edited = self.edited;
        let bodies: String = edited.iter().map(Self::body_text).collect();
        let over = match edited.len() {
            1 => String::from("1 body"),
            count => format!("{count} bodies"),
        };
        let before: usize = edited.iter().map(|each| each.before.knot).sum();
        let after: usize = edited
            .iter()
            .flat_map(|each| each.after.iter())
            .map(|part| part.figures.knot)
            .sum();
        format!(
            "{bodies}octopus4rust: what-if over {over}, knot {before} -> {after}, nothing written\n"
        )
    }

    fn body_text(edited: &EditedBody) -> String {
        let edits: String = edited
            .edits
            .iter()
            .map(|edit| format!("  edit      {}\n", EditReport::new(edit).line()))
            .collect();
        let width = edited
            .after
            .iter()
            .map(|part| part.name.len())
            .max()
            .unwrap_or_default();
        let after: String = edited
            .after
            .iter()
            .enumerate()
            .map(|(at, part)| {
                let label = match at {
                    0 => "  after     ",
                    _ => "            ",
                };
                format!(
                    "{label}{:<width$}   {}\n",
                    part.name,
                    FiguresLine::new(part.figures).line()
                )
            })
            .collect();
        format!(
            "{}:{}  {}\n{edits}  before    {}\n{after}",
            edited.body.file,
            edited.body.line,
            edited.body.name,
            FiguresLine::new(edited.before).line(),
        )
    }
}
