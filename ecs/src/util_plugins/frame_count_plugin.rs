use crate::{ecs::system::system_container::SystemContainerTrait, prelude::*};
use ecs_macros::ComponentInCrate;

/// Ensure you add this plugin after you add plugins that depend on it. Its system needs to be after systems that depend on it
pub struct FrameCountPlugin;
impl Plugin for FrameCountPlugin {
    fn add_plugin(self, builder: SchedulerBuilder)->SchedulerBuilder {
        builder
            .add_resource(FrameCount(0))
            .add_system_on_phase(FramePhase::Last, |mut r: ResMut<FrameCount>|r.0 = r.0.saturating_add(1))
    }
}
impl FrameCountPlugin{
    pub const fn frame_number_condition(frame: u64) -> impl Fn(Res<FrameCount>)->bool {
        move |r: Res<FrameCount>|r.count() == frame
    }
}

#[derive(ComponentInCrate)]
pub struct FrameCount(u64);
impl FrameCount{
    pub fn count(&self)->u64{
        self.0
    }
}
impl SchedulerBuilder{
    /// Requires the FirstFramePlugin to be added AFTER all add_start_system systems
    pub fn add_start_system<Input, S: SystemContainerTrait + 'static>(self, system: impl IntoSystem<Input, System = S>)->Self{
        self.add_conditional_system(FrameCountPlugin::frame_number_condition(0), system)
    }
    pub fn add_start_system_on_phase<Input, S: SystemContainerTrait + 'static>(self, phase: FramePhase, system: impl IntoSystem<Input, System = S>)->Self{
        self.add_conditional_system_on_phase(phase, FrameCountPlugin::frame_number_condition(0), system)
    }
}