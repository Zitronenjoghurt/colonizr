use crate::state::environment::Environment;
use crate::types::resource::Resource;
use std::fmt::{Debug, Display};
use strum_macros::EnumIter;

pub mod battery;
pub mod solar_panel;

pub struct ModuleContext<'a> {
    pub delta: f32,
    pub environment: &'a Environment,
}

#[derive(
    Debug, Default, Clone, Copy, PartialEq, Eq, Hash, EnumIter, serde::Serialize, serde::Deserialize,
)]
pub enum ModuleKind {
    #[default]
    Battery,
    SolarPanel,
}

impl Display for ModuleKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleKind::Battery => write!(f, "Battery"),
            ModuleKind::SolarPanel => write!(f, "Solar Panel"),
        }
    }
}

pub trait ShipModule: Debug {
    fn name(&self) -> &str;
    fn kind(&self) -> ModuleKind;

    fn tick(&mut self, _ctx: &ModuleContext) {}

    fn max_health(&self) -> f32;

    fn current_health(&self) -> f32;

    fn health(&self) -> f32 {
        self.current_health() / self.max_health()
    }

    fn throttle(&self) -> f32;

    fn throttle_mut(&mut self) -> &mut f32;

    fn load(&self) -> f32;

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

    fn as_battery(&self) -> Option<&battery::Battery> {
        None
    }

    fn as_battery_mut(&mut self) -> Option<&mut battery::Battery> {
        None
    }

    fn as_solar_panel(&self) -> Option<&solar_panel::SolarPanel> {
        None
    }

    fn as_solar_panel_mut(&mut self) -> Option<&mut solar_panel::SolarPanel> {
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
