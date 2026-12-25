// A trait whose methods take `&self` but whose implementation holds a `Cell`
// is written: bumping it and writing a store on one path is a crossing.

use std::cell::Cell;

pub trait Counter {
    fn bump(&self);
}

pub trait Store {
    fn put(&mut self, value: u32);
}

pub struct Shared {
    count: Cell<u32>,
}

impl Counter for Shared {
    fn bump(&self) {
        self.count.set(self.count.get() + 1);
    }
}

pub struct Ledger {
    counter: Box<dyn Counter>,
    store: Box<dyn Store>,
}

impl Ledger {
    pub fn record(&mut self, value: u32) {
        self.counter.bump();
        self.store.put(value);
    }
}
