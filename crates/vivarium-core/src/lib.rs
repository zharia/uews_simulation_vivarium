//! Engine-independent domain primitives for autonomous Vivarium worlds.
//!
//! This crate deliberately does not depend on Bevy. Domain state and simulation
//! rules should remain testable without creating a renderer or opening a window.

/// A monotonically increasing simulation tick.
///
/// A tick is a logical unit, not a wall-clock duration. The simulation runtime
/// decides how logical ticks map to elapsed time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimulationTick(u64);

impl SimulationTick {
    /// The initial simulation tick.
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

    /// Advance by one logical tick, saturating rather than wrapping.
    pub fn advance(&mut self) {
        self.0 = self.0.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::SimulationTick;

    #[test]
    fn tick_advances_monotonically() {
        let mut tick = SimulationTick::ZERO;
        tick.advance();
        tick.advance();
        assert_eq!(tick.value(), 2);
    }

    #[test]
    fn tick_does_not_wrap_at_maximum() {
        let mut tick = SimulationTick::new(u64::MAX);
        tick.advance();
        assert_eq!(tick.value(), u64::MAX);
    }
}
