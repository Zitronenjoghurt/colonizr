use crate::app::tabs::{Tab, TabViewer};
use crate::{icons, Colonizr};
use egui::{CentralPanel, TopBottomPanel};

impl Colonizr {
    pub fn render(&mut self, ctx: &egui::Context) {
        TopBottomPanel::top("top_panel").show(ctx, |ui| {
            self.show_top_panel(ui);
        });

        CentralPanel::default().show(ctx, |ui| {
            let mut viewer = TabViewer {
                game: &mut self.game,
                performance: &mut self.performance,
                settings: &mut self.settings,
                toasts: &mut self.toasts,
            };

            egui_dock::DockArea::new(&mut self.dock)
                .style(egui_dock::Style::from_egui(ctx.style().as_ref()))
                .show_leaf_collapse_buttons(false)
                .show_leaf_close_all_buttons(false)
                .show_inside(ui, &mut viewer);
        });
    }

    fn open_tab(&mut self, tab: Tab) {
        if let Some((surface_idx, node_idx, tab_idx)) = self.dock.find_tab(&tab) {
            self.dock.set_active_tab((surface_idx, node_idx, tab_idx));
        } else {
            self.dock.push_to_focused_leaf(tab);
            if let Some((surface_idx, node_idx, tab_idx)) = self.dock.find_tab(&tab) {
                self.dock.set_active_tab((surface_idx, node_idx, tab_idx));
            }
        }
    }

    fn show_top_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("ColonizR");

            ui.separator();

            if ui.button(icons::GEAR).clicked() {
                self.open_tab(Tab::Settings);
            }

            if self.settings.dev_mode {
                ui.menu_button(icons::BRACKETS_CURLY, |ui| {
                    if ui.button("Performance").clicked() {
                        self.open_tab(Tab::Performance);
                    }
                })
                .response
                .on_hover_text("Debug Tools");
            }
        });
    }
}
