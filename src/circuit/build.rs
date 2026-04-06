//! Build a carry-propagate adder as an hdl-cat [`CircuitArrow`].
//!
//! The arrow is a purely combinational circuit: two `Bits<N>` operands
//! in, one `Bits<N>` sum and one `bool` carry out.  The prefix network
//! structure is determined by the [`Topology`] argument.
//!
//! Internally the circuit is assembled at the IR level so that every
//! processor cell in the prefix network is a separate gate; the result
//! can be simulated by [`hdl_cat_sim::interpret`] or emitted as Verilog
//! by [`hdl_cat_verilog::emit_graph`].

use hdl_cat_bits::Bits;
use hdl_cat_circuit::{CircuitArrow, CircuitTensor, Obj};
use hdl_cat_ir::{BinOp, HdlGraphBuilder, Op, WireId, WireTy};

use crate::error::Error;
use crate::processor::ProcessorKind;
use crate::topology::Topology;

/// Type alias for the CPA circuit arrow.
///
/// Input: `(Bits<N>, Bits<N>)`, output: `(Bits<N>, bool)`.
pub type CpaArrow<const N: usize> = CircuitArrow<
    CircuitTensor<Obj<Bits<N>>, Obj<Bits<N>>>,
    CircuitTensor<Obj<Bits<N>>, Obj<bool>>,
>;

/// Build a combinational carry-propagate adder circuit for the given
/// topology and bit width `N`.
///
/// The returned [`CircuitArrow`] has:
/// - **inputs**: two `Bits<N>` wires (operands `a` and `b`)
/// - **outputs**: one `Bits<N>` wire (sum) and one 1-bit wire (carry)
///
/// # Errors
///
/// Returns an error if the topology produces an invalid level spec or
/// if `N` is zero.
///
/// # Examples
///
/// ```
/// use cpa_cat::circuit::build::cpa_circuit;
/// use cpa_cat::topology::kogge_stone::KoggeStone;
///
/// let arrow = cpa_circuit::<8>(&KoggeStone);
/// assert!(arrow.is_ok());
/// ```
pub fn cpa_circuit<const N: usize>(
    topology: &impl Topology,
) -> Result<CpaArrow<N>, Error> {
    if N == 0 {
        Err(Error::ZeroBitWidth)?;
    }

    // --- allocate input wires ---
    let (bld, wire_a) = HdlGraphBuilder::new().with_wire(WireTy::Bits(n_u32(N)));
    let (bld, wire_b) = bld.with_wire(WireTy::Bits(n_u32(N)));

    // --- GP stage: g = a AND b, p = a XOR b ---
    let (bld, wire_g) = bld.with_wire(WireTy::Bits(n_u32(N)));
    let bld = bld.with_instruction(
        Op::Bin(BinOp::And),
        vec![wire_a, wire_b],
        wire_g,
    )?;
    let (bld, wire_p) = bld.with_wire(WireTy::Bits(n_u32(N)));
    let bld = bld.with_instruction(
        Op::Bin(BinOp::Xor),
        vec![wire_a, wire_b],
        wire_p,
    )?;

    // --- extract individual bits from g and p ---
    let (bld, g_bits) = extract_bits(bld, wire_g, N)?;
    let (bld, p_bits) = extract_bits(bld, wire_p, N)?;

    // --- prefix stage: apply each topology level at bit level ---
    let level_count = topology.level_count(N);
    let (bld, resolved_g, _resolved_p) = (0..level_count).try_fold(
        (bld, g_bits, p_bits),
        |(bld, g_in, p_in), level_idx| {
            apply_level(bld, &g_in, &p_in, topology, N, level_idx)
        },
    )?;

    // --- sum stage ---
    // s[0] = initial_p[0]
    // s[i] = resolved_g[i-1] XOR initial_p[i]  for i >= 1
    // carry = resolved_g[N-1]
    let (bld, initial_p) = extract_bits(bld, wire_p, N)?;
    let (bld, sum_bits) = (1..N).try_fold(
        (bld, vec![initial_p[0]]),
        |(bld, acc), i| -> Result<_, Error> {
            let (bld, s_i) = bld.with_wire(WireTy::Bit);
            let bld = bld.with_instruction(
                Op::Bin(BinOp::Xor),
                vec![resolved_g[i - 1], initial_p[i]],
                s_i,
            )?;
            Ok((bld, acc.into_iter().chain(core::iter::once(s_i)).collect()))
        },
    )?;

    // carry output
    let carry_wire = resolved_g[N - 1];

    // --- reassemble sum bits into Bits<N> ---
    let (bld, sum_word) = concat_bits(bld, &sum_bits)?;

    let graph = bld.build();
    Ok(CircuitArrow::from_raw_parts(
        graph,
        vec![wire_a, wire_b],
        vec![sum_word, carry_wire],
    ))
}

/// Extract N individual 1-bit wires from an N-bit wire via Slice ops.
fn extract_bits(
    bld: HdlGraphBuilder,
    source: WireId,
    n: usize,
) -> Result<(HdlGraphBuilder, Vec<WireId>), Error> {
    (0..n).try_fold((bld, Vec::with_capacity(n)), |(bld, acc), i| {
        let lo = u32::try_from(i).map_err(|_| Error::ZeroBitWidth)?;
        let (bld, bit_wire) = bld.with_wire(WireTy::Bit);
        let bld = bld.with_instruction(
            Op::Slice { lo, hi: lo + 1 },
            vec![source],
            bit_wire,
        )?;
        Ok((bld, acc.into_iter().chain(core::iter::once(bit_wire)).collect()))
    })
}

/// Concatenate N 1-bit wires into a single N-bit wire via a fold of
/// Concat ops.
fn concat_bits(
    bld: HdlGraphBuilder,
    bits: &[WireId],
) -> Result<(HdlGraphBuilder, WireId), Error> {
    bits.iter()
        .copied()
        .enumerate()
        .skip(1)
        .try_fold((bld, bits[0]), |(bld, acc), (i, bit)| {
            let low_width = u32::try_from(i).map_err(|_| Error::ZeroBitWidth)?;
            let (bld, cat) = bld.with_wire(WireTy::Bits(low_width + 1));
            let bld = bld.with_instruction(
                Op::Concat {
                    low_width,
                    high_width: 1,
                },
                vec![acc, bit],
                cat,
            )?;
            Ok((bld, cat))
        })
}

/// Apply one prefix level to the current g and p bit arrays.
///
/// For each column, dispatches on the topology's `ProcessorKind`:
/// - White: passthrough (reuse existing wires)
/// - Gray: `g_out = g | (p & g_prime)`, `p_out = p` (unchanged)
/// - Black: `g_out = g | (p & g_prime)`, `p_out = p & p_prime`
fn apply_level(
    bld: HdlGraphBuilder,
    g_in: &[WireId],
    p_in: &[WireId],
    topology: &impl Topology,
    width: usize,
    level_idx: usize,
) -> Result<(HdlGraphBuilder, Vec<WireId>, Vec<WireId>), Error> {
    let spec = topology.level_spec(width, level_idx)?;
    (0..width).try_fold(
        (bld, Vec::with_capacity(width), Vec::with_capacity(width)),
        |(bld, g_out, p_out), col| {
            let proc_kind = spec
                .processor_at(col)
                .ok_or(Error::ColumnOutOfBounds { column: col, width })?;
            let prime_col = spec
                .prime_source_at(col)
                .ok_or(Error::ColumnOutOfBounds { column: col, width })?;
            match proc_kind {
                ProcessorKind::White => Ok((
                    bld,
                    append(g_out, g_in[col]),
                    append(p_out, p_in[col]),
                )),
                ProcessorKind::Gray => {
                    let (bld, g_new) =
                        gray_generate(bld, g_in[col], p_in[col], g_in[prime_col])?;
                    Ok((bld, append(g_out, g_new), append(p_out, p_in[col])))
                }
                ProcessorKind::Black => {
                    let (bld, g_new) =
                        gray_generate(bld, g_in[col], p_in[col], g_in[prime_col])?;
                    let (bld, p_new) = bld.with_wire(WireTy::Bit);
                    let bld = bld.with_instruction(
                        Op::Bin(BinOp::And),
                        vec![p_in[col], p_in[prime_col]],
                        p_new,
                    )?;
                    Ok((bld, append(g_out, g_new), append(p_out, p_new)))
                }
            }
        },
    )
}

/// Gray/Black generate update: `g_out = g_in | (p_in & g_prime)`.
fn gray_generate(
    bld: HdlGraphBuilder,
    g_in: WireId,
    p_in: WireId,
    g_prime: WireId,
) -> Result<(HdlGraphBuilder, WireId), Error> {
    let (bld, p_and_gp) = bld.with_wire(WireTy::Bit);
    let bld = bld.with_instruction(
        Op::Bin(BinOp::And),
        vec![p_in, g_prime],
        p_and_gp,
    )?;
    let (bld, g_out) = bld.with_wire(WireTy::Bit);
    let bld = bld.with_instruction(
        Op::Bin(BinOp::Or),
        vec![g_in, p_and_gp],
        g_out,
    )?;
    Ok((bld, g_out))
}

fn append(mut v: Vec<WireId>, item: WireId) -> Vec<WireId> {
    v.push(item);
    v
}

const fn n_u32(n: usize) -> u32 {
    #[allow(clippy::cast_possible_truncation)]
    { n as u32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology::brent_kung::BrentKung;
    use crate::topology::kogge_stone::KoggeStone;
    use crate::topology::ripple_carry::RippleCarry;

    #[test]
    fn kogge_stone_8bit_builds() -> Result<(), Error> {
        let arrow = cpa_circuit::<8>(&KoggeStone)?;
        assert_eq!(arrow.inputs().len(), 2);
        assert_eq!(arrow.outputs().len(), 2);
        Ok(())
    }

    #[test]
    fn brent_kung_8bit_builds() -> Result<(), Error> {
        let arrow = cpa_circuit::<8>(&BrentKung)?;
        assert_eq!(arrow.inputs().len(), 2);
        assert_eq!(arrow.outputs().len(), 2);
        Ok(())
    }

    #[test]
    fn ripple_carry_8bit_builds() -> Result<(), Error> {
        let arrow = cpa_circuit::<8>(&RippleCarry)?;
        assert_eq!(arrow.inputs().len(), 2);
        assert_eq!(arrow.outputs().len(), 2);
        Ok(())
    }

    #[test]
    fn zero_width_is_error() {
        assert!(cpa_circuit::<0>(&KoggeStone).is_err());
    }
}
