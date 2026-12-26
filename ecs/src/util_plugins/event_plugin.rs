use std::any::Any;

use ecs_macros::ComponentInCrate;

use crate::prelude::*;


trait Event: EventGetBoxedAny {}
pub(crate) trait EventGetBoxedAny: 'static {
    fn get_boxed_any<'a>(self) -> Box<dyn Any>;
}
impl<E: Event> EventGetBoxedAny for E {
    fn get_boxed_any<'a>(self) -> Box<dyn Any> {
        Box::new(self)
    }
}



#[derive(ComponentInCrate, Default)]
struct EventStack{
    events: Vec<Box<dyn Any>>,
    popped_this_frame: bool,
}
impl EventStack{
    fn push<E: Event>(&mut self, event: E) {
        self.events.push(event.get_boxed_any());
    }
}

struct PoppedEvent<Event>{
    event: Event
}
impl<Event: 'static> Component for PoppedEvent<Event> {}


struct EventPlugin;
impl Plugin for EventPlugin {
    fn add_plugin(self, builder: SchedulerBuilder)->SchedulerBuilder {
        builder
            .add_resource(EventStack{events: Vec::default(), popped_this_frame: false})
    }
}

impl SchedulerBuilder{
    pub fn add_event_system<Event: 'static, Input, S: SystemContainerTrait + 'static>(self, system: impl IntoSystem<Input, System = S>)->Self{
        self.add_conditional_system(popped_event_condition::<Event>, system)
    }
    pub fn register_event<Event: 'static>(self) -> Self {
        self
            .add_system_on_phase(Last, remove_popped_event::<Event>)
            .add_system_on_phase(Last, pop_event::<Event>)
    }
}

fn remove_popped_event<Event: 'static>(popped_events: Query<&EntityId, With<&PoppedEvent<Event>>>, mut commands: ResMut<Commands>){
    for event in popped_events {
        commands.delete_entity(*event);
    }
}
fn pop_event<Event: 'static>(mut event_stack: ResMut<EventStack>, mut commands: ResMut<Commands>) {
    let Some(popped) = event_stack.events.pop() else {return};
    match popped.downcast().map(|r|*r) {
        Ok(event) => {
            
        }
        Err(err) => {
            
        }
    }
    let Ok(event): Result<Event, _> =  else {return};
    event_stack.popped_this_frame = true;

    commands
        .new_entity()
        .add_component(PoppedEvent::<Event>{event});
}

fn popped_event_condition<Event>(top: Query<&PoppedEvent<Event>>) -> bool {
    top.is_empty()
}


struct ExampleEvent;
impl Event for ExampleEvent {}