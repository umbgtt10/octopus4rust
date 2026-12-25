// A body with one arm, each method writing it on its own: no crossing, a knot
// of zero.

pub trait Store {
    fn put(&mut self, value: u32);

    fn get(&self) -> u32;
}

pub struct Ledger {
    store: Box<dyn Store>,
}

impl Ledger {
    pub fn new(store: Box<dyn Store>) -> Self {
        Self { store }
    }

    pub fn record(&mut self, value: u32) {
        self.store.put(value);
    }

    pub fn total(&self) -> u32 {
        self.store.get()
    }
}
