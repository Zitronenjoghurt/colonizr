use crate::app::systems::settings::Settings;
use egui::{Ui, WidgetText};
use strum_macros::EnumIter;

mod settings;

pub struct TabViewer<'a> {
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
            Tab::Settings => settings::show(self, ui),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, EnumIter)]
pub enum Tab {
    Settings,
}

impl Tab {
    pub fn title(&self) -> &'static str {
        match self {
            Tab::Settings => "Settings",
        }
    }
}
