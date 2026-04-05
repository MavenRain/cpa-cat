//! Brent-Kung prefix topology.
//!
//! O(log n) depth with O(n) cells.  Two phases: an up-sweep that
//! reduces at increasing strides, and a down-sweep that fills in
//! the remaining prefix sums.
//!
//! - Depth: 2 * ceil(log2(N)) - 2
//! - Cells: O(N)

use crate::error::Error;
use crate::level::LevelSpec;
use crate::processor::ProcessorKind;
use crate::topology::Topology;

/// Brent-Kung parallel prefix topology.
///
/// Produces a prefix tree with O(N) cells at the cost of roughly
/// twice the depth of Kogge-Stone.
///
/// # Examples
///
/// ```
/// use cpa_cat::topology::Topology;
/// use cpa_cat::topology::brent_kung::BrentKung;
///
/// assert_eq!(BrentKung.level_count(4), 3);
/// assert_eq!(BrentKung.level_count(8), 5);
/// assert_eq!(BrentKung.level_count(16), 7);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct BrentKung;

/// Compute ceil(log2(n)) for n >= 1.
const fn ceil_log2(n: usize) -> usize {
    if n <= 1 {
        0
    } else {
        (usize::BITS - (n - 1).leading_zeros()) as usize
    }
}

impl Topology for BrentKung {
    fn level_count(&self, width: usize) -> usize {
        let log_n = ceil_log2(width);
        if log_n == 0 {
            0
        } else {
            2 * log_n - 1
        }
    }

    fn level_spec(&self, width: usize, level: usize) -> Result<LevelSpec, Error> {
        let count = self.level_count(width);
        if level >= count {
            Err(Error::LevelOutOfBounds { level, count })?;
        }
        if width == 0 {
            Err(Error::ZeroBitWidth)?;
        }
        let log_n = ceil_log2(width);
        let up_sweep_levels = log_n;

        let (processors, prime_sources) = if level < up_sweep_levels {
            // Up-sweep phase: level r has stride 2^r.
            // Active columns are c with (c + 1) divisible by 2^(r+1) and c >= stride.
            // The LOWEST active column (c = 2*stride - 1) is Gray because its
            // propagate output is only consumed by Gray cells downstream.  All
            // higher active columns are Black since their propagate is consumed
            // by Black cells later in the up-sweep.
            let stride = 1_usize << level;
            let step = stride * 2;
            let first_active = step - 1;
            (0..width)
                .map(|c| {
                    let active = c >= stride && ((c + 1) % step == 0);
                    if active {
                        if c == first_active {
                            (ProcessorKind::Gray, c - stride)
                        } else {
                            (ProcessorKind::Black, c - stride)
                        }
                    } else {
                        (ProcessorKind::White, c)
                    }
                })
                .unzip()
        } else {
            // Down-sweep phase: fills in gaps left by the up-sweep.
            // Level index within the down-sweep (0-based).
            let down_level = level - up_sweep_levels;
            // The down-sweep works with decreasing strides.
            // Down-sweep level 0 has stride 2^(log_n - 2), etc.
            let sweep_exp = log_n.saturating_sub(2).saturating_sub(down_level);
            let stride = 1_usize << sweep_exp;
            let step = stride * 2;
            (0..width)
                .map(|c| {
                    // Active columns: c >= stride, (c + 1) % step == stride,
                    // i.e. the odd multiples of stride (those not already computed).
                    let offset = (c + 1) % step;
                    let active = c >= stride && offset == stride;
                    if active {
                        // Down-sweep cells are Gray (they only need generate,
                        // propagate is no longer needed).
                        (ProcessorKind::Gray, c - stride)
                    } else {
                        (ProcessorKind::White, c)
                    }
                })
                .unzip()
        };

        LevelSpec::new(processors, prime_sources)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_bit_has_zero_levels() {
        assert_eq!(BrentKung.level_count(1), 0);
    }

    #[test]
    fn two_bit_has_one_level() {
        assert_eq!(BrentKung.level_count(2), 1);
    }

    #[test]
    fn four_bit_has_three_levels() {
        assert_eq!(BrentKung.level_count(4), 3);
    }

    #[test]
    fn eight_bit_has_five_levels() {
        assert_eq!(BrentKung.level_count(8), 5);
    }

    #[test]
    fn sixteen_bit_has_seven_levels() {
        assert_eq!(BrentKung.level_count(16), 7);
    }

    #[test]
    fn out_of_bounds_level_is_error() {
        assert!(BrentKung.level_spec(8, 5).is_err());
    }

    #[test]
    fn spec_width_matches_input_width() -> Result<(), Error> {
        let spec = BrentKung.level_spec(8, 0)?;
        assert_eq!(spec.width(), 8);
        Ok(())
    }

    fn active_cell_count<T: Topology>(topo: &T, width: usize) -> Result<usize, Error> {
        (0..topo.level_count(width))
            .map(|l| topo.level_spec(width, l))
            .try_fold(0_usize, |acc, spec_result| {
                spec_result.map(|spec| {
                    acc + (0..width)
                        .filter(|&c| {
                            spec.processor_at(c)
                                .is_some_and(|p| p != ProcessorKind::White)
                        })
                        .count()
                })
            })
    }

    #[test]
    fn fewer_active_cells_than_kogge_stone() -> Result<(), Error> {
        use crate::topology::kogge_stone::KoggeStone;
        let bk_cells = active_cell_count(&BrentKung, 16)?;
        let ks_cells = active_cell_count(&KoggeStone, 16)?;
        assert!(bk_cells < ks_cells);
        Ok(())
    }
}
