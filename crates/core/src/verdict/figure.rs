// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Figure {
    Crossings,
    Knot,
}

impl Figure {
    pub fn name(&self) -> &'static str {
        self.pick("crossings", "knot")
    }

    pub fn pick<T>(&self, crossings: T, knot: T) -> T {
        match self {
            Figure::Crossings => crossings,
            Figure::Knot => knot,
        }
    }
}
