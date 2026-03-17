use crate::state::ship::module::{
    ConsumerModule, ModuleContext, ModuleKind, ProducerModule, ShipModule,
};
use crate::types::resource::Resource;

#[derive(Debug)]
pub struct Battery {
    name: String,
    max_health: f32,
    current_health: f32,
    throttle: f32,
    max_capacity: f32,
    current_capacity: f32,
    efficiency: f32,
    recharge_rate: f32,
    discharge_rate: f32,
    /// How much of the recharge potential is currently being used.
    recharge_load: f32,
    /// How much of the discharge potential is currently being used.
    discharge_load: f32,
}

impl Battery {
    pub fn max_capacity(&self) -> f32 {
        self.max_capacity * self.health()
    }

    pub fn max_recharge(&self, delta: f32) -> f32 {
        self.max_capacity() * self.recharge_rate * self.health() * delta * self.throttle
    }

    pub fn max_discharge(&self, delta: f32) -> f32 {
        self.max_capacity() * self.discharge_rate * self.health() * delta * self.throttle
    }
}

impl ShipModule for Battery {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> ModuleKind {
        ModuleKind::Battery
    }

    fn tick(&mut self, _ctx: &ModuleContext) {
        self.recharge_load = 0.0;
        self.discharge_load = 0.0;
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
        (self.discharge_load + self.recharge_load) / 2.0
    }

    fn as_consumer(&self) -> Option<&dyn ConsumerModule> {
        Some(self)
    }

    fn as_producer(&self) -> Option<&dyn ProducerModule> {
        Some(self)
    }

    fn as_consumer_mut(&mut self) -> Option<&mut dyn ConsumerModule> {
        Some(self)
    }

    fn as_producer_mut(&mut self) -> Option<&mut dyn ProducerModule> {
        Some(self)
    }

    fn as_battery(&self) -> Option<&Battery> {
        Some(self)
    }

    fn as_battery_mut(&mut self) -> Option<&mut Battery> {
        Some(self)
    }
}

impl ConsumerModule for Battery {
    fn consumption_priority(&self, _ctx: &ModuleContext) -> i32 {
        -100
    }

    fn requested(&self, ctx: &ModuleContext, resource: Resource) -> f32 {
        if resource == Resource::Energy {
            let max_recharge = self.max_recharge(ctx.delta);
            if max_recharge > self.max_capacity() - self.current_capacity {
                self.max_capacity() - self.current_capacity
            } else {
                max_recharge
            }
        } else {
            0.0
        }
    }

    fn receive(&mut self, ctx: &ModuleContext, resource: Resource, amount: f32) {
        if resource == Resource::Energy {
            self.current_capacity += amount * self.efficiency;
            if self.current_capacity > self.max_capacity() {
                self.current_capacity = self.max_capacity();
            }
            self.recharge_load = amount / self.max_recharge(ctx.delta);
        }
    }
}

impl ProducerModule for Battery {
    fn production_priority(&self, _ctx: &ModuleContext) -> i32 {
        0
    }

    fn available(&self, ctx: &ModuleContext, resource: Resource) -> f32 {
        if resource == Resource::Energy {
            let max_discharge = self.max_discharge(ctx.delta);
            if self.current_capacity < max_discharge {
                self.current_capacity
            } else {
                max_discharge
            }
        } else {
            0.0
        }
    }

    fn take(&mut self, ctx: &ModuleContext, resource: Resource, amount: f32) {
        if resource == Resource::Energy {
            self.current_capacity -= amount;
            if self.current_capacity < 0.0 {
                self.current_capacity = 0.0;
            }
            self.discharge_load = amount / self.max_discharge(ctx.delta);
        }
    }
}
