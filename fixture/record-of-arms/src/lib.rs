// A record bundling three arms gives its holder three; reading one and writing
// another on one path is a join. The record itself is never judged.

pub trait Store {
    fn put(&mut self, value: u32);
}

pub trait Clock {
    fn now(&self) -> u32;
}

pub trait Log {
    fn write(&mut self, line: u32);
}

pub struct Parts {
    pub store: Box<dyn Store>,
    pub clock: Box<dyn Clock>,
    pub log: Box<dyn Log>,
}

pub struct Hub {
    parts: Parts,
}

impl Hub {
    pub fn step(&mut self) {
        let now = self.parts.clock.now();
        self.parts.store.put(now);
    }
}
