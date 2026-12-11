use crate::{
    components::{Component, store::ComponentStore},
    entities::{Entity, InvalidEntity, allocator::EntityAllocator},
    worlds::identification::WorldId,
};

pub mod collection;
pub mod identification;

pub struct World {
    id: WorldId,
    entities: EntityAllocator,
    components: ComponentStore,
}

impl World {
    pub fn new(id: WorldId) -> Self {
        Self {
            id,
            entities: EntityAllocator::new(id),
            components: ComponentStore::default(),
        }
    }

    pub fn id(&self) -> WorldId {
        self.id
    }

    pub fn insert<T: Component>(
        &mut self,
        entity: Entity,
        component: T,
    ) -> Result<Option<T>, InvalidEntity> {
        if !self.entities.contains(entity) {
            return Err(InvalidEntity(entity));
        }
        Ok(self.components.insert(entity, component))
    }

    pub fn get<T: Component>(&self, entity: Entity) -> Option<&T> {
        if !self.entities.contains(entity) {
            return None;
        }

        self.components.get::<T>(entity)
    }

    pub fn get_mut<T: Component>(&mut self, entity: Entity) -> Option<&mut T> {
        if !self.entities.contains(entity) {
            return None;
        }
        self.components.get_mut::<T>(entity)
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.entities.contains(entity)
    }

    pub fn query_parts(&mut self) -> (&EntityAllocator, &mut ComponentStore) {
        (&self.entities, &mut self.components)
    }

    pub fn remove<T: Component>(&mut self, entity: Entity) -> Result<Option<T>, InvalidEntity> {
        if !self.entities.contains(entity) {
            return Err(InvalidEntity(entity));
        }
        Ok(self.components.remove::<T>(entity))
    }

    pub fn despawn(&mut self, entity: Entity) -> bool {
        if !self.entities.despawn(entity) {
            return false;
        }
        self.components.remove_entity(entity);
        true
    }
}
