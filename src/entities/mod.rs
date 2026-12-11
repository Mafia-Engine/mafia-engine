use crate::worlds::identification::WorldId;

pub mod allocator;
pub mod spawner;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidEntity(pub Entity);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Entity {
    pub world: WorldId,
    pub index: u64,
    pub generation: u64,
}

impl Entity {
    pub fn world(&self) -> WorldId {
        self.world
    }
}
