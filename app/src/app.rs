use crate::app::tabs::Tab;
use eframe::{Frame, Storage};
use egui::{Context, FontDefinitions};
use egui_dock::DockState;
use egui_notify::Toasts;

mod rendering;
mod systems;
mod tabs;
mod widgets;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Colonizr {
    dock: DockState<Tab>,
    settings: systems::settings::Settings,
    #[serde(skip, default)]
    toasts: Toasts,
}

impl Default for Colonizr {
    fn default() -> Self {
        Self {
            dock: DockState::new(vec![]),
            settings: systems::settings::Settings::default(),
            toasts: Toasts::default(),
        }
    }
}

impl Colonizr {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        Self::setup_fonts(&cc.egui_ctx);
        cc.storage
            .and_then(|storage| eframe::get_value::<Self>(storage, eframe::APP_KEY))
            .unwrap_or_default()
    }

    fn setup_fonts(ctx: &Context) {
        let mut fonts = FontDefinitions::default();
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
        ctx.set_fonts(fonts);
    }
}

impl eframe::App for Colonizr {
    fn update(&mut self, ctx: &Context, _frame: &mut Frame) {
        self.render(ctx);
        self.settings.apply(ctx);
        self.toasts.show(ctx);
    }

    fn save(&mut self, storage: &mut dyn Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }
}
