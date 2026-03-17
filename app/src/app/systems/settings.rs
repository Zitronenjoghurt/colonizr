use crate::icons;
use strum_macros::EnumIter;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub dev_mode: bool,
    pub ui_scale: f32,
    pub current_tab: SettingsTab,
    #[serde(skip, default = "default_true")]
    pub dirty: bool,
}

fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            dev_mode: false,
            ui_scale: Settings::DEFAULT_UI_SCALE,
            current_tab: SettingsTab::default(),
            dirty: true,
        }
    }
}

impl Settings {
    #[cfg(not(target_arch = "wasm32"))]
    pub const DEFAULT_UI_SCALE: f32 = 1.5;
    #[cfg(target_arch = "wasm32")]
    pub const DEFAULT_UI_SCALE: f32 = 2.0;

    pub fn apply(&mut self, ctx: &egui::Context) {
        if !self.dirty {
            return;
        }

        ctx.set_pixels_per_point(self.ui_scale);

        self.dirty = false;
    }
}

#[derive(
    Debug, Default, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, EnumIter,
)]
pub enum SettingsTab {
    #[default]
    General,
}

impl SettingsTab {
    pub fn title(&self) -> &'static str {
        match self {
            SettingsTab::General => "General",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            SettingsTab::General => icons::GEAR_SIX,
        }
    }
}
