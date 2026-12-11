use crate::{plugin::Plugin, schedules::Schedule, worlds::collection::Worlds};
use std::thread::{self, JoinHandle};

pub struct Engine {
    worlds: Worlds,
    schedule: Schedule,
}

pub struct EngineHandle {
    pub thread: JoinHandle<()>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Self {
            worlds: Worlds::default(),
            schedule: Schedule::default(),
        }
    }

    pub fn add_plugin(&mut self, plugin: impl Plugin) -> &mut Self {
        plugin.build(self);
        self
    }

    pub fn add_system(&mut self, system: impl FnMut() + Send + 'static) -> &mut Self {
        self.schedule.add_system(system);
        self
    }

    pub fn worlds(&self) -> &Worlds {
        &self.worlds
    }

    pub fn worlds_mut(&mut self) -> &mut Worlds {
        &mut self.worlds
    }

    /// Runs the engine in the current thread. If you need an external receiver, use
    /// `run_non_blocking` instead.
    pub fn run(mut self) {
        self.process();
    }

    /// Runs the engine in a seperate thread and returns its channels.
    /// The caller must keep the process alive.
    pub fn run_non_blocking(mut self) -> EngineHandle {
        let thread = thread::spawn(move || {
            self.process();
        });

        EngineHandle { thread }
    }

    fn process(&mut self) {
        loop {
            self.schedule.run();
        }
    }
}
