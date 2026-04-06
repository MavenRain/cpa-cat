//! Top-level carry-propagate addition.
//!
//! Combines the GP stage, prefix interpretation, and sum stage into
//! a single [`cpa_add`] function.

use crate::error::Error;
use crate::evaluate::gp_stage::compute_gp;
use crate::evaluate::prefix_stage::evaluate_prefix;
use crate::evaluate::sum_stage::{compute_sum, CpaResult};
use crate::interpret::morphism::build_prefix_descriptor;
use crate::topology::Topology;
use hdl_cat_bits::Bits;

/// Compute the carry-propagate addition of two N-bit operands
/// using the given prefix tree topology.
///
/// Stages:
/// 1. **GP stage**: compute generate/propagate pairs from `a` and `b`
/// 2. **Prefix stage**: interpret the topology via the free category
///    to compose level descriptors, then evaluate the composed
///    descriptor to resolve all carries
/// 3. **Sum stage**: XOR initial propagate bits with resolved carries
///
/// # Errors
///
/// Returns an error if the topology or graph operations fail.
///
/// # Examples
///
/// ```
/// use cpa_cat::evaluate::cpa::cpa_add;
/// use cpa_cat::topology::kogge_stone::KoggeStone;
/// use hdl_cat_bits::Bits;
///
/// let result = cpa_add(Bits::<8>::new_wrapping(100), Bits::<8>::new_wrapping(50), &KoggeStone).ok();
/// assert_eq!(result.map(|r| r.to_wide_value()), Some(150));
/// ```
pub fn cpa_add<const N: usize>(
    a: Bits<N>,
    b: Bits<N>,
    topology: &impl Topology,
) -> Result<CpaResult<N>, Error> {
    if N == 0 {
        Err(Error::ZeroBitWidth)?;
    }
    let initial_gp = compute_gp(a, b);
    let descriptor = build_prefix_descriptor(topology, N)?;
    let resolved_gp = evaluate_prefix(&initial_gp, &descriptor);
    Ok(compute_sum::<N>(&initial_gp, &resolved_gp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology::kogge_stone::KoggeStone;
    use crate::topology::ripple_carry::RippleCarry;

    #[test]
    fn three_plus_five_kogge_stone() -> Result<(), Error> {
        let result = cpa_add(Bits::<4>::new_wrapping(3), Bits::<4>::new_wrapping(5), &KoggeStone)?;
        assert_eq!(result.to_wide_value(), 8);
        assert!(!result.carry());
        Ok(())
    }

    #[test]
    fn overflow_produces_carry() -> Result<(), Error> {
        let result = cpa_add(Bits::<4>::new_wrapping(15), Bits::<4>::new_wrapping(1), &KoggeStone)?;
        assert_eq!(result.sum().to_u128(), 0);
        assert!(result.carry());
        assert_eq!(result.to_wide_value(), 16);
        Ok(())
    }

    #[test]
    fn zero_plus_zero() -> Result<(), Error> {
        let result = cpa_add(Bits::<8>::new_wrapping(0), Bits::<8>::new_wrapping(0), &KoggeStone)?;
        assert_eq!(result.to_wide_value(), 0);
        Ok(())
    }

    #[test]
    fn max_plus_max() -> Result<(), Error> {
        let result = cpa_add(Bits::<8>::new_wrapping(255), Bits::<8>::new_wrapping(255), &KoggeStone)?;
        assert_eq!(result.to_wide_value(), 510);
        Ok(())
    }

    #[test]
    fn ripple_carry_matches_kogge_stone() -> Result<(), Error> {
        let a = Bits::<8>::new_wrapping(123);
        let b = Bits::<8>::new_wrapping(200);
        let ks = cpa_add(a, b, &KoggeStone)?;
        let rc = cpa_add(a, b, &RippleCarry)?;
        assert_eq!(ks.to_wide_value(), rc.to_wide_value());
        Ok(())
    }
}
