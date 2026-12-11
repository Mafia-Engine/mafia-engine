use mafia_engine::prelude::*;

fn main() {
    let mut engine = Engine::new();
    engine.add_plugin(GlobalPlugin);
    engine.run();
}

pub struct GlobalPlugin;
impl Plugin for GlobalPlugin {
    fn build(&self, engine: &mut Engine) {
        println!("Global Plugin building.");
        engine.add_system(example_system);
    }
}

fn example_system() {
    println!("Example System is running.");
}
