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
    pub fn opened(&mut self, value: u32) {
        self.store.put(value);
        self.log.write(value);
    }

    pub fn credited(&mut self, value: u32) {
        self.store.put(value + 1);
        self.log.write(value);
    }

    pub fn debited(&mut self, value: u32) {
        self.log.write(value);
        self.store.put(value - 1);
    }

    pub fn frozen(&mut self) {
        self.store.put(0);
        self.log.write(0);
    }

    pub fn thawed(&mut self) {
        self.log.write(1);
        self.store.put(1);
    }

    pub fn closed(&mut self, value: u32) {
        self.store.put(value * 2);
        self.log.write(value * 2);
    }
}
