#[derive(Default)]
pub struct Schedule {
    systems: Vec<Box<dyn FnMut() + Send>>,
}

impl Schedule {
    pub fn add_system(&mut self, system: impl FnMut() + Send + 'static) {
        self.systems.push(Box::new(system));
    }

    pub fn run(&mut self) {
        for system in &mut self.systems {
            system();
        }
    }
}
