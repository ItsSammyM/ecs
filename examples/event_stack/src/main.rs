use ecs::prelude::*;

fn main() {
    println!("Hello, world!");

    #[derive(Event, Clone)]
    struct ExampleEvent{
        data: String
    }

    let mut app = SchedulerBuilder::new()
        .add_plugin(EventStackPlugin)
        .register_event::<ExampleEvent>()
        .add_system(||println!("Frame Call"))
        .add_system(|e: Query<&ExampleEvent>, mut event_stack: ResMut<EventStack>|{
            let Some(e) = e.first() else {return};
            println!("Data is: {}", e.data);
            if e.data.len() > 0 {
                let mut new = (*e).clone();
                new.data.remove(0);
                event_stack.push(new);
            }
        })
        .build_scheduler();

    app.push_event(ExampleEvent{data: "First".to_string()});
    app.run_until_event_stack_empty();

}
