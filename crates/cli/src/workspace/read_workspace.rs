// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use octopus4rust::model::body::Body;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadWorkspace {
    pub bodies: Vec<Body>,
    pub files: Vec<String>,
}
