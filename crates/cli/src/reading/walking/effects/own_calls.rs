// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::reading::walking::effects::body_frame::BodyFrame;

const SELF_TYPE: &str = "Self";

pub struct OwnCalls<'a> {
    frame: &'a BodyFrame,
}

impl<'a> OwnCalls<'a> {
    pub fn new(frame: &'a BodyFrame) -> Self {
        Self { frame }
    }

    pub fn method(&self, receiver: &[String], method: &str) -> Option<String> {
        (receiver.is_empty() && self.frame.own.contains(method)).then(|| String::from(method))
    }

    pub fn path(&self, segments: &[String]) -> Option<String> {
        match segments {
            [owner, name]
                if (owner == SELF_TYPE || *owner == self.frame.self_type)
                    && self.frame.own.contains(name) =>
            {
                Some(name.clone())
            }
            _ => None,
        }
    }
}
