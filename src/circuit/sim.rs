//! Simulation of the CPA circuit via the hdl-cat IR interpreter.
//!
//! Provides [`cpa_simulate`], which builds the circuit for a given
//! topology, feeds two `Bits<N>` operands through the interpreter,
//! and returns a [`CpaResult`].

use hdl_cat_bits::Bits;
use hdl_cat_kind::Hw;
use hdl_cat_sim::interp::interpret;

use crate::circuit::build::cpa_circuit;
use crate::error::Error;
use crate::evaluate::sum_stage::CpaResult;
use crate::topology::Topology;

/// Simulate an N-bit carry-propagate addition through the gate-level
/// circuit built for the given topology.
///
/// This exercises the same IR graph that [`cpa_verilog`](super::verilog::cpa_verilog)
/// emits, ensuring the Verilog and the simulation agree.
///
/// # Errors
///
/// Returns an error if the circuit cannot be built or the interpreter
/// encounters a problem.
///
/// # Examples
///
/// ```
/// use cpa_cat::circuit::sim::cpa_simulate;
/// use cpa_cat::topology::kogge_stone::KoggeStone;
/// use hdl_cat_bits::Bits;
///
/// let result = cpa_simulate(
///     Bits::<8>::new_wrapping(42),
///     Bits::<8>::new_wrapping(58),
///     &KoggeStone,
/// );
/// assert_eq!(result.ok().map(|r| r.to_wide_value()), Some(100));
/// ```
pub fn cpa_simulate<const N: usize>(
    a: Bits<N>,
    b: Bits<N>,
    topology: &impl Topology,
) -> Result<CpaResult<N>, Error> {
    let arrow = cpa_circuit::<N>(topology)?;
    let (graph, inputs, outputs) = arrow.into_raw_parts();

    let a_seq = a.to_bits_seq();
    let b_seq = b.to_bits_seq();
    let env = interpret(&graph, &inputs, &[a_seq, b_seq])?;

    let sum_seq = env
        .get(outputs[0].index())
        .and_then(Clone::clone)
        .ok_or(Error::ZeroBitWidth)?;
    let carry_seq = env
        .get(outputs[1].index())
        .and_then(Clone::clone)
        .ok_or(Error::ZeroBitWidth)?;

    let sum = Bits::<N>::from_bits_seq(&sum_seq)?;
    let carry = bool::from_bits_seq(&carry_seq)?;
    Ok(CpaResult::new(sum, carry))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology::brent_kung::BrentKung;
    use crate::topology::kogge_stone::KoggeStone;
    use crate::topology::ripple_carry::RippleCarry;

    #[test]
    fn simulate_kogge_stone_42_plus_58() -> Result<(), Error> {
        let result = cpa_simulate(
            Bits::<8>::new_wrapping(42),
            Bits::<8>::new_wrapping(58),
            &KoggeStone,
        )?;
        assert_eq!(result.to_wide_value(), 100);
        Ok(())
    }

    #[test]
    fn simulate_brent_kung_overflow() -> Result<(), Error> {
        let result = cpa_simulate(
            Bits::<4>::new_wrapping(15),
            Bits::<4>::new_wrapping(1),
            &BrentKung,
        )?;
        assert_eq!(result.sum().to_u128(), 0);
        assert!(result.carry());
        assert_eq!(result.to_wide_value(), 16);
        Ok(())
    }

    #[test]
    fn simulate_ripple_carry_matches_direct() -> Result<(), Error> {
        let a = Bits::<8>::new_wrapping(123);
        let b = Bits::<8>::new_wrapping(200);
        let result = cpa_simulate(a, b, &RippleCarry)?;
        assert_eq!(result.to_wide_value(), 323);
        Ok(())
    }

    #[test]
    fn all_topologies_agree_via_simulation() -> Result<(), Error> {
        let a = Bits::<8>::new_wrapping(170);
        let b = Bits::<8>::new_wrapping(85);
        let ks = cpa_simulate(a, b, &KoggeStone)?;
        let bk = cpa_simulate(a, b, &BrentKung)?;
        let rc = cpa_simulate(a, b, &RippleCarry)?;
        assert_eq!(ks.to_wide_value(), bk.to_wide_value());
        assert_eq!(bk.to_wide_value(), rc.to_wide_value());
        assert_eq!(ks.to_wide_value(), 255);
        Ok(())
    }
}
