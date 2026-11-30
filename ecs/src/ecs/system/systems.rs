use crate::ecs::{component::components::Components, scheduler::FramePhase, system::{condition_system_container::{ConditionSystemContainerTrait, IntoConditionSystem}, system_container::{IntoSystem, SystemContainerTrait}}};

pub(crate) struct Systems(Vec<ConditionalSystem>);
impl Systems{
    pub(crate) fn new()->Self{
        Self(Vec::new())
    }
}
struct ConditionalSystem{
    phase: FramePhase,
    condition: Box<dyn ConditionSystemContainerTrait>,
    system: Box<dyn SystemContainerTrait>
}
impl ConditionalSystem{
    pub(crate) fn run(&mut self, phase: FramePhase, mut components: &mut Components) {
        if self.condition.run(&mut components) && phase == self.phase{
            self.system.run(&mut components);
        }
    }
}

impl Systems{
    pub(crate) fn add_conditional_system_on_phase<
        SInput, CInput, 
        C: ConditionSystemContainerTrait + 'static,
        S: SystemContainerTrait + 'static
    >(
        &mut self,
        phase: FramePhase,
        condition: impl IntoConditionSystem<CInput, System = C>,
        system: impl IntoSystem<SInput, System = S>
    ){
        self.0.push(ConditionalSystem{
            phase,
            condition: Box::new(condition.into_condition()),
            system: Box::new(system.into_system())
        });
    }
    pub(crate) fn add_conditional_system<
        SInput, CInput, 
        C: ConditionSystemContainerTrait + 'static,
        S: SystemContainerTrait + 'static
    >(
        &mut self,
        condition: impl IntoConditionSystem<CInput, System = C>,
        system: impl IntoSystem<SInput, System = S>
    ) {
        self.add_conditional_system_on_phase(FramePhase::Update, condition, system);
    }
    pub(crate) fn add_system_on_phase<
        Input,
        S: SystemContainerTrait + 'static
    >(
        &mut self,
        phase: FramePhase,
        system: impl IntoSystem<Input, System = S>
    ) {
        self.add_conditional_system_on_phase(phase, ||true, system);
    }
    pub(crate) fn add_system<
        Input,
        S: SystemContainerTrait + 'static
    >(
        &mut self,
        system: impl IntoSystem<Input, System = S>
    ) {
        self.add_conditional_system(||true, system);
    }
    pub(crate) fn run(&mut self, phase: FramePhase, components: &mut Components){
        self.0.iter_mut().for_each(|s|s.run(phase, components));
    }
}