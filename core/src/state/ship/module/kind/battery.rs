use crate::state::ship::module::base::ModuleBase;
use crate::state::ship::module::kind::ModuleKind;
use crate::state::ship::module::roles::consumer::ConsumerModule;
use crate::state::ship::module::roles::producer::ProducerModule;
use crate::state::ship::module::{ModuleContext, ShipModule};
use crate::types::resource::Resource;
use std::any::Any;

#[derive(Debug)]
pub struct Battery {
    base: ModuleBase,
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

impl Default for Battery {
    fn default() -> Self {
        Self {
            base: ModuleBase::new_default("New Battery"),
            max_capacity: 100.0,
            current_capacity: 0.0,
            efficiency: 1.0,
            recharge_rate: 0.05,
            discharge_rate: 0.05,
            recharge_load: 0.0,
            discharge_load: 0.0,
        }
    }
}

impl Battery {
    pub fn max_capacity(&self) -> f32 {
        self.max_capacity * self.health()
    }

    pub fn max_capacity_mut(&mut self) -> &mut f32 {
        &mut self.max_capacity
    }

    pub fn max_recharge(&self, delta: f32) -> f32 {
        self.max_capacity() * self.recharge_rate * self.health() * delta * self.base.throttle
    }

    pub fn max_discharge(&self, delta: f32) -> f32 {
        self.max_capacity() * self.discharge_rate * self.health() * delta * self.base.throttle
    }

    pub fn current_capacity(&self) -> f32 {
        self.current_capacity
    }

    pub fn current_capacity_mut(&mut self) -> &mut f32 {
        &mut self.current_capacity
    }

    pub fn efficiency(&self) -> f32 {
        self.efficiency
    }

    pub fn efficiency_mut(&mut self) -> &mut f32 {
        &mut self.efficiency
    }

    pub fn recharge_rate(&self) -> f32 {
        self.recharge_rate
    }

    pub fn recharge_rate_mut(&mut self) -> &mut f32 {
        &mut self.recharge_rate
    }

    pub fn recharge_load(&self) -> f32 {
        self.recharge_load
    }

    pub fn discharge_rate(&self) -> f32 {
        self.discharge_rate
    }

    pub fn discharge_rate_mut(&mut self) -> &mut f32 {
        &mut self.discharge_rate
    }

    pub fn discharge_load(&self) -> f32 {
        self.discharge_load
    }
}

impl ShipModule for Battery {
    fn base(&self) -> &ModuleBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut ModuleBase {
        &mut self.base
    }

    fn kind(&self) -> ModuleKind {
        ModuleKind::Battery
    }

    fn tick(&mut self, _ctx: &ModuleContext) {
        self.recharge_load = 0.0;
        self.discharge_load = 0.0;
    }

    fn check_specific(&mut self) {
        if self.current_capacity > self.max_capacity() {
            self.current_capacity = self.max_capacity();
        }

        if self.current_capacity < 0.0 {
            self.current_capacity = 0.0;
        }
    }

    fn load(&self) -> f32 {
        (self.discharge_load + self.recharge_load) / 2.0
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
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
            self.discharge_load = amount / self.max_discharge(ctx.delta);
        }
    }
}
