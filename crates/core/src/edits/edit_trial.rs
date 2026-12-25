// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::body_edit::BodyEdit;
use crate::edits::body_editor::BodyEditor;
use crate::edits::edit::Edit;
use crate::edits::edited_body::EditedBody;
use crate::edits::part_figures::PartFigures;
use crate::edits::trial_failure::TrialFailure;
use crate::measures::body_measure::BodyMeasure;
use crate::model::body::Body;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub struct EditTrial<'a> {
    bodies: &'a [Body],
}

impl<'a> EditTrial<'a> {
    pub fn new(bodies: &'a [Body]) -> Self {
        Self { bodies }
    }

    pub fn tried(&self, edits: &[BodyEdit]) -> Result<Vec<EditedBody<'a>>, TrialFailure> {
        Self::grouped(edits)
            .into_iter()
            .map(|(named, edits)| self.edited(named, edits))
            .collect()
    }

    fn body(&self, named: &BodyEdit) -> Result<&'a Body, TrialFailure> {
        let name = named.body.as_str();
        let named_bodies: Vec<&'a Body> = self
            .bodies
            .iter()
            .filter(|body| body.name == name)
            .filter(|body| named.file.as_ref().is_none_or(|file| *file == body.file))
            .collect();
        match named_bodies.as_slice() {
            [body] => Ok(body),
            [] => Err(TrialFailure::UnknownBody {
                name: match &named.file {
                    Some(file) => format!("{name}@{file}"),
                    None => String::from(name),
                },
            }),
            _ => Err(TrialFailure::SharedName {
                name: String::from(name),
                places: named_bodies
                    .iter()
                    .map(|body| format!("{}:{}", body.file, body.line))
                    .collect(),
            }),
        }
    }

    fn edited(&self, named: &BodyEdit, edits: Vec<Edit>) -> Result<EditedBody<'a>, TrialFailure> {
        let body = self.body(named)?;
        let parts = BodyEditor::new(body)
            .edited(&edits)
            .map_err(|failure| TrialFailure::Edit {
                body: named.body.clone(),
                failure,
            })?;
        Ok(EditedBody {
            body,
            edits,
            before: BodyMeasure::new(body).figures(),
            after: parts
                .iter()
                .map(|part| PartFigures {
                    name: part.name.clone(),
                    figures: BodyMeasure::new(part).figures(),
                })
                .collect(),
        })
    }

    fn grouped(edits: &[BodyEdit]) -> Vec<(&BodyEdit, Vec<Edit>)> {
        let mut grouped: Vec<(&BodyEdit, Vec<Edit>)> = Vec::new();
        for each in edits {
            match grouped
                .iter_mut()
                .find(|(named, _)| named.body == each.body && named.file == each.file)
            {
                Some((_, listed)) => listed.push(each.edit.clone()),
                None => grouped.push((each, vec![each.edit.clone()])),
            }
        }
        grouped
    }
}
