// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

pub trait Store {
    fn put(&mut self, value: u32);
}

pub trait Log {
    fn write(&mut self, line: u32);
}

pub struct Hub {
    store: Box<dyn Store>,
    log: Box<dyn Log>,
}

impl Hub {
    pub fn record(&mut self, value: u32) {
        self.store.put(value);
        self.log.write(value);
    }

    pub fn replay(&mut self, value: u32) {
        self.log.write(value);
        self.store.put(value);
    }
}
