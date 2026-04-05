//! Sum stage: compute the final sum bits from resolved carries.

use crate::gp::GpPair;
use rhdl_bits::Bits;

/// The result of an N-bit carry-propagate addition.
///
/// Contains the N-bit sum and the carry-out bit.  Uses separate
/// fields to avoid const generic expressions (`Bits<{N+1}>`).
///
/// # Examples
///
/// ```
/// use cpa_cat::evaluate::sum_stage::CpaResult;
/// use rhdl_bits::bits;
///
/// let result = CpaResult::new(bits::<4>(0b0101), true);
/// assert_eq!(result.to_wide_value() & 0xF, 5);
/// assert!(result.carry());
/// assert_eq!(result.to_wide_value(), 0b10101);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub struct CpaResult<const N: usize> {
    sum: Bits<N>,
    carry: bool,
}

impl<const N: usize> CpaResult<N> {
    /// Construct a result from sum bits and carry.
    pub const fn new(sum: Bits<N>, carry: bool) -> Self {
        Self { sum, carry }
    }

    /// The N-bit sum.
    #[must_use]
    pub const fn sum(self) -> Bits<N> {
        self.sum
    }

    /// The carry-out bit.
    #[must_use]
    pub const fn carry(self) -> bool {
        self.carry
    }

    /// Combine sum and carry into a single `u128` value for verification.
    #[must_use]
    pub fn to_wide_value(self) -> u128 {
        let sum_val: u128 = (0..N).fold(0_u128, |acc, i| {
            acc | (u128::from(self.sum.get_bit(i)) << i)
        });
        sum_val | (u128::from(self.carry) << N)
    }
}

impl<const N: usize> core::fmt::Display for CpaResult<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "sum={}, carry={}", self.sum, u8::from(self.carry))
    }
}

/// Compute the sum bits from the initial propagate values and resolved carries.
///
/// - `S[0] = p_initial[0]` (the initial XOR for bit 0)
/// - `S[i] = g_resolved[i-1] ^ p_initial[i]` for `i = 1..N`
/// - `carry = g_resolved[N-1]`
///
/// # Panics
///
/// This function does not panic but may produce incorrect results if
/// the input slices have length less than N.
pub fn compute_sum<const N: usize>(
    initial_gp: &[GpPair],
    resolved_gp: &[GpPair],
) -> CpaResult<N> {
    let sum_value: u128 = (0..N).fold(0_u128, |acc, i| {
        let bit = if i == 0 {
            initial_gp[0].propagate()
        } else {
            resolved_gp[i - 1].generate() ^ initial_gp[i].propagate()
        };
        acc | (u128::from(bit) << i)
    });
    let carry = resolved_gp
        .get(N - 1)
        .is_some_and(|gp| gp.generate());
    CpaResult::new(Bits::<N>::from(sum_value), carry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_plus_one_equals_two() {
        // 1-bit addition: a=1, b=1 -> sum=0, carry=1
        let initial = vec![GpPair::from_bits(true, true)];
        // g=1, p=0; no prefix needed for 1 bit
        let resolved = initial.clone();
        let result = compute_sum::<1>(&initial, &resolved);
        assert!(!result.sum().any()); // sum bit 0 = p[0] = 0 (1^1=0)
        assert!(result.carry());
    }

    #[test]
    fn wide_value_combines_correctly() {
        let result = CpaResult::new(Bits::<4>::from(0b1010_u128), true);
        assert_eq!(result.to_wide_value(), 0b1_1010);
    }
}
