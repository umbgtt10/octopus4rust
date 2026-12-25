// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::model::helper_call::HelperCall;
use crate::model::method_path::MethodPath;
use crate::model::receiver::Receiver;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Method {
    pub name: String,
    pub line: usize,
    pub public: bool,
    pub receiver: Receiver,
    pub paths: Vec<MethodPath>,
    pub calls: Vec<String>,
    pub called_outside: bool,
    pub unresolved: Vec<String>,
    pub helpers: Vec<HelperCall>,
}
