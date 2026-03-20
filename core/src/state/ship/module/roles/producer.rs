use crate::state::ship::module::ModuleContext;
use crate::types::resource::Resource;

pub trait ProducerModule {
    fn production_priority(&self, _ctx: &ModuleContext) -> i32 {
        0
    }

    fn available(&self, ctx: &ModuleContext, resource: Resource) -> f32;

    fn take(&mut self, ctx: &ModuleContext, resource: Resource, amount: f32);
}
