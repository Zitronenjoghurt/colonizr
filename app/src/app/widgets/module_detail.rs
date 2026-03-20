use colonizr_core::state::ship::module::kind::battery::Battery;
use colonizr_core::state::ship::module::kind::solar_panel::SolarPanel;
use colonizr_core::state::ship::module::kind::ModuleKind;
use colonizr_core::state::ship::module::ShipModule;
use colonizr_core::state::ship::systems::resources::ResourceReport;
use colonizr_core::types::resource::Resource;
use egui::{Grid, ProgressBar, Response, Slider, Ui, Widget};

pub struct ModuleDetail<'a> {
    module: &'a mut dyn ShipModule,
    module_index: usize,
    resource_report: &'a ResourceReport,
}

impl<'a> ModuleDetail<'a> {
    pub fn new(
        module: &'a mut dyn ShipModule,
        module_index: usize,
        resource_report: &'a ResourceReport,
    ) -> Self {
        Self {
            module,
            module_index,
            resource_report,
        }
    }

    fn show_battery(ui: &mut Ui, module: &mut Battery) {
        ui.label("Capacity");
        ui.add(
            ProgressBar::new(module.current_capacity() / module.max_capacity()).text(format!(
                "{:.2}% ({:.2} / {:.2})",
                module.current_capacity() / module.max_capacity() * 100.0,
                module.current_capacity(),
                module.max_capacity()
            )),
        );
        ui.end_row();

        ui.label("Efficiency");
        ui.label(format!("{:.2}%", module.efficiency() * 100.0));
        ui.end_row();

        ui.label("Recharge Rate");
        ui.label(format!("{:.2}%", module.recharge_rate() * 100.0));
        ui.end_row();

        ui.label("Discharge Rate");
        ui.label(format!("{:.2}%", module.discharge_rate() * 100.0));
        ui.end_row();
    }

    fn show_solar_panel(ui: &mut Ui, module: &mut SolarPanel) {
        ui.label("Efficiency");
        ui.label(format!("{:.2}%", module.efficiency() * 100.0));
        ui.end_row();

        ui.label("Max Power");
        ui.label(format!("{:.2}", module.max_power()));
        ui.end_row();
    }
}

impl Widget for ModuleDetail<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            ui.heading(self.module.name());
            ui.label(self.module.kind().to_string());

            ui.separator();

            Grid::new("module_details_grid")
                .num_columns(2)
                .show(ui, |ui| {
                    ui.label("Health");
                    ui.add(
                        ProgressBar::new(self.module.health())
                            .text(format!("{:.2}%", self.module.health() * 100.0)),
                    );
                    ui.end_row();

                    ui.label("Throttle");
                    ui.add(Slider::new(self.module.throttle_mut(), 0.0..=1.0).show_value(true));
                    ui.end_row();

                    if let Some(stat) = self
                        .resource_report
                        .module_stat(Resource::Energy, self.module_index)
                    {
                        if stat.available > 0.0 {
                            ui.label("Producing");
                            ui.add(
                                ProgressBar::new(stat.produced / stat.available).text(format!(
                                    "{:.1} / {:.1} MW",
                                    stat.produced, stat.available
                                )),
                            );
                            ui.end_row();
                        }

                        if stat.requested > 0.0 {
                            ui.label("Consuming");
                            ui.add(
                                ProgressBar::new(stat.consumed / stat.requested).text(format!(
                                    "{:.1} / {:.1} MW",
                                    stat.consumed, stat.requested
                                )),
                            );
                            ui.end_row();
                        }

                        if stat.storage_requested > 0.0 {
                            ui.label("Charging");
                            ui.add(
                                ProgressBar::new(stat.storage_charged / stat.storage_requested)
                                    .text(format!(
                                        "{:.1} / {:.1} MW",
                                        stat.storage_charged, stat.storage_requested
                                    )),
                            );
                            ui.end_row();
                        }

                        if stat.storage_available > 0.0 {
                            ui.label("Discharging");
                            ui.add(
                                ProgressBar::new(stat.storage_discharged / stat.storage_available)
                                    .text(format!(
                                        "{:.1} / {:.1} MW",
                                        stat.storage_discharged, stat.storage_available
                                    )),
                            );
                            ui.end_row();
                        }
                    }

                    match self.module.kind() {
                        ModuleKind::Battery => {
                            if let Some(battery) =
                                self.module.as_any_mut().downcast_mut::<Battery>()
                            {
                                Self::show_battery(ui, battery);
                            }
                        }
                        ModuleKind::SolarPanel => {
                            if let Some(solar_panel) =
                                self.module.as_any_mut().downcast_mut::<SolarPanel>()
                            {
                                Self::show_solar_panel(ui, solar_panel);
                            }
                        }
                    }
                });
        })
        .response
    }
}
