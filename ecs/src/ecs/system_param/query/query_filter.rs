use crate::{ecs::{component::components::Components, system_param::query::query_parameter::QueryParameter}, prelude::EntityId};

pub trait QueryFilter {
    fn filter(entity: EntityId, components: &Components) -> bool;
}
impl QueryFilter for () {
    fn filter(_entity: EntityId, _components: &Components) -> bool {
        true
    }
}

pub struct Without<T: QueryParameter> {
    _marker: std::marker::PhantomData<T>,
}
impl<T: QueryParameter> QueryFilter for Without<T> {
    fn filter(entity: EntityId, components: &Components) -> bool {
        !T::exists(entity, components)
    }
}

pub struct With<T: QueryParameter> {
    _marker: std::marker::PhantomData<T>,
}
impl<T: QueryParameter> QueryFilter for With<T> {
    fn filter(entity: EntityId, components: &Components) -> bool {
        T::exists(entity, components)
    }
}


impl<A: QueryFilter, B: QueryFilter> QueryFilter for (A, B) {
    fn filter(entity: EntityId, components: &Components) -> bool {
        A::filter(entity, components) && B::filter(entity, components)
    }
}

impl<A: QueryFilter, B: QueryFilter, C: QueryFilter> QueryFilter for (A, B, C) {
    fn filter(entity: EntityId, components: &Components) -> bool {
        A::filter(entity, components) && B::filter(entity, components) && C::filter(entity, components)
    }
}