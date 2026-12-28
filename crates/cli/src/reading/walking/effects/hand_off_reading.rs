// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::chains::argument::Argument;
use crate::reading::walking::chains::arm_chains::ArmChains;
use crate::reading::walking::chains::chain_kind::ChainKind;
use crate::reading::walking::effects::hand_off::HandOff;
use octopus4rust::model::access::Access;
use octopus4rust::model::arm::Arm;
use octopus4rust::model::arm_touch::ArmTouch;

pub struct HandOffReading<'a> {
    arms: &'a [Arm],
}

impl<'a> HandOffReading<'a> {
    pub fn new(arms: &'a [Arm]) -> Self {
        Self { arms }
    }

    pub fn read(&self, arguments: &[Argument]) -> HandOff {
        let kinds: Vec<(&Argument, ChainKind)> = arguments
            .iter()
            .filter_map(|argument| {
                argument
                    .chain
                    .as_deref()
                    .map(|chain| (argument, ArmChains::new(self.arms).kind(chain)))
            })
            .collect();
        let handed: Vec<usize> = kinds
            .iter()
            .flat_map(|(_, kind)| match kind {
                ChainKind::Arm(arm) => vec![*arm],
                ChainKind::Record(arms) => arms.clone(),
                ChainKind::Neither => Vec::new(),
            })
            .collect();
        let record = kinds
            .iter()
            .any(|(_, kind)| matches!(kind, ChainKind::Record(_)));
        match (handed.as_slice(), record) {
            ([], _) => HandOff::Nothing,
            ([arm], false) => {
                let shared = kinds
                    .iter()
                    .any(|(argument, kind)| matches!(kind, ChainKind::Arm(_)) && argument.shared);
                HandOff::Lent(ArmTouch {
                    arm: *arm,
                    access: if shared { Access::Read } else { Access::Write },
                })
            }
            _ if kinds
                .iter()
                .filter(|(_, kind)| !matches!(kind, ChainKind::Neither))
                .all(|(argument, _)| argument.shared) =>
            {
                HandOff::Borrowed(handed)
            }
            _ => HandOff::Shared(handed),
        }
    }
}
