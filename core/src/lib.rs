mod performance;
pub mod state;
pub mod types;
pub mod utils;

pub struct Game {
    last_tick: web_time::Instant,
    performance: performance::Performance,
    pub state: state::GameState,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            last_tick: web_time::Instant::now(),
            performance: Default::default(),
            state: Default::default(),
        }
    }
}

impl Game {
    pub fn update(&mut self) {
        self.performance.game.start();

        let now = web_time::Instant::now();
        let elapsed = self.last_tick.elapsed();
        let delta = elapsed.as_secs_f32();

        let mut ctx = state::GameStateCtx {
            delta,
            performance: &mut self.performance,
        };
        self.state.tick(&mut ctx);

        self.last_tick = now;

        self.performance.game.stop();
    }

    pub fn performance(&self) -> &performance::Performance {
        &self.performance
    }
}
