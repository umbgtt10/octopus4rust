// A record reached through a `let` alias and through destructuring: both
// crossings are found.

pub trait Store {
    fn put(&mut self, value: u32);
}

pub trait Clock {
    fn tick(&mut self);
}

pub struct Parts {
    pub store: Box<dyn Store>,
    pub clock: Box<dyn Clock>,
}

pub struct Hub {
    parts: Parts,
}

impl Hub {
    pub fn aliased(&mut self) {
        let parts = &mut self.parts;
        parts.store.put(1);
        parts.clock.tick();
    }

    pub fn destructured(&mut self) {
        let Parts { store, clock } = &mut self.parts;
        store.put(1);
        clock.tick();
    }
}
