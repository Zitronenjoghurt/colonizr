use crate::app::widgets::generic_select::GenericSelect;
use crate::app::widgets::module_selector::ModuleSelector;
use colonizr_core::state::ship::module::{ModuleKind, ShipModule};
use egui::{Response, Ui, Widget};

pub struct ModuleEditor<'a> {
    modules: &'a mut [Box<dyn ShipModule>],
    selected_index: &'a mut Option<usize>,
    selected_module_kind: &'a mut ModuleKind,
}

impl<'a> ModuleEditor<'a> {
    pub fn new(
        modules: &'a mut [Box<dyn ShipModule>],
        selected_index: &'a mut Option<usize>,
        selected_module_kind: &'a mut ModuleKind,
    ) -> Self {
        Self {
            modules,
            selected_index,
            selected_module_kind,
        }
    }

    pub fn selected_mut(&mut self) -> Option<&mut Box<dyn ShipModule>> {
        self.selected_index.and_then(|i| self.modules.get_mut(i))
    }

    pub fn show_new(&mut self, ui: &mut Ui) {
        ui.label("Select which module to add.");
        GenericSelect::from_enum(
            self.selected_module_kind,
            "module_editor_module_kind_select",
        )
        .ui(ui);
    }

    pub fn show_common(ui: &mut Ui, module: &mut Box<dyn ShipModule>) {}

    pub fn show_battery(ui: &mut Ui, module: &mut Box<dyn ShipModule>) {
        Self::show_common(ui, module);
    }

    pub fn show_solar_panel(ui: &mut Ui, module: &mut Box<dyn ShipModule>) {
        Self::show_common(ui, module);
    }
}

impl Widget for ModuleEditor<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.heading("Module Editor");
                ModuleSelector::new(self.modules, self.selected_index).ui(ui);
            });

            ui.separator();

            if let Some(module) = self.selected_mut() {
                match module.kind() {
                    ModuleKind::Battery => Self::show_battery(ui, module),
                    ModuleKind::SolarPanel => Self::show_solar_panel(ui, module),
                }
            } else {
                self.show_new(ui);
            }
        })
        .response
    }
}
