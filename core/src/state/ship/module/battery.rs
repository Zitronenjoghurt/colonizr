use crate::state::ship::module::{
    ConsumerModule, ModuleContext, ModuleKind, ProducerModule, ShipModule,
};
use crate::types::resource::Resource;

#[derive(Debug)]
pub struct Battery {
    pub name: String,
    pub max_health: f32,
    pub current_health: f32,
    pub max_capacity: f32,
    pub current_capacity: f32,
    pub efficiency: f32,
    pub recharge_rate: f32,
    pub discharge_rate: f32,
}

impl Battery {
    pub fn max_capacity(&self) -> f32 {
        self.max_capacity * self.health()
    }
}

impl ShipModule for Battery {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> ModuleKind {
        ModuleKind::Battery
    }

    fn max_health(&self) -> f32 {
        self.max_health
    }

    fn current_health(&self) -> f32 {
        self.current_health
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
            let max_requested =
                self.max_capacity() * self.recharge_rate * self.health() * ctx.delta;
            if max_requested > self.max_capacity() - self.current_capacity {
                self.max_capacity() - self.current_capacity
            } else {
                max_requested
            }
        } else {
            0.0
        }
    }

    fn receive(&mut self, _ctx: &ModuleContext, resource: Resource, amount: f32) {
        if resource == Resource::Energy {
            self.current_capacity += amount * self.efficiency;
            if self.current_capacity > self.max_capacity() {
                self.current_capacity = self.max_capacity();
            }
        }
    }
}

impl ProducerModule for Battery {
    fn production_priority(&self, _ctx: &ModuleContext) -> i32 {
        0
    }

    fn available(&self, ctx: &ModuleContext, resource: Resource) -> f32 {
        if resource == Resource::Energy {
            let max_possible =
                self.max_capacity() * self.discharge_rate * self.health() * ctx.delta;
            if self.current_capacity < max_possible {
                self.current_capacity
            } else {
                max_possible
            }
        } else {
            0.0
        }
    }

    fn take(&mut self, _ctx: &ModuleContext, resource: Resource, amount: f32) {
        if resource == Resource::Energy {
            self.current_capacity -= amount;
            if self.current_capacity < 0.0 {
                self.current_capacity = 0.0;
            }
        }
    }
}
