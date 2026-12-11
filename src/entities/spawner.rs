use crate::{components::Component, entities::Entity, worlds::World};

pub struct EntitySpawner<'w> {
    world: &'w mut World,
    entity: Entity,
}

impl<'w> EntitySpawner<'w> {
    pub fn new(world: &'w mut World, entity: Entity) -> Self {
        Self { world, entity }
    }

    pub fn insert<T: Component>(self, component: T) -> Self {
        let _ = self
            .world
            .insert(self.entity, component)
            .expect("newly spawned entity should be valid");
        self
    }

    pub fn id(&self) -> Entity {
        self.entity
    }
}
