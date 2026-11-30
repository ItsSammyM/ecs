use std::{any::{Any, TypeId}, cell::{Ref, RefCell, RefMut}, collections::HashSet};
use ecs_macros::ComponentInCrate;

use crate::ecs::{
    bundle::Bundle,
    component::{component::Component, components::Components},
    entity::EntityId,
    system::systems::Systems
};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Default, Clone, Copy)]
pub enum FramePhase{
    First,
    #[default]
    Update,
    Last,
}

pub struct Scheduler {
    pub(crate) systems: Systems,
    pub(crate) components: Components,
}



impl Scheduler {
    pub fn add_resource<C: Component + 'static>(&mut self, component: C) {
        self.components.add_resource(component);
    }
    pub fn get_resource<C: Component + 'static>(&'_ self) -> Option<Ref<'_, C>> {
        self.components.get_component(EntityId::new(0))
    }
    pub fn get_resource_mut<C: Component + 'static>(&'_ mut self) -> Option<RefMut<'_, C>> {
        self.components.get_component_mut(EntityId::new(0))
    }
    
    pub fn run_one_frame(&mut self) {
        for phase in [FramePhase::First, FramePhase::Update, FramePhase::Last] {
            self.systems.run(phase, &mut self.components);
        }
        Commands::after_run(&mut self.components);
    }
}



////

#[derive(ComponentInCrate)]
pub struct Commands{
    greatest_entity: EntityId,
    entities_to_spawn: Components,
    entities_to_delete: HashSet<EntityId>
}
impl Commands {
    pub(crate) fn new() -> Self{
        Self { greatest_entity: EntityId::new(0), entities_to_spawn: Components::new(), entities_to_delete: HashSet::new() }
    }
    fn drain_spawn(&mut self) -> impl Iterator<Item = ((EntityId, TypeId), RefCell<Box<dyn Any>>)> {
        self.entities_to_spawn.drain()
    }
    fn drain_delete(&mut self) -> impl Iterator<Item = EntityId> {
        self.entities_to_delete.drain()
    }
    fn after_run(components: &mut Components) {
        let commands_key = (EntityId::new(0), TypeId::of::<Commands>());

        let mut commands = unsafe{
            components.remove_component_unchecked::<Commands>(&commands_key)
        };

        commands
            .drain_delete()
            .for_each(|e|components.remove_entity(e));

        commands
            .drain_spawn()
            .for_each(|(k, v)|{
                components.0.insert(k, v);
            });
        
        components.add_component(commands_key.0, commands);
    }
    pub fn new_entity(&mut self) -> EntitySpawnBuilder<'_> {
        let new_id = EntityId::new(self.greatest_entity.id() + 1);
        self.greatest_entity = new_id.clone();
        EntitySpawnBuilder{
            id: new_id.clone(),
            commands: self
        }.add_component(new_id)
    }
    pub fn delete_entity(&mut self, entity: EntityId) {
        self.entities_to_delete.insert(entity);
    }
}
pub struct EntitySpawnBuilder<'a>{
    id: EntityId,
    commands: &'a mut Commands
}
impl<'a> EntitySpawnBuilder<'a>{
    pub fn add_component<C: Component + 'static>(self, component: C) -> Self {
        self.commands.entities_to_spawn.add_component(self.id, component);
        self
    }
    pub fn add_bundle<B: Bundle + 'static>(self, bundle: B) -> Self {
        bundle.add_bundle(self)
    }
    pub fn entity_id(&self) -> EntityId {
        self.id
    }
}