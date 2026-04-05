//! Ripple-carry prefix topology.
//!
//! O(n) depth, O(n) cells.  The simplest prefix tree: each level
//! resolves one additional carry by chaining Gray cells.
//!
//! - Depth: N - 1
//! - Cells: N - 1

use crate::error::Error;
use crate::level::LevelSpec;
use crate::processor::ProcessorKind;
use crate::topology::Topology;

/// Ripple-carry prefix topology (reference implementation).
///
/// Produces a linear-depth prefix tree where each level propagates
/// the carry one position to the right.
///
/// # Examples
///
/// ```
/// use cpa_cat::topology::Topology;
/// use cpa_cat::topology::ripple_carry::RippleCarry;
///
/// assert_eq!(RippleCarry.level_count(4), 3);
/// assert_eq!(RippleCarry.level_count(8), 7);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct RippleCarry;

impl Topology for RippleCarry {
    fn level_count(&self, width: usize) -> usize {
        width.saturating_sub(1)
    }

    fn level_spec(&self, width: usize, level: usize) -> Result<LevelSpec, Error> {
        let count = self.level_count(width);
        if level >= count {
            Err(Error::LevelOutOfBounds { level, count })?;
        }
        if width == 0 {
            Err(Error::ZeroBitWidth)?;
        }
        // Level k: column k+1 gets a Gray cell with prime = k.
        let active_col = level + 1;
        let processors: Vec<ProcessorKind> = (0..width)
            .map(|c| {
                if c == active_col {
                    ProcessorKind::Gray
                } else {
                    ProcessorKind::White
                }
            })
            .collect();
        let prime_sources: Vec<usize> = (0..width)
            .map(|c| if c == active_col { level } else { c })
            .collect();
        LevelSpec::new(processors, prime_sources)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_bit_has_zero_levels() {
        assert_eq!(RippleCarry.level_count(1), 0);
    }

    #[test]
    fn four_bit_has_three_levels() {
        assert_eq!(RippleCarry.level_count(4), 3);
    }

    #[test]
    fn level0_only_col1_is_gray() -> Result<(), Error> {
        let spec = RippleCarry.level_spec(4, 0)?;
        assert_eq!(spec.processor_at(0), Some(ProcessorKind::White));
        assert_eq!(spec.processor_at(1), Some(ProcessorKind::Gray));
        assert_eq!(spec.processor_at(2), Some(ProcessorKind::White));
        assert_eq!(spec.processor_at(3), Some(ProcessorKind::White));
        Ok(())
    }

    #[test]
    fn level1_only_col2_is_gray() -> Result<(), Error> {
        let spec = RippleCarry.level_spec(4, 1)?;
        assert_eq!(spec.processor_at(2), Some(ProcessorKind::Gray));
        assert_eq!(spec.prime_source_at(2), Some(1));
        Ok(())
    }

    #[test]
    fn out_of_bounds_level_is_error() {
        assert!(RippleCarry.level_spec(4, 3).is_err());
    }

    #[test]
    fn linear_depth() {
        assert_eq!(RippleCarry.level_count(16), 15);
    }
}
