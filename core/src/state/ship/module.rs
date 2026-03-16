use crate::state::environment::Environment;
use crate::types::resource::Resource;
use std::fmt::Debug;

pub mod battery;
pub mod solar_panel;

pub struct ModuleContext<'a> {
    pub delta: f32,
    pub environment: &'a Environment,
}

pub trait ShipModule: Debug {
    fn name(&self) -> &str;
    fn max_health(&self) -> f32;
    fn current_health(&self) -> f32;

    fn tick(&mut self, _ctx: &ModuleContext) {}

    fn health(&self) -> f32 {
        self.current_health() / self.max_health()
    }

    fn as_consumer(&self) -> Option<&dyn ConsumerModule> {
        None
    }

    fn as_producer(&self) -> Option<&dyn ProducerModule> {
        None
    }

    fn as_consumer_mut(&mut self) -> Option<&mut dyn ConsumerModule> {
        None
    }

    fn as_producer_mut(&mut self) -> Option<&mut dyn ProducerModule> {
        None
    }
}

pub trait ConsumerModule {
    fn consumption_priority(&self, _ctx: &ModuleContext) -> i32 {
        0
    }

    fn requested(&self, ctx: &ModuleContext, resource: Resource) -> f32;

    fn receive(&mut self, ctx: &ModuleContext, resource: Resource, amount: f32);
}

pub trait ProducerModule {
    fn production_priority(&self, _ctx: &ModuleContext) -> i32 {
        0
    }

    fn available(&self, ctx: &ModuleContext, resource: Resource) -> f32;

    fn take(&mut self, ctx: &ModuleContext, resource: Resource, amount: f32);
}
