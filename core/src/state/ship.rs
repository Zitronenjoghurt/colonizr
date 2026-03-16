use crate::state::environment::Environment;
use crate::state::ship::module::ModuleContext;

pub mod module;
mod systems;

pub struct ShipContext<'a> {
    pub delta: f32,
    pub environment: &'a Environment,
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
    pub modules: Vec<Box<dyn module::ShipModule>>,
}

impl Ship {
    pub fn tick(&mut self, ctx: &ShipContext) {
        for module in &mut self.modules {
            module.tick(&ctx.module_context())
        }
        let report = self.manage_resources(ctx);
        println!("{:#?}", report);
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
