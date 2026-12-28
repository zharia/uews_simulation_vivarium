//! Engine-independent domain primitives for autonomous Vivarium worlds.
//!
//! This crate deliberately does not depend on Bevy. Domain state and simulation
//! rules remain testable without creating a renderer or opening a window.
use std::time::Duration;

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
        Self {
            tick: SimulationTick::ZERO,
            elapsed_nanos: 0,
            seed,
            random_state: seed,
        }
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
    use super::{SimulationTick, WorldClock};
    use std::time::Duration;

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
            clock.advance_fixed_step(Duration::from_millis(15_625), 60);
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
