// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::report::body_ranking::BodyRanking;
use crate::report::ranked_body::RankedBody;
use octopus4rust::model::body::Body;

pub struct TextReport<'a> {
    bodies: &'a [Body],
}

impl<'a> TextReport<'a> {
    pub fn new(bodies: &'a [Body]) -> Self {
        Self { bodies }
    }

    pub fn text(&self) -> String {
        let ranked = BodyRanking::new(self.bodies).ranked();
        let knot: usize = ranked.iter().map(|each| each.figures.knot).sum();
        let read = match ranked.len() {
            1 => String::from("1 body read"),
            count => format!("{count} bodies read"),
        };
        let bodies: String = ranked.iter().map(Self::body_text).collect();
        format!("{bodies}octopus4rust: {read}, knot {knot}\n")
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
        format!(
            "{}:{}  {}{root}\n  arms      {}\n  crossings {}\n  knot      {}\n  methods   {} ({} public, {} exposed steps)   pairs {}   reach {}\n  joins {}   pass-throughs {}   routes {}\n{unresolved}",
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
