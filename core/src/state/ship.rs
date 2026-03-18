use crate::performance::Performance;
use crate::state::environment::Environment;
use crate::state::ship::module::ModuleContext;
use crate::state::ship::systems::resources::ResourceReport;

pub mod module;
mod systems;

pub struct ShipContext<'a> {
    pub delta: f32,
    pub environment: &'a Environment,
    pub performance: &'a mut Performance,
}

impl<'a> ShipContext<'a> {
    pub fn module_context(&self) -> ModuleContext<'a> {
        ModuleContext {
            delta: self.delta,
            environment: self.environment,
        }
    }
}

#[derive(Default, Debug)]
pub struct Ship {
    modules: Vec<Box<dyn module::ShipModule>>,
    resource_report: ResourceReport,
}

impl Ship {
    pub fn tick(&mut self, ctx: &mut ShipContext) {
        ctx.performance.ship.start();

        for module in &mut self.modules {
            module.tick(&ctx.module_context())
        }

        ctx.performance.ship_resources.start();
        self.manage_resources(ctx);
        ctx.performance.ship_resources.stop();

        ctx.performance.ship.stop();
    }

    pub fn modules(&self) -> &[Box<dyn module::ShipModule>] {
        &self.modules
    }

    pub fn modules_mut(&mut self) -> &mut [Box<dyn module::ShipModule>] {
        &mut self.modules
    }

    pub fn consumers(&self) -> impl Iterator<Item = &dyn module::ConsumerModule> {
        self.modules.iter().filter_map(|m| m.as_consumer())
    }

    pub fn producers(&self) -> impl Iterator<Item = &dyn module::ProducerModule> {
        self.modules.iter().filter_map(|m| m.as_producer())
    }

    pub fn consumers_mut(&mut self) -> impl Iterator<Item = &mut dyn module::ConsumerModule> {
        self.modules.iter_mut().filter_map(|m| m.as_consumer_mut())
    }

    pub fn producers_mut(&mut self) -> impl Iterator<Item = &mut dyn module::ProducerModule> {
        self.modules.iter_mut().filter_map(|m| m.as_producer_mut())
    }
}
