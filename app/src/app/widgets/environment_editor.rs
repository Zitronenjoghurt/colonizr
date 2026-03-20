use colonizr_core::state::environment::Environment;
use egui::{Grid, Response, Slider, Ui, Widget};

pub struct EnvironmentEditor<'a> {
    environment: &'a mut Environment,
}

impl<'a> EnvironmentEditor<'a> {
    pub fn new(environment: &'a mut Environment) -> Self {
        Self { environment }
    }
}

impl Widget for EnvironmentEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        Grid::new("environment_editor_grid")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label("Sun Intensity");
                ui.add(
                    Slider::new(&mut self.environment.sun_intensity, 0.0..=1.0).show_value(true),
                );
                ui.end_row();
            })
            .response
    }
}
