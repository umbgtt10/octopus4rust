// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::measures::method_kind::MethodKind;
use crate::measures::reach::Reach;
use crate::model::access::Access;
use crate::model::body::Body;
use crate::model::method_path::MethodPath;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

const CROSSED: usize = 2;

pub struct MethodMeasure<'a> {
    body: &'a Body,
    method: usize,
}

impl<'a> MethodMeasure<'a> {
    pub fn new(body: &'a Body, method: usize) -> Self {
        Self { body, method }
    }

    pub fn all_written(&self) -> Vec<usize> {
        self.paths()
            .iter()
            .flat_map(Self::writes)
            .collect::<BTreeSet<usize>>()
            .into_iter()
            .collect()
    }

    pub fn kind(&self) -> MethodKind {
        if self.written().len() >= CROSSED {
            return MethodKind::Crossing;
        }
        if self
            .paths()
            .iter()
            .any(|path| Self::touched(path).len() >= CROSSED)
        {
            return MethodKind::Join;
        }
        match Reach::new(self.body).of(self.method).len() {
            0 => MethodKind::Own,
            1 => MethodKind::PassThrough,
            _ => MethodKind::Route,
        }
    }

    pub fn knot(&self) -> usize {
        self.written().len().saturating_sub(1)
    }

    pub fn only_read(&self) -> Vec<usize> {
        let written = self.all_written();
        self.paths()
            .iter()
            .flat_map(Self::touched)
            .filter(|arm| !written.contains(arm))
            .collect::<BTreeSet<usize>>()
            .into_iter()
            .collect()
    }

    pub fn written(&self) -> Vec<usize> {
        self.paths()
            .iter()
            .map(Self::writes)
            .max_by_key(BTreeSet::len)
            .unwrap_or_default()
            .into_iter()
            .collect()
    }

    fn paths(&self) -> &'a [MethodPath] {
        self.body
            .methods
            .get(self.method)
            .map_or(&[], |method| method.paths.as_slice())
    }

    fn touched(path: &MethodPath) -> BTreeSet<usize> {
        path.touches.iter().map(|touch| touch.arm).collect()
    }

    fn writes(path: &MethodPath) -> BTreeSet<usize> {
        path.touches
            .iter()
            .filter(|touch| touch.access == Access::Write)
            .map(|touch| touch.arm)
            .collect()
    }
}
