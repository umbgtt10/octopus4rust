// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

const SHOWN: usize = 3;

pub struct MethodList<'a> {
    names: &'a [String],
}

impl<'a> MethodList<'a> {
    pub fn new(names: &'a [String]) -> Self {
        Self { names }
    }

    pub fn text(&self) -> String {
        let shown = self
            .names
            .iter()
            .take(SHOWN)
            .map(String::as_str)
            .collect::<Vec<&str>>()
            .join(", ");
        let more = match self.names.len() > SHOWN {
            true => ", ...",
            false => "",
        };
        match self.names.len() {
            0 => String::from("no method"),
            1 => format!("1 method: {shown}"),
            count => format!("{count} methods: {shown}{more}"),
        }
    }
}
