use std::time::Instant;

use vivarium_core::{TropicalEnvironment, WorldClock, cloud::CloudDomain};

fn main() {
    const CLOUD_STEPS: usize = 360;
    const HYDROLOGY_MINUTES: usize = 10_000;
    let dimensions = [24, 12, 24];
    let cell_count = dimensions.iter().product::<usize>();

    let mut cloud = CloudDomain::tropical_cumulus(dimensions, [80.0, 100.0, 80.0]);
    for _ in 0..30 {
        cloud.step(10.0, [4.0, 0.0, -2.0]);
    }
    let cloud_started = Instant::now();
    for _ in 0..CLOUD_STEPS {
        cloud.step(10.0, [4.0, 0.0, -2.0]);
    }
    let cloud_elapsed = cloud_started.elapsed();
    let cloud_seconds = cloud_elapsed.as_secs_f64();
    let cloud_updates = CLOUD_STEPS * cell_count;
    let surface_rain_mm: f32 = cloud.surface_precipitation_mm().iter().sum();

    let mut environment = TropicalEnvironment::new();
    let mut clock = WorldClock::new(0x5745_4154_4845_52);
    let hydrology_started = Instant::now();
    for _ in 0..HYDROLOGY_MINUTES {
        environment.advance_minute(&mut clock, 0.65);
    }
    let hydrology_elapsed = hydrology_started.elapsed();
    let hydrology_seconds = hydrology_elapsed.as_secs_f64();
    let total_runoff_mm: f32 = environment.cells.iter().map(|cell| cell.runoff_mm).sum();
    let total_drainage_mm: f32 = environment.cells.iter().map(|cell| cell.drainage_mm).sum();

    println!("{{");
    println!("  \"cloud_solver\": {{");
    println!("    \"grid\": [{}, {}, {}],", dimensions[0], dimensions[1], dimensions[2]);
    println!("    \"steps\": {CLOUD_STEPS},");
    println!("    \"simulated_seconds\": {},", CLOUD_STEPS * 10);
    println!("    \"wall_ms\": {:.3},", cloud_seconds * 1000.0);
    println!("    \"steps_per_second\": {:.3},", CLOUD_STEPS as f64 / cloud_seconds);
    println!(
        "    \"cell_updates_per_second\": {:.3},",
        cloud_updates as f64 / cloud_seconds
    );
    println!("    \"surface_rain_mm\": {:.6}", surface_rain_mm);
    println!("  }},");
    println!("  \"surface_hydrology\": {{");
    println!("    \"cells\": 16,");
    println!("    \"minutes\": {HYDROLOGY_MINUTES},");
    println!("    \"wall_ms\": {:.3},", hydrology_seconds * 1000.0);
    println!(
        "    \"minutes_per_second\": {:.3},",
        HYDROLOGY_MINUTES as f64 / hydrology_seconds
    );
    println!("    \"runoff_mm_sum\": {:.6},", total_runoff_mm);
    println!("    \"deep_drainage_mm_sum\": {:.6}", total_drainage_mm);
    println!("  }}");
    println!("}}");
}
