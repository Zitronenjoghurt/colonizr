use crate::performance::Performance;
use crate::state::ship::ShipContext;

pub mod environment;
pub mod ship;

pub struct GameStateCtx<'a> {
    pub delta: f32,
    pub performance: &'a mut Performance,
}

#[derive(Default)]
pub struct GameState {
    pub ship: ship::Ship,
    pub environment: environment::Environment,
}

impl GameState {
    pub fn tick(&mut self, ctx: &mut GameStateCtx) {
        let mut ship_ctx = ShipContext {
            delta: ctx.delta,
            environment: &self.environment,
            performance: ctx.performance,
        };
        self.ship.tick(&mut ship_ctx);
    }
}
