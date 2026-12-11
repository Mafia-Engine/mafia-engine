use crate::{entities::Entity, worlds::identification::WorldId};

struct Slot {
    generation: u64,
    alive: bool,
}

pub struct EntityAllocator {
    world: WorldId,
    slots: Vec<Slot>,
    free: Vec<usize>,
}

impl EntityAllocator {
    pub fn new(world: WorldId) -> Self {
        Self {
            world,
            slots: Vec::new(),
            free: Vec::new(),
        }
    }

    pub fn spawn(&mut self) -> Entity {
        let index = match self.free.pop() {
            Some(index) => index,
            None => {
                let index = self.slots.len();
                self.slots.push(Slot {
                    generation: 0,
                    alive: false,
                });
                index
            }
        };

        let slot = &mut self.slots[index];
        slot.alive = true;

        Entity {
            world: self.world,
            index: u64::try_from(index).expect("entity index exceeds u64"),
            generation: slot.generation,
        }
    }

    pub fn contains(&self, entity: Entity) -> bool {
        if entity.world != self.world {
            return false;
        }
        let Ok(index) = usize::try_from(entity.index) else {
            return false;
        };
        self.slots
            .get(index)
            .is_some_and(|slot| slot.alive && slot.generation == entity.generation)
    }

    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.slots.iter().enumerate().filter_map(|(index, slot)| {
            slot.alive.then(|| Entity {
                world: self.world,
                index: u64::try_from(index).expect("entity index exceeds u64"),
                generation: slot.generation,
            })
        })
    }

    pub fn despawn(&mut self, entity: Entity) -> bool {
        if entity.world != self.world {
            return false;
        }
        let Ok(index) = usize::try_from(entity.index) else {
            return false;
        };

        let Some(slot) = self.slots.get_mut(index) else {
            return false;
        };

        if !slot.alive || slot.generation != entity.generation {
            return false;
        }

        slot.alive = false;

        if let Some(next_gen) = slot.generation.checked_add(1) {
            slot.generation = next_gen;
            self.free.push(index);
        }

        true
    }
}
