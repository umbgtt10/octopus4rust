// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::verdict::figure::Figure;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Reached {
        figure: Figure,
        value: usize,
        threshold: usize,
    },
    Risen {
        figure: Figure,
        value: usize,
        recorded: usize,
    },
}
