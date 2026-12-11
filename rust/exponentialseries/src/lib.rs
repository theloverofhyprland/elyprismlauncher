// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/ExponentialSeries.h`.
//!
//! A series of numbers from `min` to `max`; each next value is `exponent`
//! times bigger than the previous, clamped to `[min, max]`.

/// Mirrors `class ExponentialSeries`.
#[derive(Debug, Clone)]
pub struct ExponentialSeries {
    pub current: u32,
    pub min: u32,
    pub max: u32,
    pub exponent: u32,
}

impl ExponentialSeries {
    /// Mirrors `ExponentialSeries(unsigned min, unsigned max, unsigned exponent = 2)`.
    pub fn new(min: u32, max: u32, exponent: u32) -> Self {
        Self { current: min, min, max, exponent }
    }

    /// Mirrors `void reset()`.
    pub fn reset(&mut self) {
        self.current = self.min;
    }

    /// Mirrors `unsigned operator()()` — returns the current value, then
    /// advances by multiplying with the exponent, clamped to `[min, max]`.
    pub fn next(&mut self) -> u32 {
        let retval = self.current;
        self.current = self.current.saturating_mul(self.exponent);
        self.current = self.current.clamp(self.min, self.max);
        retval
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_then_caps() {
        let mut s = ExponentialSeries::new(1, 10, 2);
        assert_eq!((s.next(), s.next(), s.next(), s.next()), (1, 2, 4, 8));
        assert_eq!(s.next(), 10); // clamped at max
        assert_eq!(s.next(), 10); // stays clamped
    }

    #[test]
    fn reset_restarts() {
        let mut s = ExponentialSeries::new(3, 100, 3);
        assert_eq!(s.next(), 3);
        s.reset();
        assert_eq!(s.next(), 3);
    }
}
