// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::chains::chain_kind::ChainKind;
use octopus4rust::model::arm::Arm;

pub struct ArmChains<'a> {
    arms: &'a [Arm],
}

impl<'a> ArmChains<'a> {
    pub fn new(arms: &'a [Arm]) -> Self {
        Self { arms }
    }

    pub fn kind(&self, chain: &[String]) -> ChainKind {
        let joined = chain.join(".");
        if let Some(arm) = self.arms.iter().position(|arm| arm.name == joined) {
            return ChainKind::Arm(arm);
        }
        let prefix = format!("{joined}.");
        let below: Vec<usize> = self
            .arms
            .iter()
            .enumerate()
            .filter(|(_, arm)| chain.is_empty() || arm.name.starts_with(&prefix))
            .map(|(position, _)| position)
            .collect();
        match below.is_empty() {
            true => ChainKind::Neither,
            false => ChainKind::Record(below),
        }
    }
}
