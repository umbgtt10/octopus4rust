// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::measures::arm_pair::ArmPair;
use crate::measures::body_figures::BodyFigures;
use crate::measures::method_kind::MethodKind;
use crate::measures::method_measure::MethodMeasure;
use crate::measures::reach::Reach;
use crate::model::access::Access;
use crate::model::body::Body;
use crate::model::method_path::MethodPath;
use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::cmp::Reverse;

pub struct BodyMeasure<'a> {
    body: &'a Body,
}

impl<'a> BodyMeasure<'a> {
    pub fn new(body: &'a Body) -> Self {
        Self { body }
    }

    pub fn exposed(&self, index: usize) -> bool {
        let method = &self.body.methods[index];
        method.public
            && !method.called_outside
            && self
                .body
                .methods
                .iter()
                .any(|caller| caller.calls.contains(&method.name))
    }

    pub fn figures(&self) -> BodyFigures {
        let kinds = self.kinds();
        let count = |kind: MethodKind| kinds.iter().filter(|each| **each == kind).count();
        BodyFigures {
            arms: self.body.arms.len(),
            crossings: count(MethodKind::Crossing),
            knot: self
                .indices()
                .map(|index| MethodMeasure::new(self.body, index).knot())
                .sum(),
            pairs: self.pairs().len(),
            methods: self.body.methods.len(),
            public: self
                .body
                .methods
                .iter()
                .filter(|method| method.public)
                .count(),
            joins: count(MethodKind::Join),
            pass_throughs: count(MethodKind::PassThrough),
            routes: count(MethodKind::Route),
            exposed_steps: self.indices().filter(|index| self.exposed(*index)).count(),
            wide_hand_offs: self
                .body
                .methods
                .iter()
                .flat_map(|method| method.helpers.iter())
                .filter(|helper| helper.touched.len() < helper.given.len())
                .count(),
            reach: self
                .indices()
                .map(|index| Reach::new(self.body).of(index).len())
                .max()
                .unwrap_or(0),
        }
    }

    pub fn kinds(&self) -> Vec<MethodKind> {
        self.indices()
            .map(|index| MethodMeasure::new(self.body, index).kind())
            .collect()
    }

    pub fn pairs(&self) -> Vec<ArmPair> {
        let mut writers: BTreeMap<WrittenPair, BTreeSet<usize>> = BTreeMap::new();
        for (index, method) in self.body.methods.iter().enumerate() {
            for pair in method.paths.iter().flat_map(Self::written_pairs) {
                writers.entry(pair).or_default().insert(index);
            }
        }
        let mut pairs: Vec<ArmPair> = writers
            .into_iter()
            .map(|(pair, methods)| ArmPair {
                first: pair.first,
                second: pair.second,
                methods: methods.into_iter().collect(),
            })
            .collect();
        pairs.sort_by_key(|pair| Reverse(pair.methods.len()));
        pairs
    }

    fn indices(&self) -> impl Iterator<Item = usize> {
        0..self.body.methods.len()
    }

    fn written_pairs(path: &MethodPath) -> Vec<WrittenPair> {
        let written: Vec<usize> = path
            .touches
            .iter()
            .filter(|touch| touch.access == Access::Write)
            .map(|touch| touch.arm)
            .collect::<BTreeSet<usize>>()
            .into_iter()
            .collect();
        written
            .iter()
            .enumerate()
            .flat_map(|(at, first)| {
                written[at + 1..].iter().map(move |second| WrittenPair {
                    first: *first,
                    second: *second,
                })
            })
            .collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct WrittenPair {
    pub first: usize,
    pub second: usize,
}
