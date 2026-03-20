use crate::state::ship::module::base::ModuleBase;
use crate::state::ship::module::kind::ModuleKind;
use crate::state::ship::module::roles::storage::StorageModule;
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

    pub fn discharge_rate(&self) -> f32 {
        self.discharge_rate
    }

    pub fn discharge_rate_mut(&mut self) -> &mut f32 {
        &mut self.discharge_rate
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

    fn tick(&mut self, _ctx: &ModuleContext) {}

    fn check_specific(&mut self) {
        if self.current_capacity > self.max_capacity() {
            self.current_capacity = self.max_capacity();
        }

        if self.current_capacity < 0.0 {
            self.current_capacity = 0.0;
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn as_storage(&self) -> Option<&dyn StorageModule> {
        Some(self)
    }

    fn as_storage_mut(&mut self) -> Option<&mut dyn StorageModule> {
        Some(self)
    }
}

impl StorageModule for Battery {
    fn storage_priority(&self, _ctx: &ModuleContext) -> i32 {
        0
    }

    fn requested(&self, ctx: &ModuleContext, resource: Resource) -> f32 {
        if resource != Resource::Energy {
            return 0.0;
        }

        let room = self.max_capacity() - self.current_capacity;
        let max_recharge = self.max_recharge(ctx.delta);
        room.min(max_recharge)
    }

    fn receive(&mut self, _ctx: &ModuleContext, resource: Resource, amount: f32) {
        if resource == Resource::Energy {
            self.current_capacity += amount * self.efficiency();
        }
    }

    fn available(&self, ctx: &ModuleContext, resource: Resource) -> f32 {
        if resource != Resource::Energy {
            return 0.0;
        }

        let max_discharge = self.max_discharge(ctx.delta);
        self.current_capacity.min(max_discharge)
    }

    fn take(&mut self, _ctx: &ModuleContext, resource: Resource, amount: f32) {
        if resource == Resource::Energy {
            self.current_capacity -= amount;
        }
    }
}
