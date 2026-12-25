// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::model::arm::Arm;
use crate::model::method::Method;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Body {
    pub name: String,
    pub file: String,
    pub line: usize,
    pub arms: Vec<Arm>,
    pub methods: Vec<Method>,
    pub builder: bool,
}
