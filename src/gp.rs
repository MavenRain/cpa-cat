//! Generate/propagate pair for one bit position.
//!
//! The carry monoid: `(G,P) . (G',P') = (G | (P & G'), P & P')`
//! with identity `(false, true)`.

/// A generate/propagate pair for a single bit position.
///
/// - `generate`: true when the bit position produces a carry (`a & b`)
/// - `propagate`: true when the bit position forwards an incoming carry (`a ^ b`)
///
/// # Examples
///
/// ```
/// use cpa_cat::gp::GpPair;
///
/// let gp = GpPair::from_bits(true, true);
/// assert!(gp.generate());
/// assert!(!gp.propagate());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct GpPair {
    generate: bool,
    propagate: bool,
}

impl GpPair {
    /// Construct a GP pair directly.
    pub const fn new(generate: bool, propagate: bool) -> Self {
        Self {
            generate,
            propagate,
        }
    }

    /// Compute the GP pair from two input bits.
    ///
    /// `generate = a & b`, `propagate = a ^ b`.
    pub const fn from_bits(a: bool, b: bool) -> Self {
        Self {
            generate: a & b,
            propagate: a ^ b,
        }
    }

    /// The generate bit.
    #[must_use]
    pub const fn generate(self) -> bool {
        self.generate
    }

    /// The propagate bit.
    #[must_use]
    pub const fn propagate(self) -> bool {
        self.propagate
    }

    /// The monoid identity: no generate, full propagate.
    pub const fn identity() -> Self {
        Self {
            generate: false,
            propagate: true,
        }
    }
}

impl core::fmt::Display for GpPair {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "(g={}, p={})",
            u8::from(self.generate),
            u8::from(self.propagate)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_bits_both_zero() {
        let gp = GpPair::from_bits(false, false);
        assert!(!gp.generate());
        assert!(!gp.propagate());
    }

    #[test]
    fn from_bits_both_one() {
        let gp = GpPair::from_bits(true, true);
        assert!(gp.generate());
        assert!(!gp.propagate());
    }

    #[test]
    fn from_bits_one_zero() {
        let gp = GpPair::from_bits(true, false);
        assert!(!gp.generate());
        assert!(gp.propagate());
    }

    #[test]
    fn from_bits_zero_one() {
        let gp = GpPair::from_bits(false, true);
        assert!(!gp.generate());
        assert!(gp.propagate());
    }

    #[test]
    fn identity_has_no_generate_and_full_propagate() {
        let id = GpPair::identity();
        assert!(!id.generate());
        assert!(id.propagate());
    }
}
