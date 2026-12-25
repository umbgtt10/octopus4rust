// A builder and a body whose every method constructs are composition roots:
// assembling arms is their job.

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
    pub fn new(store: Box<dyn Store>, log: Box<dyn Log>) -> Self {
        Self { store, log }
    }
}

pub struct LedgerBuilder {
    store: Option<Box<dyn Store>>,
    log: Option<Box<dyn Log>>,
}

impl LedgerBuilder {
    pub fn with_store(self, store: Box<dyn Store>) -> Self {
        Self {
            store: Some(store),
            ..self
        }
    }

    pub fn build(self) -> Ledger {
        Ledger::new(self.store.unwrap(), self.log.unwrap())
    }
}
