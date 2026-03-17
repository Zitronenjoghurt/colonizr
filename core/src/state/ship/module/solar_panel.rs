use crate::state::ship::module::{ModuleContext, ModuleKind, ProducerModule, ShipModule};
use crate::types::resource::Resource;

#[derive(Debug)]
pub struct SolarPanel {
    name: String,
    max_health: f32,
    current_health: f32,
    throttle: f32,
    efficiency: f32,
    power_production: f32,
    /// How much of the power production potential is currently being used.
    production_load: f32,
}

impl SolarPanel {
    pub fn available_power(&self, ctx: &ModuleContext, delta: f32) -> f32 {
        ctx.environment.sun_intensity
            * self.efficiency
            * self.power_production
            * self.health()
            * delta
            * self.throttle
    }
}

impl ShipModule for SolarPanel {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> ModuleKind {
        ModuleKind::SolarPanel
    }

    fn max_health(&self) -> f32 {
        self.max_health
    }

    fn current_health(&self) -> f32 {
        self.current_health
    }

    fn throttle(&self) -> f32 {
        self.throttle
    }

    fn throttle_mut(&mut self) -> &mut f32 {
        &mut self.throttle
    }

    fn load(&self) -> f32 {
        self.production_load
    }

    fn as_producer(&self) -> Option<&dyn ProducerModule> {
        Some(self)
    }

    fn as_producer_mut(&mut self) -> Option<&mut dyn ProducerModule> {
        Some(self)
    }

    fn as_solar_panel(&self) -> Option<&SolarPanel> {
        Some(self)
    }

    fn as_solar_panel_mut(&mut self) -> Option<&mut SolarPanel> {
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
