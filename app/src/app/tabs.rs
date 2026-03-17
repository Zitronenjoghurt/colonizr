use crate::app::systems::settings::Settings;
use colonizr_core::utils::performance_timer::PerformanceTimer;
use egui::{Ui, WidgetText};
use strum_macros::EnumIter;

mod performance;
mod settings;

pub struct TabViewer<'a> {
    pub game: &'a mut colonizr_core::Game,
    pub performance: &'a mut PerformanceTimer,
    pub settings: &'a mut Settings,
    pub toasts: &'a mut egui_notify::Toasts,
}

impl<'a> egui_dock::TabViewer for TabViewer<'a> {
    type Tab = Tab;

    fn title(&mut self, tab: &mut Self::Tab) -> WidgetText {
        tab.title().into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Self::Tab) {
        match tab {
            Tab::Performance => performance::show(self, ui),
            Tab::Settings => settings::show(self, ui),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, EnumIter)]
pub enum Tab {
    Performance,
    Settings,
}

impl Tab {
    pub fn title(&self) -> &'static str {
        match self {
            Tab::Performance => "Performance",
            Tab::Settings => "Settings",
        }
    }
}
