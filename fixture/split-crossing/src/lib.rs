// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

pub trait Store {
    fn put(&mut self, value: u32);
}

pub trait Log {
    fn write(&mut self, line: u32);
}

pub struct Ledger {
    store: Box<dyn Store>,
    log: Box<dyn Log>,
}

impl Ledger {
    pub fn record(&mut self, value: u32) {
        self.stored(value);
        self.logged(value);
    }

    fn stored(&mut self, value: u32) {
        self.store.put(value);
    }

    fn logged(&mut self, value: u32) {
        self.log.write(value);
    }
}
