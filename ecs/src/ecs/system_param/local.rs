use std::ops::{Deref, DerefMut};

use crate::ecs::system_param::system_param::SystemParameter;

pub struct Local<'a, T: 'static> {
    value: &'a mut T,
}
impl<'a, T: 'static + Default> SystemParameter for Local<'a, T>{
    type Item<'new> = Local<'new, T>;
    type State = T;
    fn init_state() -> Self::State {
        T::default()
    }

    fn retrieve<'r>(state: &'r mut T, _resources: &'r crate::ecs::component::components::Components) -> Self::Item<'r> {
        Local{value: state}
    }
}
impl<'a, T> Deref for Local<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}
impl<'a, T> DerefMut for Local<'a, T>{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}

#[cfg(test)]
mod test{
    use ecs_macros::ComponentInCrate;
    use crate::prelude::*;


    #[derive(ComponentInCrate)]
    struct Pass(bool);

    #[test]
    fn test_local(){
        let mut app = SchedulerBuilder::new()
            .add_resource(Pass(false))
            .add_system(my_system)
            .build_scheduler();

        app.run_one_frame();
        app.run_one_frame();
        app.run_one_frame();
        app.run_one_frame();
        app.run_one_frame();

        assert!(app.get_resource::<Pass>().unwrap().0)
    }

    fn my_system(mut variable: Local<i8>, mut pass: ResMut<Pass>){
        (*variable) += 1;
        if *variable == 5{
            pass.0 = true
        }
    }
}