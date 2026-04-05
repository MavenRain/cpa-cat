//! Prefix tree processor kinds: white, gray, and black cells.
//!
//! Each cell computes a new `(g, p)` pair from the "own" input and
//! an optional "prime" input from another column.

use crate::gp::GpPair;

/// The kind of operator at a position `(row, col)` in the prefix network.
///
/// # Examples
///
/// ```
/// use cpa_cat::processor::ProcessorKind;
/// use cpa_cat::gp::GpPair;
///
/// let own   = GpPair::new(false, true);
/// let prime = GpPair::new(true, false);
/// let result = ProcessorKind::Gray.apply(own, prime);
/// assert!(result.generate());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProcessorKind {
    /// Pass-through: output equals input, prime is ignored.
    White,

    /// Gray cell: updates generate only.
    ///
    /// `g_out = g_in | (p_in & g_prime)`, `p_out = p_in`.
    Gray,

    /// Black cell: updates both generate and propagate.
    ///
    /// `g_out = g_in | (p_in & g_prime)`, `p_out = p_in & p_prime`.
    Black,
}

impl ProcessorKind {
    /// Apply the processor to the own GP pair and the prime GP pair.
    /// Apply the processor, returning the updated GP pair.
    pub const fn apply(self, own: GpPair, prime: GpPair) -> GpPair {
        match self {
            Self::White => own,
            Self::Gray => GpPair::new(
                own.generate() | (own.propagate() & prime.generate()),
                own.propagate(),
            ),
            Self::Black => GpPair::new(
                own.generate() | (own.propagate() & prime.generate()),
                own.propagate() & prime.propagate(),
            ),
        }
    }
}

impl core::fmt::Display for ProcessorKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::White => write!(f, "W"),
            Self::Gray => write!(f, "G"),
            Self::Black => write!(f, "B"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_is_passthrough() {
        let own = GpPair::new(true, false);
        let prime = GpPair::new(false, true);
        assert_eq!(ProcessorKind::White.apply(own, prime), own);
    }

    #[test]
    fn gray_updates_generate_only() {
        let own = GpPair::new(false, true);
        let prime = GpPair::new(true, true);
        let result = ProcessorKind::Gray.apply(own, prime);
        assert!(result.generate());
        assert!(result.propagate());
    }

    #[test]
    fn gray_preserves_propagate() {
        let own = GpPair::new(false, false);
        let prime = GpPair::new(true, true);
        let result = ProcessorKind::Gray.apply(own, prime);
        assert!(!result.propagate());
    }

    #[test]
    fn black_updates_both() {
        let own = GpPair::new(false, true);
        let prime = GpPair::new(true, true);
        let result = ProcessorKind::Black.apply(own, prime);
        assert!(result.generate());
        assert!(result.propagate());
    }

    #[test]
    fn black_clears_propagate_when_prime_does_not_propagate() {
        let own = GpPair::new(false, true);
        let prime = GpPair::new(true, false);
        let result = ProcessorKind::Black.apply(own, prime);
        assert!(result.generate());
        assert!(!result.propagate());
    }
}
