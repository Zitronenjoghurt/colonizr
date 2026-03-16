pub mod environment;
pub mod ship;

pub struct GameState {
    pub ship: ship::Ship,
    pub environment: environment::Environment,
}
