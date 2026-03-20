use crate::state::environment::Environment;
use kind::ModuleKind;
use std::fmt::Debug;

mod base;
pub mod kind;
pub mod roles;

pub struct ModuleContext<'a> {
    pub delta: f32,
    pub environment: &'a Environment,
}

pub trait ShipModule: Debug {
    fn base(&self) -> &base::ModuleBase;
    fn base_mut(&mut self) -> &mut base::ModuleBase;
    fn kind(&self) -> ModuleKind;

    fn tick(&mut self, _ctx: &ModuleContext) {}

    fn check(&mut self) {
        if self.current_health() > self.max_health() {
            *self.current_health_mut() = self.max_health();
        }
        if self.current_health() < 0.0 {
            *self.current_health_mut() = 0.0;
        }
        self.check_specific();
    }

    /// Validate module-specific state
    fn check_specific(&mut self) {}

    fn name(&self) -> &str {
        &self.base().name
    }

    fn name_mut(&mut self) -> &mut String {
        &mut self.base_mut().name
    }

    fn max_health(&self) -> f32 {
        self.base().max_health
    }

    fn max_health_mut(&mut self) -> &mut f32 {
        &mut self.base_mut().max_health
    }

    fn current_health(&self) -> f32 {
        self.base().current_health
    }

    fn current_health_mut(&mut self) -> &mut f32 {
        &mut self.base_mut().current_health
    }

    fn health(&self) -> f32 {
        self.current_health() / self.max_health()
    }

    fn throttle(&self) -> f32 {
        self.base().throttle
    }

    fn throttle_mut(&mut self) -> &mut f32 {
        &mut self.base_mut().throttle
    }

    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;

    fn as_consumer(&self) -> Option<&dyn roles::consumer::ConsumerModule> {
        None
    }

    fn as_consumer_mut(&mut self) -> Option<&mut dyn roles::consumer::ConsumerModule> {
        None
    }

    fn as_producer(&self) -> Option<&dyn roles::producer::ProducerModule> {
        None
    }

    fn as_producer_mut(&mut self) -> Option<&mut dyn roles::producer::ProducerModule> {
        None
    }

    fn as_storage(&self) -> Option<&dyn roles::storage::StorageModule> {
        None
    }

    fn as_storage_mut(&mut self) -> Option<&mut dyn roles::storage::StorageModule> {
        None
    }
}
