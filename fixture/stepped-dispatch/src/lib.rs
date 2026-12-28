// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

pub trait Durable {
    fn set(&mut self, value: u32);
}

pub trait Votes {
    fn mark(&mut self, value: u32);
}

pub enum Command {
    Durable(u32),
    Votes(u32),
}

pub struct Machine {
    durable: Box<dyn Durable>,
    votes: Box<dyn Votes>,
}

impl Machine {
    pub fn direct_then_step(&mut self, value: u32) {
        self.durable.set(value);
        self.handled(Command::Votes(value));
    }

    pub fn direct_two(&mut self, value: u32) {
        self.durable.set(value);
        self.votes.mark(value);
    }

    pub fn handled(&mut self, command: Command) {
        match command {
            Command::Durable(value) => self.durable.set(value),
            Command::Votes(value) => self.votes.mark(value),
        }
    }

    pub fn one_call_two(&mut self, value: u32) {
        self.stepped([Command::Durable(value), Command::Votes(value)]);
    }

    pub fn stepped<const N: usize>(&mut self, commands: [Command; N]) {
        for command in commands {
            match command {
                Command::Durable(value) => {
                    self.durable_stepped(value);
                    self.stepped([Command::Votes(value)]);
                }
                Command::Votes(value) => self.votes.mark(value),
            }
        }
    }

    pub fn two_steps(&mut self, value: u32) {
        self.handled(Command::Durable(value));
        self.handled(Command::Votes(value));
    }

    fn durable_stepped(&mut self, value: u32) {
        match value {
            0 => self.durable.set(0),
            _ => self.durable.set(value),
        }
    }
}
