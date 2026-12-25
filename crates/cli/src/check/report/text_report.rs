// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::check::report::ranked_body::RankedBody;
use crate::check::report::refusal_report::RefusalReport;

pub struct TextReport<'a> {
    ranked: &'a [RankedBody<'a>],
}

impl<'a> TextReport<'a> {
    pub fn new(ranked: &'a [RankedBody<'a>]) -> Self {
        Self { ranked }
    }

    pub fn text(&self) -> String {
        let ranked = self.ranked;
        let knot: usize = ranked.iter().map(|each| each.figures.knot).sum();
        let read = match ranked.len() {
            1 => String::from("1 body read"),
            count => format!("{count} bodies read"),
        };
        let bodies: String = ranked.iter().map(Self::body_text).collect();
        let refused = match ranked
            .iter()
            .filter(|each| !each.refusals.is_empty())
            .count()
        {
            0 => String::new(),
            count => format!(", {count} refused"),
        };
        format!("{bodies}octopus4rust: {read}, knot {knot}{refused}\n")
    }

    fn body_text(ranked: &RankedBody) -> String {
        let figures = &ranked.figures;
        let root = if ranked.root {
            "  composition root"
        } else {
            ""
        };
        let unresolved = match ranked.unresolved.is_empty() {
            true => String::new(),
            false => format!("  unresolved hand-offs  {}\n", ranked.unresolved.join(", ")),
        };
        let refusals: String = ranked
            .refusals
            .iter()
            .map(|refusal| format!("  refused   {}\n", RefusalReport::new(*refusal).line()))
            .collect();
        format!(
            "{}:{}  {}{root}\n  arms      {}\n  crossings {}\n  knot      {}\n  methods   {} ({} public, {} exposed steps)   pairs {}   reach {}\n  joins {}   pass-throughs {}   routes {}\n{unresolved}{refusals}",
            ranked.body.file,
            ranked.body.line,
            ranked.body.name,
            figures.arms,
            figures.crossings,
            figures.knot,
            figures.methods,
            figures.public,
            figures.exposed_steps,
            figures.pairs,
            figures.reach,
            figures.joins,
            figures.pass_throughs,
            figures.routes,
        )
    }
}
