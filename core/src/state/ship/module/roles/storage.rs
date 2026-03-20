use crate::state::ship::module::ModuleContext;

pub trait StorageModule {
    fn storage_priority(&self, _ctx: &ModuleContext) -> i32 {
        0
    }

    fn requested(&self, _ctx: &ModuleContext, _resource: crate::types::resource::Resource) -> f32;

    fn receive(
        &mut self,
        _ctx: &ModuleContext,
        _resource: crate::types::resource::Resource,
        _amount: f32,
    );

    fn available(&self, _ctx: &ModuleContext, _resource: crate::types::resource::Resource) -> f32;

    fn take(
        &mut self,
        _ctx: &ModuleContext,
        _resource: crate::types::resource::Resource,
        _amount: f32,
    );
}
