// One path writing two arms: a crossing, a knot of one, one pair.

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
        self.store.put(value);
        self.log.write(value);
    }
}
