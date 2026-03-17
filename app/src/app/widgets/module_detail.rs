use colonizr_core::state::ship::module::ShipModule;
use egui::{Response, Ui, Widget};

pub struct ModuleDetail<'a> {
    module: &'a mut dyn ShipModule,
}

impl<'a> ModuleDetail<'a> {
    pub fn new(module: &'a mut dyn ShipModule) -> Self {
        Self { module }
    }
}

impl Widget for ModuleDetail<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.label("Placeholder")
    }
}
