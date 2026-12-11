use std::collections::HashMap;

use crate::worlds::{World, identification::WorldId};

#[derive(Default)]
pub struct Worlds {
    worlds: HashMap<WorldId, World>,
}

impl Worlds {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(&mut self) -> Option<WorldId> {
        let id = WorldId::next()?;
        self.worlds.insert(id, World::new(id));
        Some(id)
    }

    pub fn get(&self, id: WorldId) -> Option<&World> {
        self.worlds.get(&id)
    }

    pub fn get_mut(&mut self, id: WorldId) -> Option<&mut World> {
        self.worlds.get_mut(&id)
    }

    pub fn remove(&mut self, id: WorldId) -> Option<World> {
        self.worlds.remove(&id)
    }

    pub fn iter(&self) -> impl Iterator<Item = (WorldId, &World)> {
        self.worlds.iter().map(|(&id, world)| (id, world))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (WorldId, &mut World)> {
        self.worlds.iter_mut().map(|(&id, world)| (id, world))
    }
}
