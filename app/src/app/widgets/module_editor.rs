use crate::app::widgets::generic_select::GenericSelect;
use crate::app::widgets::module_selector::ModuleSelector;
use colonizr_core::state::ship::module::kind::battery::Battery;
use colonizr_core::state::ship::module::kind::solar_panel::SolarPanel;
use colonizr_core::state::ship::module::kind::ModuleKind;
use colonizr_core::state::ship::module::ShipModule;
use colonizr_core::state::ship::Ship;
use egui::{DragValue, Grid, Response, Slider, Ui, Widget};

pub struct ModuleEditor<'a> {
    ship: &'a mut Ship,
    selected_index: &'a mut Option<usize>,
    selected_module_kind: &'a mut ModuleKind,
}

impl<'a> ModuleEditor<'a> {
    pub fn new(
        ship: &'a mut Ship,
        selected_index: &'a mut Option<usize>,
        selected_module_kind: &'a mut ModuleKind,
    ) -> Self {
        Self {
            ship,
            selected_index,
            selected_module_kind,
        }
    }

    pub fn selected_mut(&mut self) -> Option<&mut Box<dyn ShipModule>> {
        self.selected_index
            .and_then(|i| self.ship.modules_mut().get_mut(i))
    }

    pub fn show_new(&mut self, ui: &mut Ui) {
        ui.label("Select which module to add.");

        GenericSelect::from_enum(
            self.selected_module_kind,
            "module_editor_module_kind_select",
        )
        .ui(ui);

        if ui.button("Spawn").clicked() {
            self.ship.spawn_module_by_kind(*self.selected_module_kind);
            self.selected_index.replace(self.ship.modules().len() - 1);
        }
    }

    pub fn show_common(ui: &mut Ui, module: &mut Box<dyn ShipModule>) {
        ui.label("Name");
        ui.text_edit_singleline(module.name_mut());
        ui.end_row();

        ui.label("Max Health");
        if ui
            .add(DragValue::new(module.max_health_mut()).speed(0.1))
            .changed()
        {
            *module.current_health_mut() = module.max_health();
        }
        ui.end_row();

        ui.label("Current Health");
        ui.add(DragValue::new(module.current_health_mut()).speed(0.1));
        ui.end_row();

        ui.label("Throttle");
        ui.add(
            Slider::new(module.throttle_mut(), 0.0..=1.0)
                .step_by(0.01)
                .show_value(true),
        );
        ui.end_row();
    }

    pub fn show_battery(ui: &mut Ui, module: &mut Battery) {
        ui.label("Max Capacity");
        ui.add(DragValue::new(module.max_capacity_mut()).speed(0.1));
        ui.end_row();

        ui.label("Current Capacity");
        ui.add(DragValue::new(module.current_capacity_mut()).speed(0.1));
        ui.end_row();

        ui.label("Efficiency");
        ui.add(
            Slider::new(module.efficiency_mut(), 0.0..=1.0)
                .step_by(0.01)
                .show_value(true),
        );
        ui.end_row();

        ui.label("Recharge Rate");
        ui.add(
            Slider::new(module.recharge_rate_mut(), 0.0..=1.0)
                .step_by(0.01)
                .show_value(true),
        );
        ui.end_row();

        ui.label("Discharge Rate");
        ui.add(
            Slider::new(module.discharge_rate_mut(), 0.0..=1.0)
                .step_by(0.01)
                .show_value(true),
        );
        ui.end_row();
    }

    pub fn show_solar_panel(ui: &mut Ui, module: &mut SolarPanel) {
        ui.label("Efficiency");
        ui.add(
            Slider::new(module.efficiency_mut(), 0.0..=1.0)
                .step_by(0.01)
                .show_value(true),
        );
        ui.end_row();

        ui.label("Max Power");
        ui.add(DragValue::new(module.max_power_mut()).speed(0.1));
        ui.end_row();
    }
}

impl Widget for ModuleEditor<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.heading("Module Editor");
                ModuleSelector::new(self.ship.modules(), self.selected_index).ui(ui);
            });

            ui.separator();

            if let Some(module) = self.selected_mut() {
                Grid::new("module_editor_grid")
                    .num_columns(2)
                    .show(ui, |ui| {
                        Self::show_common(ui, module);
                        match module.kind() {
                            ModuleKind::Battery => {
                                if let Some(module) = module.as_any_mut().downcast_mut::<Battery>()
                                {
                                    Self::show_battery(ui, module)
                                }
                            }
                            ModuleKind::SolarPanel => {
                                if let Some(module) =
                                    module.as_any_mut().downcast_mut::<SolarPanel>()
                                {
                                    Self::show_solar_panel(ui, module)
                                }
                            }
                        }
                    });
            } else {
                self.show_new(ui);
            }
        })
        .response
    }
}
