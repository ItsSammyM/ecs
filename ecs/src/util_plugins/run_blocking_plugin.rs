//! Calls run repeatedly, attempting to get as close to target framerate as possible. Allows exiting from within the ECS using the RunBlockingExit resource
//! 
//! 
//! # Examples
//! 
//! Run blocking
//! ```rust,ignore
//! //10 fps
//! app.run_blocking(10.0);
//! app.run_blocking(SchedulerTargetFramerate::Target(10.0));
//! 
//! // max fps
//! app.run_blocking(0.0);
//! app.run_blocking(-10.0);
//! app.run_blocking(SchedulerTargetFramerate::Max);
//! 
//! //this will cause a panic
//! //app.run_blocking(SchedulerTargetFramerate::Target(-10.0));
//! ```
//! 
//! Exit from inside the ecs
//! 
//! ```rust,ignore
//! fn exit_when_click(clicked: Res<Clicked>, mut exit: ResMut<RunBlockingExit>){
//!    exit.exit(); 
//! }
//! ```
//! # Panics 
//! SchedulerTargetFramerate::Target(target_framerate) where target_framerate <= 0

use std::time::{Duration, Instant};
use ecs_macros::ComponentInCrate;
use crate::prelude::*;



#[derive(ComponentInCrate)]
pub struct RunBlockingExit{
    exit: bool,
}
impl RunBlockingExit{
    pub fn exiting(&self)->bool{
        self.exit
    }
    pub fn exit(&mut self){
        self.exit = true;
    }
}




pub struct RunBlockingPlugin;
impl Plugin for RunBlockingPlugin{
    fn add_plugin(self, builder: SchedulerBuilder)->SchedulerBuilder {
        builder
            .add_resource(RunBlockingExit{exit: false})
    }
}


pub enum SchedulerTargetFramerate{
    Target(f32),
    Max
}
impl From<f32> for SchedulerTargetFramerate{
    fn from(value: f32) -> Self {
        if value <= 0.0 {
            SchedulerTargetFramerate::Max
        }else{
            SchedulerTargetFramerate::Target(value)
        }
    }
}
impl Scheduler {
    fn should_exit(&self)->bool{
        self.get_resource::<RunBlockingExit>().map(|o: std::cell::Ref<'_, RunBlockingExit>|o.exit).unwrap_or(false)
    }
    pub fn run_blocking(mut self, target_framerate: impl Into<SchedulerTargetFramerate>) {
        match target_framerate.into() {
            SchedulerTargetFramerate::Target(fps) => {
                let mut next_frame = Instant::now();
                let desired_dt = Duration::from_secs_f32(1.0/fps);
                loop {
                    if Instant::now() < next_frame {continue}
                    next_frame = Instant::now() + desired_dt;
                    if self.should_exit() {break}
                    self.run_one_frame();
                }
            },
            SchedulerTargetFramerate::Max => {
                loop {
                    if self.should_exit() {break}
                    self.run_one_frame();
                }
            },
        };

    }
}