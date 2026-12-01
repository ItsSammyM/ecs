use std::collections::VecDeque;
use crate::prelude::*;


struct Messages<M>
    where M: 'static
{
    this_frame: VecDeque<M>,
    last_frame: VecDeque<M>,
}
impl<M> crate::prelude::Component for Messages<M>{}


impl<M> Default for Messages<M>{
    fn default() -> Self {
        Self { this_frame: VecDeque::default(), last_frame: VecDeque::default() }
    }
}
impl<M> Messages<M>{
    fn update(&mut self){
        std::mem::swap(&mut self.last_frame, &mut self.this_frame);
        self.this_frame.clear();
    }
    fn write(&mut self, message: M){
        self.this_frame.push_back(message);
    }
    fn reader(&self)->impl Iterator<Item = ReadOnlyMessage<M>> {
        self.this_frame.iter()
            .map(|message|ReadOnlyMessage{
                message,
                this_frame: true
            })
            .chain(
                self.last_frame.iter()
                    .map(|message|ReadOnlyMessage{
                        message,
                        this_frame: false
                    })
            )
    }
    fn iter_mut(&self)->impl Iterator<Item = ReadOnlyMessage<M>> {
        self.this_frame.iter()
            .map(|message|ReadOnlyMessage{
                message,
                this_frame: true
            })
            .chain(
                self.last_frame.iter()
                    .map(|message|ReadOnlyMessage{
                        message,
                        this_frame: false
                    })
            )
    }
}

struct ReadOnlyMessage<'a, M>{
    message: &'a M,
    this_frame: bool
}


impl SchedulerBuilder{
    pub fn add_messages<M>(self) -> Self {
        self
            .add_resource(Messages::<M>::default())
            .add_system_on_phase(First, |mut messages: ResMut<Messages<M>>|{
                messages.update();
            })
    }
}
