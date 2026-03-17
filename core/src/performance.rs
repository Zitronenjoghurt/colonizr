use crate::utils::performance_timer::PerformanceTimer;

#[derive(Default)]
pub struct Performance {
    pub game: PerformanceTimer,
    pub ship: PerformanceTimer,
    pub ship_resources: PerformanceTimer,
}
