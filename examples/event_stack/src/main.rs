use std::{println, unreachable};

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

    // let mut ledger = LazyLedger::<Vec<u8>>::from_value(vec![]);
    // ledger.push(|mut val: Vec<u8>|{val.push(0);val});
    // ledger.push(|mut val: Vec<u8>|{val.push(10);val});
    // ledger.push(|mut val: Vec<u8>|{val.push(0);val});
    // let bytes = ledger.get();
    // println!("{:?}", bytes);
    // let bytes = ledger.get();
    // println!("{:?}", bytes);
    // ledger.push(|mut val: Vec<u8>|{val.push(0);val});
    // let bytes = ledger.get();
    // println!("{:?}", bytes);


    let mut ledger =
        LazyLedger::<MyVal>::new(test);
        
    ledger.push(|output: MyVal<'static>|{
        let new_function: MyVal = Box::new(move |x|x + output.stuff(x));
        new_function
    }); 
    ledger.push(testicles); 
    let x = ledger.get();
    println!("0 {}", x.stuff(0));
    println!("1 {}", x.stuff(1));
    println!("2 {}", x.stuff(2));
    println!("3 {}", x.stuff(3));
}

fn testicles(value: MyVal<'static>)->MyVal<'static>{
    value
}

trait MyValTrait{
    fn stuff(&self, x: u8)->u8;
}
impl<F: Fn(u8)->u8> MyValTrait for F{
    fn stuff(&self, x: u8)->u8 {
        (self)(x)
    }
}
type MyVal<'a> = Box<dyn MyValTrait + 'a>;

fn test<'a>()->MyVal<'a>{
    Box::new(ident)
}
fn ident(x: u8)->u8{
    x
}




type LedgerEvent<'a, Value> =
    Box<dyn Fn(Value) -> Value + 'a>;

struct LazyLedger<'a, Value> {
    starting: Box<dyn Fn() -> Value + 'a>,
    events: Vec<LedgerEvent<'a, Value>>,
    cache: Option<Value>,
}

impl<'a, Value> LazyLedger<'a, Value> {

    /// Creates a ledger from a function that generates its initial value.
    fn new<F>(starting: F) -> Self
    where
        F: Fn() -> Value + 'a,
    {
        Self {
            starting: Box::new(starting),
            events: Vec::new(),
            cache: None,
        }
    }

    /// Adds an event to the ledger and invalidates the cache.
    fn push<F>(&mut self, function: F)
    where
        F: Fn(Value) -> Value + 'a,
    {
        self.events.push(Box::new(function));
        self.invalidate_cache()
    }

    /// Calculates the ledger from its starting value.
    fn calculate(&self) -> Value {
        self.events.iter().fold(
            (self.starting)(),
            |value, function| function(value),
        )
    }

    /// Returns the cached value, calculating it if necessary.
    fn get(&mut self) -> &Value {
        if self.cache.is_none() {
            self.cache = Some(self.calculate());
        }

        self.cache.as_ref().unwrap()
    }

    /// Clears the cache without changing the events.
    fn invalidate_cache(&mut self) {
        self.cache = None;
    }

    /// Returns the number of events.
    fn len(&self) -> usize {
        self.events.len()
    }

    /// Checks whether the ledger has any events.
    fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

/// Convenience constructor for values that implement Clone.
impl<'a, Value: Clone + 'a> LazyLedger<'a, Value> {
    fn from_value(value: Value) -> Self {
        Self::new(move || value.clone())
    }
}





// #[derive(Default)]
// struct LazyLedger<'a, Value, Start = Value, Label = ()>{
//     starting: Start,
//     events: Vec<(Label, Box<dyn LazyLedgerEventFunction<Value> + 'a>)>,
//     cache: Option<Value>
// }
// impl<'a, Value, Start, Label> LazyLedger<'a, Value, Start, Label>{
//     fn new(starting: impl Into<Start>) -> Self {
//         Self{
//             starting: starting.into(),
//             events: Vec::new(),
//             cache: None
//         }
//     }
//     fn push<F>(&mut self, function: F) where F: IntoLazyLedgerEvent<'a, Value, Label> + 'a {
//         self.events.push(function.into());
//         self.cache = None;
//     }
//     fn calculate(&self) -> Value where Start: LazyLedgerStartValue<Value> {
//         self.events.iter().fold(
//             self.starting.get(),
//             |value, (_, func)|func.generate(value)
//         )
//     }
//     fn get(&mut self) -> &Value where Start: LazyLedgerStartValue<Value> {
//         // code written with an unreachable due to a fight i had with borrow checker
//         if self.cache.is_none() {
//             let value = self.calculate();
//             self.cache = Some(value);
//             return self.cache.as_ref().unwrap();
//         }else{
//             let Some(value) = &self.cache else {unreachable!()};
//             return value
//         }
//     }
// }




// trait LazyLedgerStartValue<Value>{
//     fn get(&self) -> Value;
// }
// impl<Value: Clone> LazyLedgerStartValue<Value> for Value {
//     fn get(&self) -> Value {
//         self.clone()
//     }
// }
// struct LazyLedgerStartValuefnWrapper<Value> {
//     function: fn()->Value
// }
// impl<Value> From<fn()->Value> for LazyLedgerStartValuefnWrapper<Value> {
//     fn from(value: fn()->Value) -> Self {
//         Self { function: value }
//     }
// }
// impl<Value> LazyLedgerStartValue<Value> for LazyLedgerStartValuefnWrapper<Value> {
//     fn get(&self) -> Value {
//         (self.function)()
//     }
// }

// struct LazyLedgerStartValueClosureWrapper<Value, F: Fn()->Value> {
//     function: F
// }
// impl<Value, F: Fn()->Value> From<F> for LazyLedgerStartValueClosureWrapper<Value, F> {
//     fn from(value: F) -> Self {
//         Self { function: value }
//     }
// }
// impl<Value, F: Fn()->Value> LazyLedgerStartValue<Value> for LazyLedgerStartValueClosureWrapper<Value, F> {
//     fn get(&self) -> Value {
//         (self.function)()
//     }
// }





// trait LazyLedgerEventFunction<Value>{
//     fn generate(&self, value: Value) -> Value;
// }
// impl<Value, F: Fn(Value)->Value> LazyLedgerEventFunction<Value> for F {
//     fn generate(&self, value: Value) -> Value {
//         (self)(value)
//     }
// }

// trait IntoLazyLedgerEvent<'a, Value, Label = ()>{
//     fn into(self)->(Label, Box<dyn LazyLedgerEventFunction<Value> + 'a>);
// }
// impl<'a, Value, F: LazyLedgerEventFunction<Value> + 'a> IntoLazyLedgerEvent<'a, Value, ()> for F {
//     fn into(self)->((), Box<dyn LazyLedgerEventFunction<Value> + 'a>) {
//         ((), Box::new(self))
//     }
// }