use colonizr_core::state::environment::Environment;
use colonizr_core::state::ship::module::battery::Battery;
use colonizr_core::state::ship::module::solar_panel::SolarPanel;
use colonizr_core::state::ship::module::ShipModule;
use colonizr_core::state::ship::{Ship, ShipContext};

fn main() {
    let environment = Environment { sun_intensity: 1.0 };

    let battery1 = Battery {
        name: "".to_string(),
        max_health: 100.0,
        current_health: 100.0,
        max_capacity: 1000.0,
        current_capacity: 0.0,
        efficiency: 1.0,
        recharge_rate: 0.01,
        discharge_rate: 0.05,
    };

    let battery2 = Battery {
        name: "".to_string(),
        max_health: 100.0,
        current_health: 100.0,
        max_capacity: 10000.0,
        current_capacity: 0.0,
        efficiency: 1.0,
        recharge_rate: 0.01,
        discharge_rate: 0.05,
    };

    let solar_panel1 = SolarPanel {
        name: "".to_string(),
        max_health: 100.0,
        current_health: 100.0,
        efficiency: 1.0,
        power_production: 200.0,
    };

    let solar_panel2 = SolarPanel {
        name: "".to_string(),
        max_health: 100.0,
        current_health: 100.0,
        efficiency: 1.0,
        power_production: 200.0,
    };

    let modules: Vec<Box<dyn ShipModule>> = vec![
        Box::new(battery1),
        Box::new(battery2),
        Box::new(solar_panel1),
        Box::new(solar_panel2),
    ];
    let mut ship = Ship { modules };

    let mut last_update = web_time::Instant::now();
    loop {
        let now = web_time::Instant::now();
        let delta = now.duration_since(last_update);
        last_update = now;

        let ctx = ShipContext {
            delta: delta.as_secs_f32(),
            environment: &environment,
        };
        ship.tick(&ctx);

        println!("{:#?}", ship);

        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
