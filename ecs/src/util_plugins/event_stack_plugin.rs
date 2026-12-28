use std::any::Any;
use ecs_macros::ComponentInCrate;

use crate::prelude::*;


pub trait Event: Component {}
impl<E: Event> Component for E {}



#[derive(ComponentInCrate, Default)]
pub struct EventStack{
    events: Vec<Box<dyn Any>>,
    popped_this_frame: bool,
}
impl EventStack{
    pub fn push<E: Event>(&mut self, event: E) {
        self.events.push(Box::new(event));
    }
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}


/**
 * # Examples
 * ```
 * use crate::ecs::prelude::*;
 * use ecs_macros::EventInCrate;
 * 
 * #[derive(Event)]
 * struct ExampleEvent{
 *  data: String
 * }
 * 
 * fn main(){
 * 
 *  let mut app = SchedulerBuilder::new()
 *      .add_plugin(FrameCountPlugin)
 *      .add_plugin(EventPlugin)
 *      .register_event::<ExampleEvent>()
 *      .add_start_system(|mut event_stack: ResMut<EventStack>|{
 *          event_stack.push(ExampleEvent{data: "Bottom".to_string()});
 *          event_stack.push(ExampleEvent{data: "Top".to_string()});
 *      })
 *      .add_system(|event: Query<&ExampleEvent>|{
 *          println!("Event data is:");
 *          for event in event{
 *              println!("{}", event.data)
 *          }
 *      })
 *      .build_scheduler();
 * 
 *  app.push_event(ExampleEvent{data: "First".to_string()});
 *  app.run_until_event_stack_empty();
 *  assert!(false)
 * 
 * //Expected out
 * /*
 * * Event data is:
 * * First
 * * Event data is:
 * * Top
 * * Event data is:
 * * Bottom
 *  */
 * }
 * ```
 */
pub struct EventStackPlugin;
impl Plugin for EventStackPlugin {
    fn add_plugin(self, builder: SchedulerBuilder)->SchedulerBuilder {
        builder
            .add_resource(EventStack::default())
            .add_system_on_phase(First, reset_popped_this_frame)
    }
}
fn reset_popped_this_frame(mut stack: ResMut<EventStack>){
    stack.popped_this_frame = false;
}

impl SchedulerBuilder{
    pub fn register_event<E: Event>(self) -> Self {
        self
            .add_system_on_phase(First, pop_event::<E>)
            .add_system_on_phase(Last, remove_popped_event::<E>)
    }
}
impl Scheduler {
    /// fails if no event stack found in app
    pub fn push_event<E: Event>(&mut self, event: E) {
        let Some(mut event_stack) = self.get_resource_mut::<EventStack>() else {return};
        event_stack.push(event);
    }
    /// fails if no event stack found in app
    pub fn run_until_event_stack_empty(&mut self) {
        loop {
            let Some(event_stack) = self.get_resource::<EventStack>() else {return};
            if event_stack.is_empty() {return}
            
            drop(event_stack);
            self.run_one_frame();
        }
    }
}


fn remove_popped_event<E: Event>(
    popped_events: Query<&EntityId, With<&E>>,
    mut commands: ResMut<Commands>
){
    for event in popped_events {
        commands.delete_entity(*event);
    }
}
fn pop_event<E: Event>(
    mut event_stack: ResMut<EventStack>,
    mut commands: ResMut<Commands>
) {
    if event_stack.popped_this_frame {return}
    let Some(popped) = event_stack.events.last() else {return};
    if !popped.is::<E>() {return}


    event_stack.popped_this_frame = true;
    let event = *event_stack.events.pop().unwrap().downcast::<E>().unwrap();

    commands
        .new_entity()
        .add_component(event);
}