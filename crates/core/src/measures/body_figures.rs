// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BodyFigures {
    pub arms: usize,
    pub crossings: usize,
    pub knot: usize,
    pub pairs: usize,
    pub methods: usize,
    pub public: usize,
    pub joins: usize,
    pub pass_throughs: usize,
    pub routes: usize,
    pub exposed_steps: usize,
    pub wide_hand_offs: usize,
    pub reach: usize,
}
