use crate::state::ship::module::ModuleContext;
use crate::types::resource::Resource;

pub trait ConsumerModule {
    fn consumption_priority(&self, _ctx: &ModuleContext) -> i32 {
        0
    }

    fn requested(&self, ctx: &ModuleContext, resource: Resource) -> f32;

    fn receive(&mut self, ctx: &ModuleContext, resource: Resource, amount: f32);
}
