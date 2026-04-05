//! Kogge-Stone prefix topology.
//!
//! O(log n) depth with maximum parallelism.  At each level r with
//! stride 2^r, every column c >= stride gets a processor whose prime
//! input comes from column c - stride.
//!
//! - Depth: ceil(log2(N))
//! - Cells: O(N log N)

use crate::error::Error;
use crate::level::LevelSpec;
use crate::processor::ProcessorKind;
use crate::topology::Topology;

/// Kogge-Stone parallel prefix topology.
///
/// Produces the lowest-depth prefix tree (ceil(log2(N)) levels) at
/// the cost of O(N log N) total cells.
///
/// # Examples
///
/// ```
/// use cpa_cat::topology::Topology;
/// use cpa_cat::topology::kogge_stone::KoggeStone;
///
/// assert_eq!(KoggeStone.level_count(4), 2);
/// assert_eq!(KoggeStone.level_count(8), 3);
/// assert_eq!(KoggeStone.level_count(16), 4);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct KoggeStone;

impl Topology for KoggeStone {
    fn level_count(&self, width: usize) -> usize {
        if width <= 1 {
            0
        } else {
            (usize::BITS - (width - 1).leading_zeros()) as usize
        }
    }

    fn level_spec(&self, width: usize, level: usize) -> Result<LevelSpec, Error> {
        let count = self.level_count(width);
        if level >= count {
            Err(Error::LevelOutOfBounds {
                level,
                count,
            })?;
        }
        if width == 0 {
            Err(Error::ZeroBitWidth)?;
        }
        let stride = 1_usize << level;
        let processors: Vec<ProcessorKind> = (0..width)
            .map(|c| {
                if c < stride {
                    ProcessorKind::White
                } else if c < 2 * stride {
                    ProcessorKind::Gray
                } else {
                    ProcessorKind::Black
                }
            })
            .collect();
        let prime_sources: Vec<usize> = (0..width)
            .map(|c| if c < stride { c } else { c - stride })
            .collect();
        LevelSpec::new(processors, prime_sources)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_bit_has_zero_levels() {
        assert_eq!(KoggeStone.level_count(1), 0);
    }

    #[test]
    fn four_bit_has_two_levels() {
        assert_eq!(KoggeStone.level_count(4), 2);
    }

    #[test]
    fn eight_bit_has_three_levels() {
        assert_eq!(KoggeStone.level_count(8), 3);
    }

    #[test]
    fn sixteen_bit_has_four_levels() {
        assert_eq!(KoggeStone.level_count(16), 4);
    }

    #[test]
    fn level0_column0_is_white() -> Result<(), Error> {
        let spec = KoggeStone.level_spec(8, 0)?;
        assert_eq!(spec.processor_at(0), Some(ProcessorKind::White));
        Ok(())
    }

    #[test]
    fn level0_column1_is_gray() -> Result<(), Error> {
        let spec = KoggeStone.level_spec(8, 0)?;
        assert_eq!(spec.processor_at(1), Some(ProcessorKind::Gray));
        Ok(())
    }

    #[test]
    fn level0_column2_is_black() -> Result<(), Error> {
        let spec = KoggeStone.level_spec(8, 0)?;
        assert_eq!(spec.processor_at(2), Some(ProcessorKind::Black));
        Ok(())
    }

    #[test]
    fn level0_prime_sources_are_col_minus_one() -> Result<(), Error> {
        let spec = KoggeStone.level_spec(8, 0)?;
        assert_eq!(spec.prime_source_at(1), Some(0));
        assert_eq!(spec.prime_source_at(3), Some(2));
        assert_eq!(spec.prime_source_at(7), Some(6));
        Ok(())
    }

    #[test]
    fn level2_stride_is_four() -> Result<(), Error> {
        let spec = KoggeStone.level_spec(16, 2)?;
        // Columns 0-3 are White
        assert_eq!(spec.processor_at(0), Some(ProcessorKind::White));
        assert_eq!(spec.processor_at(3), Some(ProcessorKind::White));
        // Columns 4-7 are Gray
        assert_eq!(spec.processor_at(4), Some(ProcessorKind::Gray));
        assert_eq!(spec.processor_at(7), Some(ProcessorKind::Gray));
        // Columns 8-15 are Black
        assert_eq!(spec.processor_at(8), Some(ProcessorKind::Black));
        Ok(())
    }

    #[test]
    fn out_of_bounds_level_is_error() {
        assert!(KoggeStone.level_spec(8, 3).is_err());
    }

    #[test]
    fn spec_width_matches_input_width() -> Result<(), Error> {
        let spec = KoggeStone.level_spec(16, 0)?;
        assert_eq!(spec.width(), 16);
        Ok(())
    }
}
