use std::collections::HashMap;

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

    let mut ledger = LazyLedger::<Vec<u8>>::default();
    ledger.push(|input, val|val.push(0));
}

#[derive(Default)]
struct LazyLedger<'a, Value, Input = (), Label = ()>{
    starting: Value,
    lines: Vec<(Label, Box<dyn Fn(&mut Value, &Input) + 'a>)>,
    cache: Option<Value>,
}
impl<'a, Value, Input, Label> LazyLedger<'a, Value, Input, Label>{
    fn new(starting: Value) -> Self {
        Self{
            starting,
            lines: Vec::new(),
            cache: None
        }
    }
    fn push<F>(&mut self, function: F) where F: IntoLazyLedgerLine<Value, Input, Label> + 'a {
        self.lines.push(function.into());
    }
    fn calculate(&self, input: &Input) -> &Value {
        self.lines.iter().fold(&self.starting, |acc, func|(func.1)(acc,))
    }
}

trait IntoLazyLedgerLine<Value, Input = (), Label = ()>{
    fn into<'a>(self)->(Label, Box<dyn Fn(&mut Value, &Input) + 'a>) where Self: 'a ;
}
impl<Value, Input, F> IntoLazyLedgerLine<Value, Input, ()> for F where F: Fn(&mut Value, &Input) {
    fn into<'a>(self)->((), Box<dyn Fn(&mut Value, &Input) + 'a>) where F: 'a {
        ((), Box::new(self))
    }
}
