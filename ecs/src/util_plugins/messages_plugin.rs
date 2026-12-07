//!
//! # Example
//! ```
//! mod test{
//! 
//!     use ecs_macros::ComponentInCrate;
//!     use ecs::prelude::*;
//!
//!     struct MyMessage;
//! 
//!     #[derive(Component)]
//!     struct Pass{
//!         messages_seen: u8,
//!     }
//! 
//!     #[test]
//!     fn test(){
//!         let mut app = SchedulerBuilder::new()
//!             .add_messages::<MyMessage>()
//!             .add_resource(Pass{messages_seen: 0})
//!             .add_system(reader)
//!             .add_system(writer)
//!             .add_system(reader)
//!             .build_scheduler();
//! 
//!         for _ in 0..2{
//!             app.run_one_frame();
//!         }
//! 
//!         assert_eq!(app.get_resource::<Pass>().unwrap().messages_seen, 3);
//!     }
//! 
//!     fn writer(mut messages: ResMut<Messages<MyMessage>>){
//!         messages.write(MyMessage);
//!     }
//!     fn reader(
//!         mut reader: Local<MessageReader>,
//!         mut pass: ResMut<Pass>,
//!         messages: Res<Messages<MyMessage>>,
//!     ){
//!         reader
//!             .iter(&messages)
//!             .for_each(|_|pass.messages_seen += 1);
//!     }
//! }
//! ```


use std::{collections::VecDeque, ops::Deref};

use crate::prelude::*;

pub struct Messages<M>
    where M: 'static
{
    lowest_index: usize,
    last_frame: VecDeque<M>,
    this_frame: VecDeque<M>,
}
impl<M> crate::prelude::Component for Messages<M>{}


impl<M> Default for Messages<M>{
    fn default() -> Self {
        Self { lowest_index: 0, this_frame: VecDeque::default(), last_frame: VecDeque::default() }
    }
}
impl<M> Messages<M>{
    fn update(&mut self){
        std::mem::swap(&mut self.last_frame, &mut self.this_frame);
        self.lowest_index += self.this_frame.len();
        self.this_frame.clear();
    }
    pub fn total_message_history_len(&self)->usize{
        self.lowest_index + self.this_frame.len() + self.last_frame.len()
    }
    pub fn write(&mut self, message: M){
        self.this_frame.push_back(message);
    }
}

pub struct MessageAndFrame<M>{
    message: M,
    this_frame: bool
}
impl<M> Deref for MessageAndFrame<M>{
    type Target = M;
    fn deref(&self) -> &Self::Target {
        &self.message
    }
}
impl<M> MessageAndFrame<M>{
    pub fn this_frame(&self)->bool{
        self.this_frame
    }
}

#[derive(Default)]
pub struct MessageReader{
    first_unread: usize
}
impl MessageReader{
    pub fn iter<'a, M>(&mut self, messages: &'a Messages<M>)->impl Iterator<Item = MessageAndFrame<&'a M>> {
        if self.first_unread < messages.lowest_index {
            self.first_unread = messages.lowest_index;
        }
        let first_unread = self.first_unread;
        MessageReaderIterator{
            first_unread: &mut self.first_unread,
            iterator: messages.last_frame.iter()
                .map(|message|MessageAndFrame{
                    message,
                    this_frame: false
                })
                .chain(
                    messages.this_frame.iter()
                        .map(|message|MessageAndFrame{
                            message,
                            this_frame: true
                        })
                )
                .skip(first_unread - messages.lowest_index)
        }
    }
    pub fn iter_mut<'a, M>(&mut self, messages: &'a mut Messages<M>)->impl Iterator<Item = MessageAndFrame<&'a mut M>> {
        if self.first_unread < messages.lowest_index {
            self.first_unread = messages.lowest_index;
        }
        let first_unread = self.first_unread;
        MessageReaderIterator{
            first_unread: &mut self.first_unread,
            iterator: messages.last_frame.iter_mut()
                .map(|message|MessageAndFrame{
                    message,
                    this_frame: false
                })
                .chain(
                    messages.this_frame.iter_mut()
                        .map(|message|MessageAndFrame{
                            message,
                            this_frame: true
                        })
                )
                .skip(first_unread - messages.lowest_index)
        }
    }
}




struct MessageReaderIterator<'a, I: Iterator>{
    first_unread: &'a mut usize,

    iterator: I,
}
impl<'a, I: Iterator> Iterator for MessageReaderIterator<'a, I>{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.iterator.next()?;
        *self.first_unread += 1;
        Some(item)
    }
}






impl SchedulerBuilder {
    pub fn add_messages<M: 'static>(self) -> Self {
        self
            .add_resource(Messages::<M>::default())
            .add_system_on_phase(First, |mut messages: ResMut<Messages<M>>|{
                messages.update();
            })
    }
}
