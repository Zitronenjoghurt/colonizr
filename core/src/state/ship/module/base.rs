#[derive(Debug)]
pub struct ModuleBase {
    pub name: String,
    pub max_health: f32,
    pub current_health: f32,
    pub throttle: f32,
}

impl Default for ModuleBase {
    fn default() -> Self {
        Self {
            name: "".to_string(),
            max_health: 100.0,
            current_health: 100.0,
            throttle: 1.0,
        }
    }
}

impl ModuleBase {
    pub fn new_default(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }
}
