//! Engine-independent domain primitives for autonomous Vivarium worlds.
//!
//! This crate deliberately does not depend on Bevy. Domain state and simulation
//! rules remain testable without creating a renderer or opening a window.
use std::time::Duration;

pub mod cloud;

/// Stable application world seed. The renderer, normal runtime and deterministic
/// unattended weather regressions all consume this exact seed.
pub const DEFAULT_WORLD_SEED: u64 = 0x5649_5641_5249_554D;

/// A monotonically increasing authoritative simulation step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimulationTick(u64);

impl SimulationTick {
    /// The initial tick.
    pub const ZERO: Self = Self(0);

    /// Construct a tick from its logical index.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Return the logical tick index.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Advance by one step, saturating rather than wrapping.
    pub fn advance(&mut self) {
        self.0 = self.0.saturating_add(1);
    }
}

/// Authoritative world time advanced only by fixed simulation steps.
///
/// `time_scale` maps one second of fixed-step runtime to the requested number
/// of logical world seconds. Rendering frame time is deliberately not an input.
/// The explicit seed also owns the deterministic random stream used by
/// environmental processes; cloning a clock snapshots that stream exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldClock {
    tick: SimulationTick,
    elapsed_nanos: u64,
    seed: u64,
    random_state: u64,
}

impl WorldClock {
    /// Create a world clock with an explicit, reproducible seed.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { tick: SimulationTick::ZERO, elapsed_nanos: 0, seed, random_state: seed }
    }

    /// Current authoritative simulation step.
    #[must_use]
    pub const fn tick(self) -> SimulationTick {
        self.tick
    }

    /// Explicit world seed used to initialise the deterministic random stream.
    #[must_use]
    pub const fn seed(self) -> u64 {
        self.seed
    }

    /// Elapsed logical world time in whole seconds.
    #[must_use]
    pub const fn elapsed_seconds(self) -> u64 {
        self.elapsed_nanos / 1_000_000_000
    }

    /// Fractional position within a 24-hour logical day, in [0, 1).
    #[must_use]
    pub fn day_fraction(self) -> f64 {
        (self.elapsed_nanos % 86_400_000_000_000) as f64 / 86_400_000_000_000.0
    }

    /// Advance exactly one fixed simulation step.
    ///
    /// A zero time scale pauses logical world time while still recording the
    /// simulation step. Nanosecond accumulation and tick progression saturate
    /// rather than wrapping after pathological runtimes.
    pub fn advance_fixed_step(&mut self, fixed_delta: Duration, time_scale: u32) {
        self.tick.advance();
        let logical_nanos = fixed_delta.as_nanos().saturating_mul(u128::from(time_scale));
        let bounded = logical_nanos.min(u128::from(u64::MAX)) as u64;
        self.elapsed_nanos = self.elapsed_nanos.saturating_add(bounded);
    }

    /// Return the next deterministic 64-bit value from this world's random stream.
    ///
    /// SplitMix64 is used as a compact, reproducible generator for environmental
    /// variation, not for cryptographic purposes.
    pub fn next_random_u64(&mut self) -> u64 {
        self.random_state = self.random_state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.random_state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    /// Return a deterministic value in the half-open interval [0, 1).
    pub fn next_random_f32(&mut self) -> f32 {
        (self.next_random_u64() >> 40) as f32 / 16_777_216.0
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_WORLD_SEED, SimulationTick, TropicalEnvironment, WorldClock};
    use crate::cloud::CloudDomain;
    use std::time::Duration;

    #[test]
    fn coupled_cloud_weather_and_hydrology_remain_finite_through_tropical_day() {
        let mut clock = WorldClock::new(DEFAULT_WORLD_SEED);
        let mut weather = TropicalEnvironment::new();
        let mut clouds = CloudDomain::tropical_cumulus([24, 12, 24], [80.0, 100.0, 80.0]);

        // Four simulated hours exercise the app coupling cadence: one weather
        // minute, six ten-second cloud steps, then cloud fallout into hydrology.
        let mut total_cloud_fallout_mm = 0.0_f32;
        for minute in 1..=240 {
            let solar_fraction = (((minute % 1_440) + 720) % 1_440) as f32 / 1_440.0;
            weather.advance_minute(&mut clock, solar_fraction);
            for _ in 0..6 {
                clouds.step_with_wind_field(10.0, |x, z| {
                    let [wind_x, wind_z] = weather.wind_at(x, z);
                    [wind_x * 4.0, 0.0, wind_z * 4.0]
                });
            }

            let [nx, _, nz] = clouds.dimensions();
            let columns = clouds.take_surface_precipitation_mm();
            total_cloud_fallout_mm += columns.iter().sum::<f32>();
            let mut fallout = [0.0_f32; 16];
            let mut counts = [0_u32; 16];
            for z in 0..nz {
                for x in 0..nx {
                    let target = (z * 4 / nz) * 4 + (x * 4 / nx);
                    fallout[target] += columns[z * nx + x];
                    counts[target] += 1;
                }
            }
            for index in 0..16 {
                if counts[index] > 0 {
                    fallout[index] /= counts[index] as f32;
                }
            }
            weather.apply_cloud_fallout_mm(fallout);

            assert!(
                clouds.cells().iter().all(|cell| {
                    cell.temperature_c.is_finite()
                        && cell.vapour_g_kg.is_finite()
                        && cell.liquid_g_kg.is_finite()
                        && cell.velocity_m_s.iter().all(|v| v.is_finite())
                        && cell.falling_precipitation_mm.is_finite()
                        && cell.falling_precipitation_mm >= 0.0
                }),
                "cloud state became invalid at simulated minute {minute}"
            );
            assert!(
                weather.cells.iter().all(|cell| {
                    cell.soil_moisture.is_finite()
                        && (0.0..=1.0).contains(&cell.soil_moisture)
                        && cell.surface_water_mm.is_finite()
                        && cell.runoff_mm.is_finite()
                }),
                "hydrology state became invalid at simulated minute {minute}"
            );
        }

        assert_eq!(weather.elapsed_minutes(), 240);
        assert!((clouds.elapsed_seconds() - 14_400.0).abs() < 0.001);
        assert!(
            total_cloud_fallout_mm > 0.0,
            "cloud precipitation must reach the surface during the integrated sequence"
        );
    }

    #[test]
    fn tick_advances_monotonically_and_does_not_wrap() {
        let mut tick = SimulationTick::ZERO;
        tick.advance();
        tick.advance();
        assert_eq!(tick.value(), 2);

        let mut maximum = SimulationTick::new(u64::MAX);
        maximum.advance();
        assert_eq!(maximum.value(), u64::MAX);
    }

    #[test]
    fn world_time_advances_from_fixed_steps_not_render_deltas() {
        let mut clock = WorldClock::new(7);
        for _ in 0..64 {
            clock.advance_fixed_step(Duration::from_micros(15_625), 60);
        }
        assert_eq!(clock.tick().value(), 64);
        assert_eq!(clock.elapsed_seconds(), 60);
        assert!((clock.day_fraction() - 60.0 / 86_400.0).abs() < 1e-12);
    }

    #[test]
    fn zero_time_scale_pauses_world_time_but_not_step_accounting() {
        let mut clock = WorldClock::new(1);
        clock.advance_fixed_step(Duration::from_secs(10), 0);
        assert_eq!(clock.tick().value(), 1);
        assert_eq!(clock.elapsed_seconds(), 0);
    }

    #[test]
    fn equal_seeds_and_step_sequences_reproduce_random_streams() {
        let mut first = WorldClock::new(0xA11C_E5EED);
        let mut second = WorldClock::new(0xA11C_E5EED);
        for _ in 0..100 {
            first.advance_fixed_step(Duration::from_millis(250), 60);
            second.advance_fixed_step(Duration::from_millis(250), 60);
            assert_eq!(first.next_random_u64(), second.next_random_u64());
        }
        assert_eq!(first, second);
    }

    #[test]
    fn different_seeds_produce_distinct_streams() {
        let mut first = WorldClock::new(1);
        let mut second = WorldClock::new(2);
        assert_ne!(first.next_random_u64(), second.next_random_u64());
    }

    #[test]
    fn random_float_is_bounded() {
        let mut clock = WorldClock::new(42);
        for _ in 0..10_000 {
            let value = clock.next_random_f32();
            assert!((0.0..1.0).contains(&value));
        }
    }
}

/// Coarse tropical weather regime used to describe the broad atmospheric state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherRegime {
    Fair,
    TradeWind,
    Unsettled,
    Wet,
    DrySpell,
}

/// One low-resolution hydrological cell. Water fluxes and cumulative totals use millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HydrologyCell {
    /// Volumetric soil-water storage as a fraction of a 150 mm reference capacity.
    pub soil_moisture: f32,
    /// Water held at the surface, in millimetres.
    pub surface_water_mm: f32,
    /// Cumulative runoff, in millimetres.
    pub runoff_mm: f32,
    /// Cumulative rainfall input, in millimetres.
    pub rainfall_mm: f32,
    /// Cumulative soil and surface evaporation, in millimetres.
    pub evaporation_mm: f32,
    /// Cumulative deep drainage/percolation from the reference soil layer, in millimetres.
    pub drainage_mm: f32,
}
impl Default for HydrologyCell {
    fn default() -> Self {
        Self {
            soil_moisture: 0.34,
            surface_water_mm: 0.0,
            runoff_mm: 0.0,
            rainfall_mm: 0.0,
            evaporation_mm: 0.0,
            drainage_mm: 0.0,
        }
    }
}

/// Engine-independent tropical weather and first-order island hydrology.
///
/// A call to advance_minute represents one logical world minute. The bounded
/// 4×4 field gives local showers and persistent soil/runoff consequences
/// without a volumetric atmosphere or general-purpose fluid solver.
#[derive(Debug, Clone, PartialEq)]
pub struct TropicalEnvironment {
    pub regime: WeatherRegime,
    pub air_temperature_c: f32,
    pub humidity: f32,
    pub cloud_cover: f32,
    pub wind_x: f32,
    pub wind_z: f32,
    pub rain_rate_mm_per_hour: f32,
    pub shower_x: f32,
    pub shower_z: f32,
    pub cells: [HydrologyCell; 16],
    /// Surface fallout delivered by the cloud solver during the current logical minute.
    cloud_fallout_mm_per_minute: [f32; 16],
    elapsed_minutes: u64,
}
impl TropicalEnvironment {
    #[must_use]
    pub fn new() -> Self {
        Self {
            regime: WeatherRegime::Fair,
            // Warm, humid tropical boundary air gives the world a natural
            // convective cycle without starting in an artificial storm state.
            air_temperature_c: 29.0,
            humidity: 0.88,
            cloud_cover: 0.38,
            wind_x: 0.55,
            wind_z: 0.12,
            rain_rate_mm_per_hour: 0.0,
            shower_x: 0.5,
            shower_z: 0.5,
            cells: [HydrologyCell::default(); 16],
            cloud_fallout_mm_per_minute: [0.0; 16],
            elapsed_minutes: 0,
        }
    }

    /// Advance the environmental model by one logical minute.
    pub fn advance_minute(&mut self, clock: &mut WorldClock, solar_fraction: f32) {
        self.cloud_fallout_mm_per_minute = [0.0; 16];
        self.elapsed_minutes = self.elapsed_minutes.saturating_add(1);
        let solar = (solar_fraction.clamp(0.0, 1.0) * std::f32::consts::TAU
            - std::f32::consts::FRAC_PI_2)
            .sin()
            .max(0.0);
        let heating = (solar * (1.0 - self.cloud_cover * 0.72) - 0.20) * 0.012;
        self.air_temperature_c = (self.air_temperature_c + heating).clamp(19.0, 34.0);
        // Wind increases evaporation from exposed, partly cloud-free air.
        // Keeping this coupled to the shared wind state lets the boundary layer
        // replenish after rain rather than remaining permanently saturated.
        let wind_drying =
            self.wind_x.hypot(self.wind_z).clamp(0.0, 1.0) * (1.0 - self.cloud_cover) * 0.00025;
        let evaporation = solar * (1.0 - self.cloud_cover) * 0.0007 + wind_drying;
        // Sustained convective rainfall ventilates the near-surface boundary layer
        // through rain-cooled downdrafts and outflow. Without this exchange the
        // seeded daily cycle can remain humid and overcast indefinitely after its
        // first storm, preventing the model from returning to fair conditions.
        let convective_outflow_drying = self.rain_rate_mm_per_hour * 0.000020;
        self.humidity =
            (self.humidity + evaporation - convective_outflow_drying).clamp(0.38, 0.99);

        // The prevailing breeze follows a diurnal envelope: a modest nocturnal
        // background flow strengthens into daytime trade winds as solar heating
        // deepens the island-scale circulation. This gives Fair and TradeWind
        // distinct physical intervals instead of making the classifier infer
        // both regimes from a nearly constant wind vector.
        let gust = (clock.next_random_f32() - 0.5) * 0.035;
        let prevailing_wind_target = 0.32 + solar * 0.24;
        self.wind_x =
            (self.wind_x + gust + (prevailing_wind_target - self.wind_x) * 0.006).clamp(-1.0, 1.0);
        self.wind_z = (self.wind_z + (clock.next_random_f32() - 0.5) * 0.025 - self.wind_z * 0.025)
            .clamp(-1.0, 1.0);

        // Tropical convection responds to warm, moisture-laden boundary air.
        // Gusts suppress broad cloud cover, while an established rain core feeds
        // an anvil-like cloud response. This permits localised showers to develop
        // into a thunderstorm and later decay without forcing a preset.
        let instability = ((self.air_temperature_c - 23.5) / 8.5).clamp(0.0, 1.0)
            * ((self.humidity - 0.55) / 0.40).clamp(0.0, 1.0);
        let wind_speed = self.wind_x.hypot(self.wind_z).clamp(0.0, 1.0);
        let storm_anvil =
            if self.rain_rate_mm_per_hour > 12.0 && instability > 0.45 { 0.22 } else { 0.0 };
        let cloud_target = (0.16 + instability * 0.84 - wind_speed * 0.12
            + storm_anvil
            + (clock.next_random_f32() - 0.5) * 0.08)
            .clamp(0.05, 1.0);
        self.cloud_cover += (cloud_target - self.cloud_cover) * 0.035;

        if self.rain_rate_mm_per_hour < 0.15
            && instability > 0.30
            && clock.next_random_f32() < 0.018
        {
            self.shower_x = clock.next_random_f32();
            self.shower_z = clock.next_random_f32();
        }
        self.shower_x = (self.shower_x + self.wind_x * 0.003).rem_euclid(1.0);
        self.shower_z = (self.shower_z + self.wind_z * 0.003).rem_euclid(1.0);
        let rain_target = if instability > 0.48 && self.cloud_cover > 0.55 {
            4.0 + instability * 26.0
        // A marginal cloud deck must not sustain drizzle indefinitely. This
        // slightly higher threshold lets a thinning post-convective cloud field
        // shut off new rainfall and complete a genuine clearing interval.
        } else if instability > 0.30 && self.cloud_cover > 0.44 {
            1.2 + instability * 5.0
        } else {
            0.0
        };
        self.rain_rate_mm_per_hour += (rain_target - self.rain_rate_mm_per_hour) * 0.06;

        self.regime = if self.rain_rate_mm_per_hour > 8.0 {
            WeatherRegime::Wet
        } else if self.humidity < 0.48 && self.cloud_cover < 0.35 {
            WeatherRegime::DrySpell
        } else if self.cloud_cover > 0.42 {
            // Keep marginal cloud decks in the unsettled regime.
            WeatherRegime::Unsettled
        } else if self.wind_x.hypot(self.wind_z) > 0.45 {
            // The cloud boundary above excludes unsettled decks; a sustained
            // prevailing breeze can therefore identify trade wind during a
            // partially cleared interval without stealing marginal cloud regimes.
            WeatherRegime::TradeWind
        } else {
            WeatherRegime::Fair
        };

        for (index, cell) in self.cells.iter_mut().enumerate() {
            let x = (index % 4) as f32 / 3.0;
            let z = (index / 4) as f32 / 3.0;
            let dx = (x - self.shower_x) * 1.15;
            let dz = (z - self.shower_z) * 1.15;
            let footprint = (-(dx * dx + dz * dz) * 3.2).exp();
            let rainfall_mm = self.rain_rate_mm_per_hour * footprint / 60.0;
            cell.rainfall_mm += rainfall_mm;

            // Soil moisture is a fraction of a 150 mm reference storage depth.
            // Infiltration is therefore calculated in millimetres first, then
            // converted to a storage fraction. The 0.20 mm/min cap is a bounded
            // first-order infiltration capacity, not a universal soil constant.
            const SOIL_CAPACITY_MM: f32 = 150.0;
            const INFILTRATION_CAP_MM_PER_MIN: f32 = 0.20;
            const DRAINAGE_MM_PER_MIN_AT_SATURATION: f32 = 0.015;
            let soil_storage_before = cell.soil_moisture * SOIL_CAPACITY_MM;
            let infiltration = rainfall_mm
                .min(INFILTRATION_CAP_MM_PER_MIN)
                .min((SOIL_CAPACITY_MM - soil_storage_before).max(0.0));
            let soil_storage_wet = soil_storage_before + infiltration;
            let soil_evaporation =
                soil_storage_wet.min((0.01 + solar * 0.04) * (1.0 - self.humidity * 0.45));
            let soil_storage_after_evaporation = soil_storage_wet - soil_evaporation;
            let soil_saturation =
                (soil_storage_after_evaporation / SOIL_CAPACITY_MM).clamp(0.0, 1.0);
            let drainage = soil_storage_after_evaporation
                .min(DRAINAGE_MM_PER_MIN_AT_SATURATION * soil_saturation.powi(3));
            cell.soil_moisture =
                ((soil_storage_after_evaporation - drainage) / SOIL_CAPACITY_MM).clamp(0.0, 1.0);
            cell.drainage_mm += drainage;

            let excess = (rainfall_mm - infiltration).max(0.0);
            let surface_before_evaporation = cell.surface_water_mm + excess;
            let surface_evaporation = surface_before_evaporation.min(0.0015);
            let surface_after_evaporation = surface_before_evaporation - surface_evaporation;
            let runoff = (surface_after_evaporation * 0.035).min(surface_after_evaporation);
            cell.surface_water_mm = surface_after_evaporation - runoff;
            cell.runoff_mm += runoff;
            cell.evaporation_mm += soil_evaporation + surface_evaporation;
        }
    }

    /// Apply one minute of cloud-solver surface fallout to the 4×4 hydrology grid.
    /// Input values are per-cell millimetres accumulated during the preceding minute.
    pub fn apply_cloud_fallout_mm(&mut self, fallout_mm: [f32; 16]) {
        self.cloud_fallout_mm_per_minute = fallout_mm.map(|amount| amount.max(0.0));
        const SOIL_CAPACITY_MM: f32 = 150.0;
        const INFILTRATION_CAP_MM_PER_MIN: f32 = 0.20;

        for (cell, rainfall_mm) in self.cells.iter_mut().zip(self.cloud_fallout_mm_per_minute) {
            cell.rainfall_mm += rainfall_mm;
            let soil_storage_before = cell.soil_moisture * SOIL_CAPACITY_MM;
            let infiltration = rainfall_mm
                .min(INFILTRATION_CAP_MM_PER_MIN)
                .min((SOIL_CAPACITY_MM - soil_storage_before).max(0.0));
            cell.soil_moisture =
                ((soil_storage_before + infiltration) / SOIL_CAPACITY_MM).clamp(0.0, 1.0);

            let excess = (rainfall_mm - infiltration).max(0.0);
            let surface_before_runoff = cell.surface_water_mm + excess;
            let runoff = (surface_before_runoff * 0.035).min(surface_before_runoff);
            cell.surface_water_mm = surface_before_runoff - runoff;
            cell.runoff_mm += runoff;
        }
    }

    /// Highest cloud-fallout rate delivered during the current logical minute.
    #[must_use]
    pub fn max_cloud_fallout_rate_mm_per_hour(&self) -> f32 {
        self.cloud_fallout_mm_per_minute.iter().copied().fold(0.0, f32::max) * 60.0
    }

    /// Sample the shared wind field at normalised island coordinates [0,1]².
    ///
    /// The prevailing vector already contains the seeded, bounded gust progression.
    /// Local exposure is lower in the island interior and rises towards the coast;
    /// the upwind side receives slightly greater exposure than the sheltered lee.
    /// A smooth, bounded local gust modulation avoids discontinuous cell boundaries.
    #[must_use]
    pub fn wind_at(&self, x: f32, z: f32) -> [f32; 2] {
        let x = x.clamp(0.0, 1.0);
        let z = z.clamp(0.0, 1.0);
        let edge_exposure = (2.0 * (x - 0.5).abs()).max(2.0 * (z - 0.5).abs()).clamp(0.0, 1.0);
        let speed = self.wind_x.hypot(self.wind_z);
        let directional_exposure = if speed > 1.0e-6 {
            let upwind_projection =
                ((0.5 - x) * (self.wind_x / speed) + (0.5 - z) * (self.wind_z / speed)) * 2.0;
            0.92 + 0.08 * ((upwind_projection + 1.0) * 0.5).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let shelter = (0.58 + 0.42 * edge_exposure) * directional_exposure;
        let minute_phase = (self.elapsed_minutes % 256) as f32 * std::f32::consts::TAU / 256.0;
        let local_phase = x * 12.7 + z * 9.2 + minute_phase;
        let local_gust = 1.0 + local_phase.sin() * 0.04;
        let scale = shelter * local_gust;
        [self.wind_x * scale, self.wind_z * scale]
    }

    /// Sample local rainfall at normalised island coordinates [0,1]².
    #[must_use]
    pub fn rainfall_at(&self, x: f32, z: f32) -> f32 {
        let x_index = (x.clamp(0.0, 1.0) * 3.0).round() as usize;
        let z_index = (z.clamp(0.0, 1.0) * 3.0).round() as usize;
        let fallout = self.cloud_fallout_mm_per_minute[z_index * 4 + x_index] * 60.0;
        let dx = (x.clamp(0.0, 1.0) - self.shower_x) * 1.15;
        let dz = (z.clamp(0.0, 1.0) - self.shower_z) * 1.15;
        self.rain_rate_mm_per_hour * (-(dx * dx + dz * dz) * 3.2).exp() + fallout
    }
    #[must_use]
    pub fn total_runoff_mm(&self) -> f32 {
        self.cells.iter().map(|c| c.runoff_mm).sum()
    }
    #[must_use]
    pub const fn elapsed_minutes(&self) -> u64 {
        self.elapsed_minutes
    }
}
impl Default for TropicalEnvironment {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod environment_tests {
    use super::{
        AtmosphericEffects, DEFAULT_WORLD_SEED, TropicalEnvironment, WeatherRegime, WorldClock,
    };

    #[test]
    fn soil_drainage_is_greater_at_higher_saturation() {
        let mut weather = TropicalEnvironment::new();
        weather.cloud_cover = 0.0;
        weather.humidity = 0.25;
        weather.rain_rate_mm_per_hour = 0.0;
        weather.cells[0].soil_moisture = 0.20;
        weather.cells[1].soil_moisture = 0.90;
        let mut clock = WorldClock::new(0x4452_4149);

        for _ in 0..60 {
            weather.advance_minute(&mut clock, 0.0);
        }

        assert!(weather.cells[1].drainage_mm > weather.cells[0].drainage_mm);
        assert!(weather.cells[1].drainage_mm > 0.1);
    }

    #[test]
    fn local_wind_is_sheltered_interior_and_more_exposed_at_coast() {
        let mut weather = TropicalEnvironment::new();
        weather.wind_x = 0.8;
        weather.wind_z = 0.0;
        let interior = weather.wind_at(0.5, 0.5);
        let coast = weather.wind_at(1.0, 0.5);
        let interior_speed = interior[0].hypot(interior[1]);
        let coast_speed = coast[0].hypot(coast[1]);

        let upwind = weather.wind_at(0.0, 0.5);
        let upwind_speed = upwind[0].hypot(upwind[1]);
        let lee = weather.wind_at(1.0, 0.5);
        let lee_speed = lee[0].hypot(lee[1]);

        assert!(interior_speed < coast_speed);
        assert!(upwind_speed > lee_speed);
        assert!(coast_speed <= 0.84);
        assert!(interior_speed >= 0.0);
    }

    #[test]
    fn local_wind_sampling_is_bounded_clamped_and_deterministic() {
        let mut weather = TropicalEnvironment::new();
        weather.wind_x = 0.7;
        weather.wind_z = -0.3;
        let first = weather.wind_at(0.25, 0.75);
        let repeated = weather.wind_at(0.25, 0.75);
        let clamped = weather.wind_at(-2.0, 3.0);

        assert_eq!(first, repeated);
        assert_eq!(clamped, weather.wind_at(0.0, 1.0));
        assert!(first[0].is_finite() && first[1].is_finite());
        assert!(first[0].hypot(first[1]) <= weather.wind_x.hypot(weather.wind_z) * 1.04);
    }

    #[test]
    fn cloud_fallout_wets_only_the_receiving_surface_tiles() {
        let mut weather = TropicalEnvironment::new();
        let mut rainfall = [0.0; 16];
        rainfall[0] = 1.0;
        weather.apply_cloud_fallout_mm(rainfall);

        assert!(weather.cells[0].soil_moisture > 0.34);
        assert_eq!(weather.cells[15].soil_moisture, 0.34);
        assert!(weather.cells[0].rainfall_mm > weather.cells[15].rainfall_mm);
    }

    #[test]
    fn cloud_fallout_enters_surface_hydrology_and_local_rain_sampling() {
        let mut weather = TropicalEnvironment::new();
        let initial_soil: [f32; 16] =
            std::array::from_fn(|index| weather.cells[index].soil_moisture);
        weather.apply_cloud_fallout_mm([0.4; 16]);

        assert!((weather.max_cloud_fallout_rate_mm_per_hour() - 24.0).abs() < 0.0001);
        assert!(weather.rainfall_at(0.0, 0.0) > 20.0);
        for (index, cell) in weather.cells.iter().enumerate() {
            let soil_change = (cell.soil_moisture - initial_soil[index]) * 150.0;
            let accounted = soil_change + cell.surface_water_mm + cell.runoff_mm;
            assert!((cell.rainfall_mm - accounted).abs() < 0.002);
        }
    }

    #[test]
    fn seeded_weather_histories_are_reproducible() {
        let (mut ca, mut cb) = (WorldClock::new(0x5649_5641), WorldClock::new(0x5649_5641));
        let (mut a, mut b) = (TropicalEnvironment::new(), TropicalEnvironment::new());
        for minute in 0..2_000 {
            let solar = (minute as f32 / 720.0).fract();
            a.advance_minute(&mut ca, solar);
            b.advance_minute(&mut cb, solar);
        }
        assert_eq!(a, b);
        assert_eq!(ca, cb);
    }

    #[test]
    fn weather_and_hydrology_remain_bounded_over_long_histories() {
        let mut clock = WorldClock::new(42);
        let mut weather = TropicalEnvironment::new();
        for minute in 0..20_000 {
            weather.advance_minute(&mut clock, (minute as f32 / 720.0).fract());
            assert!((19.0..=34.0).contains(&weather.air_temperature_c));
            assert!((0.38..=0.99).contains(&weather.humidity));
            assert!((0.0..=1.0).contains(&weather.cloud_cover));
            assert!((0.0..=30.0).contains(&weather.rain_rate_mm_per_hour));
            assert!(weather.cells.iter().all(|c| c.soil_moisture.is_finite()
                && (0.0..=1.0).contains(&c.soil_moisture)
                && c.surface_water_mm.is_finite()
                && c.surface_water_mm >= 0.0
                && c.runoff_mm.is_finite()
                && c.runoff_mm >= 0.0));
        }
    }

    #[test]
    fn rainfall_is_localised_and_hydrological_consequences_persist() {
        let mut clock = WorldClock::new(7);
        let mut weather = TropicalEnvironment::new();
        weather.rain_rate_mm_per_hour = 24.0;
        weather.shower_x = 0.0;
        weather.shower_z = 0.0;
        assert!(weather.rainfall_at(0.0, 0.0) > weather.rainfall_at(1.0, 1.0));
        for _ in 0..60 {
            weather.advance_minute(&mut clock, 0.55);
        }
        let wet = weather.cells[0].soil_moisture;
        let runoff = weather.total_runoff_mm();

        // Isolate post-storm drainage from a new convective cycle.
        weather.air_temperature_c = 19.0;
        weather.humidity = 0.38;
        weather.cloud_cover = 0.05;
        weather.wind_x = 0.1;
        weather.wind_z = 0.1;
        weather.rain_rate_mm_per_hour = 0.0;
        for _ in 0..120 {
            weather.advance_minute(&mut clock, 0.7);
        }
        let recovered = weather.cells[0].soil_moisture;
        assert!(runoff > 0.0, "intense local rain must exceed infiltration and create runoff");
        assert!(wet > 0.34, "the shower must increase soil moisture beneath its footprint");
        assert!(recovered < wet, "soil moisture must decline gradually after rain stops");
        assert!(weather.cells.iter().any(|c| c.runoff_mm > 0.0));
    }

    #[test]
    fn hydrology_water_budget_closes_for_each_cell() {
        let mut clock = WorldClock::new(0x5741_5445);
        let mut weather = TropicalEnvironment::new();
        weather.air_temperature_c = 34.0;
        weather.humidity = 0.99;
        weather.cloud_cover = 0.95;
        weather.rain_rate_mm_per_hour = 30.0;
        weather.shower_x = 0.0;
        weather.shower_z = 0.0;
        for cell in &mut weather.cells {
            cell.soil_moisture = 0.995;
        }

        for _ in 0..180 {
            weather.advance_minute(&mut clock, 0.65);
        }

        const SOIL_CAPACITY_MM: f32 = 150.0;
        for cell in &weather.cells {
            let soil_storage_change = (cell.soil_moisture - 0.995) * SOIL_CAPACITY_MM;
            let accounted = soil_storage_change
                + cell.surface_water_mm
                + cell.runoff_mm
                + cell.evaporation_mm
                + cell.drainage_mm;
            let residual = cell.rainfall_mm - accounted;
            assert!(
                residual.abs() < 0.002,
                "water budget residual {residual} mm; input {} mm",
                cell.rainfall_mm
            );
        }
    }

    #[test]
    fn moving_shower_advects_its_rainfall_peak_with_the_wind() {
        let mut clock = WorldClock::new(73);
        let mut weather = TropicalEnvironment::new();
        weather.air_temperature_c = 34.0;
        weather.humidity = 0.99;
        weather.cloud_cover = 0.9;
        weather.wind_x = 0.9;
        weather.wind_z = 0.0;
        weather.rain_rate_mm_per_hour = 24.0;
        weather.shower_x = 0.20;
        weather.shower_z = 0.50;

        let initial_x = weather.shower_x;
        for _ in 0..30 {
            weather.advance_minute(&mut clock, 0.55);
        }

        assert!(
            weather.shower_x > initial_x + 0.04,
            "the shower centre must advect downwind: {initial_x} -> {}",
            weather.shower_x
        );
        assert!(
            weather.rainfall_at(weather.shower_x, weather.shower_z)
                > weather.rainfall_at(initial_x, 0.50),
            "the rainfall maximum must move with the shower centre"
        );
    }

    #[test]
    fn local_rainfall_field_is_finite_and_bounded() {
        let mut clock = WorldClock::new(99);
        let mut weather = TropicalEnvironment::new();
        for minute in 0..4_000 {
            weather.advance_minute(&mut clock, (minute as f32 / 720.0).fract());
        }
        for z in 0..=10 {
            for x in 0..=10 {
                let rain = weather.rainfall_at(x as f32 / 10.0, z as f32 / 10.0);
                assert!(rain.is_finite() && (0.0..=30.0).contains(&rain));
            }
        }
        assert_eq!(weather.elapsed_minutes(), 4_000);
    }
    #[test]
    fn prevailing_wind_tracks_the_diurnal_trade_wind_cycle() {
        let mut clock = WorldClock::new(DEFAULT_WORLD_SEED);
        let mut weather = TropicalEnvironment::new();
        let mut minimum_speed = f32::MAX;
        let mut maximum_speed = 0.0_f32;

        for minute in 1..=1_440 {
            let solar_fraction = (((minute % 1_440) + 720) % 1_440) as f32 / 1_440.0;
            weather.advance_minute(&mut clock, solar_fraction);
            let speed = weather.wind_x.hypot(weather.wind_z);
            minimum_speed = minimum_speed.min(speed);
            maximum_speed = maximum_speed.max(speed);
        }

        assert!(
            minimum_speed < 0.45,
            "night-time breeze should permit fair conditions: {minimum_speed}"
        );
        assert!(
            maximum_speed > 0.50,
            "daytime circulation should develop trade winds: {maximum_speed}"
        );
    }

    #[test]
    fn unforced_tropical_cycle_develops_cloud_cover_within_the_first_hour() {
        let mut clock = WorldClock::new(0x5649_5641_5249_554D);
        let mut weather = TropicalEnvironment::new();
        let mut first_cloud = None;

        for minute in 1..=60 {
            let solar_fraction = (((minute % 1_440) + 720) % 1_440) as f32 / 1_440.0;
            weather.advance_minute(&mut clock, solar_fraction);
            if first_cloud.is_none() && weather.cloud_cover > 0.48 {
                first_cloud = Some(minute);
            }
        }

        let cloud_minute = first_cloud.expect("natural convection must develop cloud cover");
        assert!(cloud_minute < 60, "cloud cover should develop within the first simulated hour");
        assert!(weather.cloud_cover > 0.48);
    }

    #[test]
    fn unforced_tropical_day_replays_fair_wet_trade_wind_and_natural_thunderstorms() {
        #[derive(Debug, PartialEq)]
        struct DailyReplay {
            weather: TropicalEnvironment,
            effects: AtmosphericEffects,
            clock: WorldClock,
            regimes_seen: [bool; 4],
            fair_after_wet: bool,
            storm_minutes: usize,
            audible_intervals: usize,
            maximum_cloud_cover: f32,
            maximum_rain_rate: f32,
        }

        fn replay(seed: u64) -> DailyReplay {
            let mut clock = WorldClock::new(seed);
            let mut weather = TropicalEnvironment::new();
            let mut effects = AtmosphericEffects::default();
            let mut regimes_seen = [false; 4];
            let mut wet_seen = false;
            let mut fair_after_wet = false;
            let mut storm_minutes = 0;
            let mut audible_intervals = 0;
            let mut was_audible = false;
            let mut maximum_cloud_cover = 0.0_f32;
            let mut maximum_rain_rate = 0.0_f32;

            // Start from the model's ordinary initial state. No weather field,
            // wind, shower centre, rain rate or cloud cover is manually changed.
            // One world minute is followed by the same 60 electrical seconds
            // used by the application schedule, sharing the one seeded RNG.
            for minute in 1..=1_440 {
                let solar_fraction = (((minute % 1_440) + 720) % 1_440) as f32 / 1_440.0;
                weather.advance_minute(&mut clock, solar_fraction);

                match weather.regime {
                    WeatherRegime::Fair => {
                        regimes_seen[0] = true;
                        fair_after_wet |= wet_seen;
                    }
                    WeatherRegime::TradeWind => regimes_seen[1] = true,
                    WeatherRegime::Unsettled => regimes_seen[2] = true,
                    WeatherRegime::Wet => {
                        regimes_seen[3] = true;
                        wet_seen = true;
                    }
                    WeatherRegime::DrySpell => {}
                }
                if weather.rain_rate_mm_per_hour > 12.0 && weather.cloud_cover > 0.72 {
                    storm_minutes += 1;
                }
                maximum_cloud_cover = maximum_cloud_cover.max(weather.cloud_cover);
                maximum_rain_rate = maximum_rain_rate.max(weather.rain_rate_mm_per_hour);

                for _ in 0..60 {
                    effects.advance_second(&weather, &mut clock, solar_fraction, [0.5, 0.5]);
                    let audible = effects.thunder_audible();
                    if audible && !was_audible {
                        audible_intervals += 1;
                    }
                    was_audible = audible;
                }
            }

            DailyReplay {
                weather,
                effects,
                clock,
                regimes_seen,
                fair_after_wet,
                storm_minutes,
                audible_intervals,
                maximum_cloud_cover,
                maximum_rain_rate,
            }
        }

        let first = replay(DEFAULT_WORLD_SEED);
        let second = replay(DEFAULT_WORLD_SEED);
        assert_eq!(first, second, "the unattended natural day must replay identically");
        assert!(
            first.regimes_seen.iter().all(|seen| *seen),
            "the unforced day must include fair, trade-wind, unsettled and wet regimes: {:?}",
            first.regimes_seen
        );
        assert!(
            first.fair_after_wet,
            "the production-seed day must return to fair conditions after its wet period"
        );
        assert!(
            first.maximum_cloud_cover > 0.72,
            "natural convection never formed a thunderstorm cloud shield: {}",
            first.maximum_cloud_cover
        );
        assert!(
            first.maximum_rain_rate > 12.0,
            "natural convection never developed heavy rain: {} mm/h",
            first.maximum_rain_rate
        );
        assert!(
            first.storm_minutes > 0,
            "natural conditions never satisfied the thunderstorm trigger"
        );
        assert!(first.effects.strike_count > 0, "the unforced storm did not generate lightning");
        assert!(
            first.audible_intervals > 0,
            "natural lightning did not produce delayed audible-thunder intervals"
        );
        assert!(
            first.weather.cells.iter().map(|cell| cell.rainfall_mm).sum::<f32>() > 5.0,
            "the natural weather cycle did not leave measurable rainfall"
        );
        assert!(
            first.weather.total_runoff_mm() > 0.0,
            "the natural weather cycle did not produce surface runoff"
        );
    }

    #[test]
    fn unattended_tropical_weather_lifecycle_is_reproducible_and_leaves_persistent_aftermath() {
        fn replay(
            seed: u64,
        ) -> (
            Vec<WeatherRegime>,
            TropicalEnvironment,
            AtmosphericEffects,
            WorldClock,
            usize,
            f32,
            f32,
        ) {
            let mut clock = WorldClock::new(seed);
            let mut weather = TropicalEnvironment::new();
            let mut stages = Vec::with_capacity(5);

            // Calm dry spell.
            weather.air_temperature_c = 19.0;
            weather.humidity = 0.40;
            weather.cloud_cover = 0.08;
            weather.wind_x = 0.1;
            weather.wind_z = 0.1;
            weather.rain_rate_mm_per_hour = 0.0;
            for _ in 0..20 {
                weather.advance_minute(&mut clock, 0.65);
            }
            assert_eq!(weather.regime, WeatherRegime::DrySpell);
            stages.push(weather.regime);

            // Established trade wind.
            weather.air_temperature_c = 27.0;
            weather.humidity = 0.68;
            weather.cloud_cover = 0.1;
            weather.wind_x = 0.9;
            weather.wind_z = 0.3;
            weather.rain_rate_mm_per_hour = 0.0;
            weather.advance_minute(&mut clock, 0.55);
            assert_eq!(weather.regime, WeatherRegime::TradeWind);
            stages.push(weather.regime);

            // Moist convection builds an overcast sky, then develops into a shower.
            weather.air_temperature_c = 34.0;
            weather.humidity = 0.99;
            weather.cloud_cover = 0.94;
            weather.wind_x = 0.1;
            weather.wind_z = 0.02;
            weather.rain_rate_mm_per_hour = 0.0;
            weather.shower_x = 0.5;
            weather.shower_z = 0.5;
            weather.advance_minute(&mut clock, 0.6);
            assert_eq!(weather.regime, WeatherRegime::Unsettled);
            assert!(weather.cloud_cover > 0.9, "overcast stage must retain extensive cloud");
            stages.push(weather.regime);

            for _ in 0..3 {
                weather.advance_minute(&mut clock, 0.6);
            }
            assert_eq!(weather.regime, WeatherRegime::Unsettled);
            assert!(
                (5.0..8.0).contains(&weather.rain_rate_mm_per_hour),
                "shower rate was {} mm/h",
                weather.rain_rate_mm_per_hour
            );
            stages.push(weather.regime);

            // Sustained heavy rain wets the island and generates runoff.
            for _ in 0..20 {
                weather.advance_minute(&mut clock, 0.6);
            }
            assert_eq!(weather.regime, WeatherRegime::Wet);
            assert!(weather.rain_rate_mm_per_hour > 15.0);
            assert!(weather.total_runoff_mm() > 0.5);
            let wet_soil_total = weather.cells.iter().map(|cell| cell.soil_moisture).sum::<f32>();
            assert!(wet_soil_total > 16.0 * 0.34);
            assert!(weather.cells.iter().map(|cell| cell.rainfall_mm).sum::<f32>() > 10.0);
            stages.push(weather.regime);

            // Hold the storm conditions and advance the electrical lifecycle unattended.
            let mut effects = AtmosphericEffects::default();
            let mut was_audible = false;
            let mut audible_intervals = 0;
            for _ in 0..1_200 {
                effects.advance_second(&weather, &mut clock, 0.6, [0.5, 0.5]);
                let audible = effects.thunder_audible();
                if audible && !was_audible {
                    audible_intervals += 1;
                }
                was_audible = audible;
            }
            assert!(effects.strike_count > 0, "storm must generate seeded lightning");
            assert!(
                audible_intervals > 0,
                "at least one lightning event must produce audible thunder"
            );

            // Let the rain decay naturally. The runoff and wet soil remain after
            // the visible storm has passed, then soil moisture begins to recede.
            weather.air_temperature_c = 19.0;
            weather.humidity = 0.38;
            weather.cloud_cover = 0.1;
            weather.wind_x = 0.1;
            weather.wind_z = 0.1;
            for _ in 0..60 {
                weather.advance_minute(&mut clock, 0.0);
            }
            let soil_after_first_hour =
                weather.cells.iter().map(|cell| cell.soil_moisture).sum::<f32>();
            for _ in 0..120 {
                weather.advance_minute(&mut clock, 0.0);
            }
            let soil_after_recovery =
                weather.cells.iter().map(|cell| cell.soil_moisture).sum::<f32>();

            assert_eq!(weather.regime, WeatherRegime::DrySpell);
            assert!(weather.rain_rate_mm_per_hour < 0.01);
            assert!(weather.cloud_cover < 0.35);
            assert!(
                soil_after_recovery > 16.0 * 0.34,
                "storm aftermath must remain stored in soil after rain stops"
            );
            assert!(
                soil_after_recovery < soil_after_first_hour,
                "soil moisture must begin recovering after the storm"
            );
            assert!(
                weather.total_runoff_mm() > 0.5,
                "runoff remains a cumulative aftermath record"
            );

            (
                stages,
                weather,
                effects,
                clock,
                audible_intervals,
                wet_soil_total,
                soil_after_first_hour,
            )
        }

        let first = replay(0x0057_4541_5448_4552);
        let second = replay(0x0057_4541_5448_4552);
        assert_eq!(first, second, "the unattended lifecycle must replay exactly from its seed");
        assert_eq!(
            first.0,
            vec![
                WeatherRegime::DrySpell,
                WeatherRegime::TradeWind,
                WeatherRegime::Unsettled,
                WeatherRegime::Unsettled,
                WeatherRegime::Wet,
            ]
        );
    }

    #[test]
    fn weather_regimes_follow_unsettled_wet_dry_and_trade_wind_conditions() {
        let mut clock = WorldClock::new(0x0057_4541_5448_4552);
        let mut weather = TropicalEnvironment::new();

        weather.air_temperature_c = 34.0;
        weather.humidity = 0.99;
        weather.cloud_cover = 0.9;
        weather.rain_rate_mm_per_hour = 0.0;
        weather.advance_minute(&mut clock, 0.55);
        assert_eq!(weather.regime, WeatherRegime::Unsettled);

        for _ in 0..100 {
            weather.advance_minute(&mut clock, 0.55);
        }
        assert_eq!(weather.regime, WeatherRegime::Wet);

        weather.air_temperature_c = 19.0;
        weather.humidity = 0.38;
        weather.cloud_cover = 0.1;
        weather.wind_x = 0.1;
        weather.wind_z = 0.1;
        weather.rain_rate_mm_per_hour = 0.0;
        weather.advance_minute(&mut clock, 0.0);
        assert_eq!(weather.regime, WeatherRegime::DrySpell);

        weather.air_temperature_c = 27.0;
        weather.humidity = 0.68;
        weather.cloud_cover = 0.1;
        weather.wind_x = 0.9;
        weather.wind_z = 0.3;
        weather.rain_rate_mm_per_hour = 0.0;
        weather.advance_minute(&mut clock, 0.0);
        assert_eq!(weather.regime, WeatherRegime::TradeWind);
    }
}

/// Deterministic atmospheric optical and electrical effects derived from the
/// authoritative weather state. Coordinates are normalised island positions;
/// strike distance uses a 5 km surrounding storm domain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtmosphericEffects {
    /// Remaining visible lightning flash time, in seconds.
    pub flash_remaining_s: f32,
    /// Remaining time before the associated thunder reaches the observer.
    pub thunder_delay_s: f32,
    /// Remaining audible thunder duration, in seconds.
    pub thunder_remaining_s: f32,
    /// Normalised strike position in the surrounding storm domain.
    pub strike_position: [f32; 2],
    /// Flash intensity in [0, 1].
    pub flash_intensity: f32,
    /// Near-surface mist optical density in [0, 1].
    pub mist_density: f32,
    /// Rainbow optical strength in [0, 1].
    pub rainbow_strength: f32,
    /// Number of lightning strikes generated by this state.
    pub strike_count: u64,
}

impl Default for AtmosphericEffects {
    fn default() -> Self {
        Self {
            flash_remaining_s: 0.0,
            thunder_delay_s: 0.0,
            thunder_remaining_s: 0.0,
            strike_position: [0.5, 0.5],
            flash_intensity: 0.0,
            mist_density: 0.0,
            rainbow_strength: 0.0,
            strike_count: 0,
        }
    }
}

impl AtmosphericEffects {
    /// Advance electrical and optical effects by one deterministic logical second.
    /// Thunder delay is calculated from strike-to-observer distance at 343 m/s.
    pub fn advance_second(
        &mut self,
        weather: &TropicalEnvironment,
        clock: &mut WorldClock,
        solar_fraction: f32,
        observer_position: [f32; 2],
    ) {
        self.flash_remaining_s = (self.flash_remaining_s - 1.0).max(0.0);
        self.flash_intensity =
            if self.flash_remaining_s > 0.0 { self.flash_intensity } else { 0.0 };

        if self.thunder_delay_s > 0.0 {
            self.thunder_delay_s = (self.thunder_delay_s - 1.0).max(0.0);
            if self.thunder_delay_s == 0.0 {
                self.thunder_remaining_s = 2.4;
            }
        } else if self.thunder_remaining_s > 0.0 {
            self.thunder_remaining_s = (self.thunder_remaining_s - 1.0).max(0.0);
        }

        // A simple dew-point depression proxy is sufficient for a bounded
        // low-altitude mist trigger; it is not a thermodynamic fog solver.
        let cool_air_factor = ((27.0 - weather.air_temperature_c) / 8.0).clamp(0.0, 1.0);
        let moisture_factor = ((weather.humidity - 0.78) / 0.20).clamp(0.0, 1.0);
        let mist_target = moisture_factor
            * cool_air_factor
            * (1.0 - weather.wind_x.hypot(weather.wind_z).clamp(0.0, 1.0) * 0.45);
        self.mist_density += (mist_target - self.mist_density) * 0.08;
        self.mist_density = self.mist_density.clamp(0.0, 1.0);

        // A rainbow requires direct sunlight and rain in the observer's
        // surrounding air column; heavy overcast suppresses its visibility.
        let daylight = (solar_fraction.clamp(0.0, 1.0) * std::f32::consts::TAU
            - std::f32::consts::FRAC_PI_2)
            .sin()
            .max(0.0);
        let local_rain = weather.rainfall_at(observer_position[0], observer_position[1]);
        let rain_factor = ((local_rain - 0.25) / 5.0).clamp(0.0, 1.0);
        let sky_visibility = (1.0 - weather.cloud_cover * 0.72).clamp(0.0, 1.0);
        let rainbow_target = daylight * rain_factor * sky_visibility;
        self.rainbow_strength += (rainbow_target - self.rainbow_strength) * 0.12;
        self.rainbow_strength = self.rainbow_strength.clamp(0.0, 1.0);

        let thunderstorm = weather.rain_rate_mm_per_hour > 12.0 && weather.cloud_cover > 0.72;
        let strike_available = self.flash_remaining_s <= 0.0
            && self.thunder_delay_s <= 0.0
            && self.thunder_remaining_s <= 0.0;
        if thunderstorm && strike_available && clock.next_random_f32() < 0.018 {
            let x = clock.next_random_f32();
            let z = clock.next_random_f32();
            let dx = (x - observer_position[0]) * 5_000.0;
            let dz = (z - observer_position[1]) * 5_000.0;
            let distance_m = dx.hypot(dz);
            self.strike_position = [x, z];
            self.thunder_delay_s = distance_m / 343.0;
            if self.thunder_delay_s < 1.0 {
                self.thunder_delay_s = 0.0;
                self.thunder_remaining_s = 2.4;
            }
            self.flash_remaining_s = 0.16;
            self.flash_intensity = 0.72 + clock.next_random_f32() * 0.28;
            self.strike_count = self.strike_count.saturating_add(1);
        }
    }

    /// Whether the delayed thunder is currently audible.
    #[must_use]
    pub const fn thunder_audible(&self) -> bool {
        self.thunder_remaining_s > 0.0
    }
}

#[cfg(test)]
mod atmospheric_effect_tests {
    use super::{AtmosphericEffects, TropicalEnvironment, WorldClock};

    #[test]
    fn lightning_and_delayed_thunder_are_seeded_and_distance_ordered() {
        let mut weather = TropicalEnvironment::new();
        weather.rain_rate_mm_per_hour = 30.0;
        weather.cloud_cover = 0.95;

        // First discover the deterministic strike location, which is independent
        // of observer position, then replay that exact strike from two viewpoints.
        let mut discovery = AtmosphericEffects::default();
        let mut discovery_clock = WorldClock::new(0x4C49_4748_544E_494E);
        for _ in 0..10_000 {
            discovery.advance_second(&weather, &mut discovery_clock, 0.6, [0.5, 0.5]);
            if discovery.strike_count > 0 {
                break;
            }
        }
        assert!(discovery.strike_count > 0, "seeded storm must produce lightning");
        let strike = discovery.strike_position;

        let mut near = AtmosphericEffects::default();
        let mut far = AtmosphericEffects::default();
        let mut near_clock = WorldClock::new(0x4C49_4748_544E_494E);
        let mut far_clock = near_clock;
        for _ in 0..10_000 {
            near.advance_second(&weather, &mut near_clock, 0.6, strike);
            far.advance_second(&weather, &mut far_clock, 0.6, [0.0, 0.0]);
            if near.strike_count > 0 && far.strike_count > 0 {
                break;
            }
        }
        assert!(near.strike_count > 0 && far.strike_count > 0);
        assert_eq!(near.thunder_delay_s, 0.0);
        assert!(near.thunder_audible(), "near strike thunder should be immediate");
        assert!(far.thunder_delay_s > 0.0, "distant thunder must be delayed");
        assert!(near.flash_intensity <= 1.0 && near.flash_intensity >= 0.0);
    }

    #[test]
    fn mist_requires_humid_cool_and_relatively_sheltered_air() {
        let mut weather = TropicalEnvironment::new();
        weather.air_temperature_c = 19.0;
        weather.humidity = 0.99;
        weather.wind_x = 0.05;
        weather.wind_z = 0.02;
        let mut effects = AtmosphericEffects::default();
        let mut clock = WorldClock::new(7);
        for _ in 0..120 {
            effects.advance_second(&weather, &mut clock, 0.0, [0.5, 0.5]);
        }
        let misty = effects.mist_density;
        weather.humidity = 0.45;
        for _ in 0..120 {
            effects.advance_second(&weather, &mut clock, 0.0, [0.5, 0.5]);
        }
        assert!(misty > 0.0);
        assert!(effects.mist_density < misty);
    }

    #[test]
    fn rainbow_requires_sunlight_and_local_rain() {
        let mut weather = TropicalEnvironment::new();
        weather.rain_rate_mm_per_hour = 8.0;
        weather.cloud_cover = 0.2;
        weather.shower_x = 0.5;
        weather.shower_z = 0.5;
        let mut effects = AtmosphericEffects::default();
        let mut clock = WorldClock::new(11);
        for _ in 0..120 {
            effects.advance_second(&weather, &mut clock, 0.5, [0.5, 0.5]);
        }
        let sunny_rainbow = effects.rainbow_strength;
        for _ in 0..120 {
            effects.advance_second(&weather, &mut clock, 0.75, [0.5, 0.5]);
        }
        assert!(sunny_rainbow > 0.0);
        assert!(effects.rainbow_strength < sunny_rainbow);
    }

    #[test]
    fn atmospheric_effects_replay_identically_from_equal_seeds() {
        let mut weather = TropicalEnvironment::new();
        weather.rain_rate_mm_per_hour = 24.0;
        weather.cloud_cover = 0.9;
        let (mut a, mut b) = (AtmosphericEffects::default(), AtmosphericEffects::default());
        let (mut ca, mut cb) = (WorldClock::new(99), WorldClock::new(99));
        for second in 0..20_000 {
            let solar = (second % 86_400) as f32 / 86_400.0;
            a.advance_second(&weather, &mut ca, solar, [0.4, 0.6]);
            b.advance_second(&weather, &mut cb, solar, [0.4, 0.6]);
        }
        assert_eq!(a, b);
        assert_eq!(ca, cb);
        assert!(a.mist_density.is_finite() && (0.0..=1.0).contains(&a.mist_density));
        assert!(a.rainbow_strength.is_finite() && (0.0..=1.0).contains(&a.rainbow_strength));
    }
}
