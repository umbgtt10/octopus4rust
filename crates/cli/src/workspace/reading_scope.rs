// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadingScope {
    pub exclude: Vec<String>,
    pub written: Vec<String>,
    pub read: Vec<String>,
}
