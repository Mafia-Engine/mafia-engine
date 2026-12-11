use crate::{components::Component, entities::Entity};
use std::{
    any::{Any, TypeId},
    collections::HashMap,
};

#[derive(Default)]
pub struct ComponentStore {
    pub storages: HashMap<TypeId, Box<dyn ErasedStorage>>,
}

impl ComponentStore {
    pub fn insert<T: Component>(&mut self, entity: Entity, component: T) -> Option<T> {
        let storage = self.storages.entry(TypeId::of::<T>()).or_insert_with(|| {
            Box::new(Storage::<T> {
                values: HashMap::new(),
            })
        });

        let storage = storage
            .as_any_mut()
            .downcast_mut::<Storage<T>>()
            .expect("component storage has an incorrect type");

        storage.values.insert(entity, component)
    }

    pub fn get<T: Component>(&self, entity: Entity) -> Option<&T> {
        let storage = self.storages.get(&TypeId::of::<T>())?;
        let storage = storage
            .as_any()
            .downcast_ref::<Storage<T>>()
            .expect("component storage has an incorrect type");
        storage.values.get(&entity)
    }

    pub fn get_mut<T: Component>(&mut self, entity: Entity) -> Option<&mut T> {
        let storage = self.storages.get_mut(&TypeId::of::<T>())?;
        let storage = storage
            .as_any_mut()
            .downcast_mut::<Storage<T>>()
            .expect("component storage has an incorrect type");
        storage.values.get_mut(&entity)
    }

    pub fn remove<T: Component>(&mut self, entity: Entity) -> Option<T> {
        let storage = self.storages.get_mut(&TypeId::of::<T>())?;
        let storage = storage
            .as_any_mut()
            .downcast_mut::<Storage<T>>()
            .expect("component storage has an incorrect type");
        storage.values.remove(&entity)
    }

    pub fn remove_entity(&mut self, entity: Entity) {
        for storage in self.storages.values_mut() {
            storage.remove_entity(entity);
        }
    }

    pub fn storage_mut<T: Component>(&mut self) -> Option<&mut Storage<T>> {
        self.storages
            .get_mut(&TypeId::of::<T>())?
            .as_any_mut()
            .downcast_mut::<Storage<T>>()
    }
}

pub struct Storage<T: Component> {
    pub values: HashMap<Entity, T>,
}

pub trait ErasedStorage: Send + Sync {
    fn remove_entity(&mut self, entity: Entity);
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn entities(&self) -> Vec<Entity>;
}

impl<T: Component> ErasedStorage for Storage<T> {
    fn remove_entity(&mut self, entity: Entity) {
        self.values.remove(&entity);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn entities(&self) -> Vec<Entity> {
        self.values.keys().copied().collect()
    }
}
