// A record handed to a function of the crate is followed into it; one handed
// outside it is taken as writing every arm given, and named unresolved.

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

fn settle(parts: &mut Parts) {
    parts.store.put(1);
    parts.clock.tick();
}

impl Hub {
    pub fn followed(&mut self) {
        settle(&mut self.parts);
    }

    pub fn unresolved(&mut self) {
        drop(&mut self.parts);
    }
}
