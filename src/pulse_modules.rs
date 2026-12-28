use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pulse {
    #[default]
    Low,
    High,
}

impl std::fmt::Display for Pulse {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Pulse::Low => write!(f, "low"),
            Pulse::High => write!(f, "high"),
        }
    }
}

pub trait PulseModule {
    fn get_dest_modules(&self) -> &Vec<String>;
    fn get_next_pulse(&mut self, recieved_pulse: &Pulse, sender: &str) -> Option<Pulse>;
}

#[derive(Debug, Default)]
pub struct FlipFlop {
    dest_modules: Vec<String>,
    on: bool,
}

impl FlipFlop {
    pub fn new(dest_modules: Vec<String>) -> Self {
        Self {
            dest_modules,
            on: false,
        }
    }
}

impl PulseModule for FlipFlop {
    fn get_dest_modules(&self) -> &Vec<String> {
        &self.dest_modules
    }

    fn get_next_pulse(&mut self, recieved_pulse: &Pulse, _sender: &str) -> Option<Pulse> {
        match recieved_pulse {
            Pulse::Low => {
                self.on = !self.on; // flip
                Some(if self.on { Pulse::High } else { Pulse::Low })
            }
            Pulse::High => None, // no pulse needed&String
        }
    }
}

#[derive(Debug, Default)]
pub struct Conjunction {
    dest_modules: Vec<String>,
    inputs_last_pulse: HashMap<String, Pulse>,
}

impl Conjunction {
    pub fn new(dest_modules: Vec<String>, inputs_last_pulse: HashMap<String, Pulse>) -> Self {
        Self {
            dest_modules,
            inputs_last_pulse,
        }
    }
}

impl PulseModule for Conjunction {
    fn get_dest_modules(&self) -> &Vec<String> {
        &self.dest_modules
    }

    fn get_next_pulse(&mut self, recieved_pulse: &Pulse, sender: &str) -> Option<Pulse> {
        *self
            .inputs_last_pulse
            .entry(sender.to_string())
            .or_default() = *recieved_pulse;

        if self.inputs_last_pulse.values().all(|p| *p == Pulse::High) {
            Some(Pulse::Low)
        } else {
            Some(Pulse::High)
        }
    }
}

#[derive(Debug, Default)]
pub struct Broadcaster {
    dest_modules: Vec<String>,
}

impl Broadcaster {
    pub fn new(dest_modules: Vec<String>) -> Self {
        Self { dest_modules }
    }
}

impl PulseModule for Broadcaster {
    fn get_dest_modules(&self) -> &Vec<String> {
        &self.dest_modules
    }

    fn get_next_pulse(&mut self, recieved_pulse: &Pulse, _sender: &str) -> Option<Pulse> {
        Some(*recieved_pulse)
    }
}
