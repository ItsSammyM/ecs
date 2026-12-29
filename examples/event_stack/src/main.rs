use std::{collections::HashMap, println, unreachable};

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

    // let mut ledger = LazyLedger::<Vec<u8>>::default();
    // ledger.push(|val: &mut Vec<u8>|val.push(0));
    // ledger.push(|val: &mut Vec<u8>|val.push(10));
    // ledger.push(|val: &mut Vec<u8>|val.push(0));
    // let bytes = ledger.get();
    // println!("{:?}", bytes);
    // let bytes = ledger.get();
    // println!("{:?}", bytes);
    // ledger.push(|val: &mut Vec<u8>|val.push(0));
    // let bytes = ledger.get();
    // println!("{:?}", bytes);

    type MyVal = Box<dyn Fn(u8)->u8>;
    let mut ledger = LazyLedger::<MyVal>::new(Box::new(ident));
    ledger.push(|first: &mut MyVal|{
        *first = Box::new(|x|x + (first)(x))
    });
    let x = ledger.get();
    println!("0 {}", x(0));
    println!("1 {}", x(1));
    println!("2 {}", x(2));
    println!("3 {}", x(3));
}

fn ident(x: u8)->u8{
    x
}

#[derive(Default)]
struct LazyLedger<'a, Value, Label = ()>{
    starting: Value,
    lines: Vec<(Label, Box<dyn Fn(&mut Value) + 'a>)>,
    cache: Option<Value>
}
impl<'a, Value, Label> LazyLedger<'a, Value, Label>{
    fn new(starting: Value) -> Self {
        Self{
            starting,
            lines: Vec::new(),
            cache: None
        }
    }
    fn insert<F>(&mut self, function: F) where F: IntoLazyLedgerLine<Value, Label> + 'a {
        self.cache = None;
    }  
    fn push<F>(&mut self, function: F) where F: IntoLazyLedgerLine<Value, Label> + 'a {
        self.lines.push(function.into());
        self.cache = None;
    }
    fn calculate(&self) -> Value where Value: Clone {
        let mut value = self.starting.clone();
        let value_ref = &mut value;
        self.lines.iter().for_each(|func|(func.1)(value_ref));
        value
    }
    fn get(&mut self) -> &Value where Value: Clone {
        // code written with an unreachable due to a fight i had with borrow checker
        if self.cache.is_none() {
            let value = self.calculate();
            self.cache = Some(value);
            return self.cache.as_ref().unwrap();
        }else{
            let Some(value) = &self.cache else {unreachable!()};
            return value
        }
    }
}

trait IntoLazyLedgerLine<Value, Label = ()>{
    fn into<'a>(self)->(Label, Box<dyn Fn(&mut Value) + 'a>) where Self: 'a ;
}
impl<Value, F> IntoLazyLedgerLine<Value, ()> for F where F: Fn(&mut Value) {
    fn into<'a>(self)->((), Box<dyn Fn(&mut Value) + 'a>) where F: 'a {
        ((), Box::new(self))
    }
}
impl<Value, Label> IntoLazyLedgerLine<Value, Label> for (Label, Box<dyn Fn(&mut Value)>) {
    fn into<'a>(self)->(Label, Box<dyn Fn(&mut Value) + 'a>) where Self: 'a  {
        self
    }
}
