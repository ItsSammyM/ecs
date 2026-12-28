use std::{collections::HashSet, marker::PhantomData};

use crate::{ecs::{component::components::Components, system_param::{query::{query_filter::QueryFilter, query_parameter::QueryParameter}, system_param::SystemParameter}}, prelude::*};

#[derive(Clone)]
pub struct Query<
    'a,
    T,
    F = (),
> where
    T: QueryParameter + 'static,
    F: QueryFilter
{
    pub(crate) value: Vec<(EntityId, T::Item<'a>)>,
    _a: PhantomData<(&'a T, F)>,
}

impl<
    'res,
    T: QueryParameter + 'static,
    F: QueryFilter
> SystemParameter for Query<'res, T, F> {
    type Item<'new> = Query<'new, T, F>;
    type State = ();
    fn init_state() -> Self::State {()}
    fn retrieve<'r>(_state: &'r mut (), components: &'r Components) -> Self::Item<'r> {
        Query {
            value: components
                .iter()
                .map(|((e,_),_)|*e)
                .collect::<HashSet<EntityId>>()
                .into_iter()
                .filter(|e|F::filter(*e, components))
                .filter_map(|e|
                    T::retrieve(e, components).map(|r|(e, r))
                )
                .collect(),
            _a: PhantomData,
        }
    }
}

impl<'a, T, F> Query<'a, T, F>
where
    T: QueryParameter + 'static,
    F: QueryFilter
{
    pub fn get(&self, id: EntityId) -> Option<&T::Item<'a>>{
        self.value.iter().find(|(o_id, ..)|*o_id == id).map(|(_, t)|t)
    }
    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut T::Item<'a>>{
        self.value.iter_mut().find(|(o_id, ..)|*o_id == id).map(|(_, t)|t)
    }
    pub fn count(&self) -> usize {
        self.value.len()
    }
    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }
    pub fn first(&self) -> Option<&T::Item<'a>> {
        self.value.first().map(|(_, t)|t)
    }
    pub fn first_mut(&mut self) -> Option<&mut T::Item<'a>> {
        self.value.first_mut().map(|(_, t)|t)
    }
    pub fn last(&self) -> Option<&T::Item<'a>> {
        self.value.last().map(|(_, t)|t)
    }
    pub fn last_mut(&mut self) -> Option<&mut T::Item<'a>> {
        self.value.last_mut().map(|(_, t)|t)
    }
}