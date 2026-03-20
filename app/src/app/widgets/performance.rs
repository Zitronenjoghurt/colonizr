use colonizr_core::Game;
use colonizr_core::utils::performance_timer::PerformanceTimer;
use egui::Grid;

pub struct PerformanceWidget<'a> {
    app_performance: &'a PerformanceTimer,
    game: &'a Game,
}

impl<'a> PerformanceWidget<'a> {
    pub fn new(app_performance: &'a PerformanceTimer, game: &'a Game) -> Self {
        Self {
            app_performance,
            game,
        }
    }
}

impl egui::Widget for PerformanceWidget<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let p = self.game.performance();
        Grid::new("performance_grid")
            .num_columns(4)
            .show(ui, |ui| {
                ui.strong("Type");
                ui.strong("Average");
                ui.strong("Frequency");
                ui.strong("Load");
                ui.end_row();

                ui.label("App");
                ui.label(self.app_performance.display_average_secs());
                ui.label(self.app_performance.display_updates_per_sec());
                ui.label(self.app_performance.display_budget());
                ui.end_row();

                ui.label("Game");
                ui.label(p.game.display_average_secs());
                ui.label(p.game.display_updates_per_sec());
                ui.label(p.game.display_budget());
                ui.end_row();

                ui.label("Ship");
                ui.label(p.ship.display_average_secs());
                ui.label(p.ship.display_updates_per_sec());
                ui.label(p.ship.display_budget());
                ui.end_row();

                ui.label("Ship Resources");
                ui.label(p.ship_resources.display_average_secs());
                ui.label(p.ship_resources.display_updates_per_sec());
                ui.label(p.ship_resources.display_budget());
                ui.end_row();
            })
            .response
    }
}
