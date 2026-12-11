use crate::worlds::identification::WorldId;

pub mod collection;
pub mod identification;

pub struct World {
    id: WorldId,
}

impl World {
    pub fn new(id: WorldId) -> Self {
        Self { id }
    }

    pub fn id(&self) -> WorldId {
        self.id
    }
}
