use crate::state::ship::module::base::ModuleBase;
use crate::state::ship::module::kind::ModuleKind;
use crate::state::ship::module::roles::producer::ProducerModule;
use crate::state::ship::module::{ModuleContext, ShipModule};
use crate::types::resource::Resource;
use std::any::Any;

#[derive(Debug)]
pub struct SolarPanel {
    base: ModuleBase,
    efficiency: f32,
    power_production: f32,
    /// How much of the power production potential is currently being used.
    production_load: f32,
}

impl Default for SolarPanel {
    fn default() -> Self {
        Self {
            base: ModuleBase::new_default("New Solar Panel"),
            efficiency: 1.0,
            power_production: 100.0,
            production_load: 0.0,
        }
    }
}

impl SolarPanel {
    pub fn available_power(&self, ctx: &ModuleContext, delta: f32) -> f32 {
        ctx.environment.sun_intensity
            * self.efficiency
            * self.power_production
            * self.health()
            * delta
            * self.base.throttle
    }

    pub fn production_load(&self) -> f32 {
        self.production_load
    }

    pub fn efficiency(&self) -> f32 {
        self.efficiency
    }

    pub fn efficiency_mut(&mut self) -> &mut f32 {
        &mut self.efficiency
    }

    pub fn max_power(&self) -> f32 {
        self.power_production
    }

    pub fn max_power_mut(&mut self) -> &mut f32 {
        &mut self.power_production
    }
}

impl ShipModule for SolarPanel {
    fn base(&self) -> &ModuleBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut ModuleBase {
        &mut self.base
    }

    fn kind(&self) -> ModuleKind {
        ModuleKind::SolarPanel
    }

    fn load(&self) -> f32 {
        self.production_load
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn as_producer(&self) -> Option<&dyn ProducerModule> {
        Some(self)
    }

    fn as_producer_mut(&mut self) -> Option<&mut dyn ProducerModule> {
        Some(self)
    }
}

impl ProducerModule for SolarPanel {
    fn production_priority(&self, _ctx: &ModuleContext) -> i32 {
        100
    }

    fn available(&self, ctx: &ModuleContext, resource: Resource) -> f32 {
        if resource == Resource::Energy {
            self.available_power(ctx, ctx.delta)
        } else {
            0.0
        }
    }

    fn take(&mut self, ctx: &ModuleContext, resource: Resource, amount: f32) {
        if resource == Resource::Energy {
            self.production_load = amount / self.available_power(ctx, ctx.delta);
        }
    }
}
