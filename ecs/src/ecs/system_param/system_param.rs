use super::super::component::components::Components;

pub trait SystemParameter {
    type State;
    fn init_state() -> Self::State;

    // Item must be the same as Self, but maybe just with a different lifetime
    type Item<'new>;
    fn retrieve<'r>(state: &'r mut Self::State, resources: &'r Components) -> Self::Item<'r>;
}

impl<T1: SystemParameter, T2: SystemParameter> SystemParameter for (T1, T2) {
    type Item<'new> = (T1::Item<'new>, T2::Item<'new>);
    type State = (T1::State, T2::State);

    fn init_state() -> Self::State {
        (T1::init_state(), T2::init_state())
    }
    fn retrieve<'r>(state: &'r mut Self::State, resources: &'r Components) -> Self::Item<'r> {
        (
            T1::retrieve(&mut state.0, resources),
            T2::retrieve(&mut state.1, resources),
        )
    }
}