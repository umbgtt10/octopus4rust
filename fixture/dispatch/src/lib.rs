// A dispatch handing each case to one arm: a route, no crossing.

pub trait Store {
    fn put(&mut self, value: u32);
}

pub trait Log {
    fn write(&mut self, line: u32);
}

pub enum Input {
    Value(u32),
    Line(u32),
}

pub struct Router {
    store: Box<dyn Store>,
    log: Box<dyn Log>,
}

impl Router {
    pub fn route(&mut self, input: Input) {
        match input {
            Input::Value(value) => self.store.put(value),
            Input::Line(line) => self.log.write(line),
        }
    }
}
