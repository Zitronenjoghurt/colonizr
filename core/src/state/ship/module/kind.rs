use crate::state::ship::module::ShipModule;
use std::fmt::Display;
use strum_macros::EnumIter;

pub mod battery;
pub mod solar_panel;

#[derive(
    Debug, Default, Clone, Copy, PartialEq, Eq, Hash, EnumIter, serde::Serialize, serde::Deserialize,
)]
pub enum ModuleKind {
    #[default]
    Battery,
    SolarPanel,
}

impl ModuleKind {
    pub fn spawn(&self) -> Box<dyn ShipModule> {
        match self {
            Self::Battery => Box::new(battery::Battery::default()),
            Self::SolarPanel => Box::new(solar_panel::SolarPanel::default()),
        }
    }
}

impl Display for ModuleKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleKind::Battery => write!(f, "Battery"),
            ModuleKind::SolarPanel => write!(f, "Solar Panel"),
        }
    }
}
