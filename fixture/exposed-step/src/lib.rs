// A public method the body itself calls and no production code outside it
// does: an exposed step, public only so that tests can reach it.

pub trait Store {
    fn put(&mut self, value: u32);
}

pub struct Ledger {
    store: Box<dyn Store>,
}

impl Ledger {
    pub fn record(&mut self, value: u32) {
        self.step(value);
    }

    pub fn step(&mut self, value: u32) {
        self.store.put(value);
    }
}

pub fn drive(ledger: &mut Ledger) {
    ledger.record(1);
}
