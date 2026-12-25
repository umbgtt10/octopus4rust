// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::edits::arm_lookup::ArmLookup;
use crate::edits::arm_renumbering::ArmRenumbering;
use crate::edits::edit_failure::EditFailure;
use crate::model::body::Body;
use crate::model::method::Method;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub struct BodySplit<'a> {
    groups: &'a [Vec<String>],
}

impl<'a> BodySplit<'a> {
    pub fn new(groups: &'a [Vec<String>]) -> Self {
        Self { groups }
    }

    pub fn applied(&self, body: Body) -> Result<Vec<Body>, EditFailure> {
        if self.groups.is_empty() {
            return Ok(vec![body]);
        }
        let lookup = ArmLookup::new(&body.arms);
        let groups = self
            .groups
            .iter()
            .map(|group| group.iter().map(|name| lookup.index(name)).collect())
            .collect::<Result<Vec<Vec<usize>>, EditFailure>>()?;
        let listed: Vec<usize> = groups
            .iter()
            .flatten()
            .copied()
            .collect::<BTreeSet<usize>>()
            .into_iter()
            .collect();
        Ok(groups
            .iter()
            .zip(self.groups)
            .enumerate()
            .map(|(at, (group, names))| Self::part(&body, group, &listed, at == 0, names))
            .collect())
    }

    fn part(body: &Body, group: &[usize], listed: &[usize], first: bool, names: &[String]) -> Body {
        let methods: Vec<Method> = body
            .methods
            .iter()
            .filter(|method| {
                Self::touches(method, group) || (first && !Self::touches(method, listed))
            })
            .cloned()
            .collect();
        let shared = (0..body.arms.len())
            .filter(|arm| !listed.contains(arm))
            .filter(|arm| methods.iter().any(|method| Self::touches(method, &[*arm])));
        let kept: Vec<usize> = group.iter().copied().chain(shared).collect();
        Body {
            name: format!("{}[{}]", body.name, names.join(", ")),
            arms: kept.iter().map(|arm| body.arms[*arm].clone()).collect(),
            methods: ArmRenumbering::new(&kept).methods(methods),
            ..body.clone()
        }
    }

    fn touches(method: &Method, arms: &[usize]) -> bool {
        method
            .paths
            .iter()
            .flat_map(|path| path.touches.iter())
            .any(|touch| arms.contains(&touch.arm))
    }
}
