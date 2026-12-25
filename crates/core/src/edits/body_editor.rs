// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::arm_hand_out::ArmHandOut;
use crate::edits::body_split::BodySplit;
use crate::edits::edit::Edit;
use crate::edits::edit_failure::EditFailure;
use crate::edits::hand_off_narrowing::HandOffNarrowing;
use crate::edits::method_move::MethodMove;
use crate::edits::reaction_naming::ReactionNaming;
use crate::model::body::Body;
use alloc::vec;
use alloc::vec::Vec;

pub struct BodyEditor<'a> {
    body: &'a Body,
}

impl<'a> BodyEditor<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn edited(&self, edits: &[Edit]) -> Result<Vec<Body>, EditFailure> {
        edits
            .iter()
            .try_fold(vec![self.body.clone()], |parts, edit| {
                Self::spread(edit, parts)
            })
    }

    fn applied(edit: &Edit, body: Body) -> Result<Vec<Body>, EditFailure> {
        match edit {
            Edit::MoveMethod { method } => {
                MethodMove::new(method).applied(body).map(|body| vec![body])
            }
            Edit::HandOut { arm } => ArmHandOut::new(arm).applied(body).map(|body| vec![body]),
            Edit::Reaction { from, to } => ReactionNaming::new(from, to)
                .applied(body)
                .map(|body| vec![body]),
            Edit::Split { groups } => BodySplit::new(groups).applied(body),
            Edit::Narrow { method } => HandOffNarrowing::new(method)
                .applied(body)
                .map(|body| vec![body]),
        }
    }

    fn spread(edit: &Edit, parts: Vec<Body>) -> Result<Vec<Body>, EditFailure> {
        let results: Vec<(Body, Result<Vec<Body>, EditFailure>)> = parts
            .into_iter()
            .map(|part| {
                let result = Self::applied(edit, part.clone());
                (part, result)
            })
            .collect();
        let failure = results.iter().find_map(|(_, result)| result.clone().err());
        match (results.iter().any(|(_, result)| result.is_ok()), failure) {
            (false, Some(failure)) => Err(failure),
            _ => Ok(results
                .into_iter()
                .flat_map(|(part, result)| result.unwrap_or_else(|_| vec![part]))
                .collect()),
        }
    }
}
