//! GP stage: compute generate/propagate pairs from input operands.

use crate::gp::GpPair;
use rhdl_bits::Bits;

/// Compute the initial generate/propagate pairs for an N-bit addition.
///
/// For each bit position i: `g[i] = a[i] & b[i]`, `p[i] = a[i] ^ b[i]`.
///
/// # Examples
///
/// ```
/// use cpa_cat::evaluate::gp_stage::compute_gp;
/// use rhdl_bits::bits;
///
/// let gp = compute_gp(bits::<4>(0b1010), bits::<4>(0b0110));
/// assert_eq!(gp.len(), 4);
/// // bit 1: a=1, b=1 -> g=1, p=0
/// assert!(gp[1].generate());
/// assert!(!gp[1].propagate());
/// ```
#[must_use]
pub fn compute_gp<const N: usize>(a: Bits<N>, b: Bits<N>) -> Vec<GpPair> {
    (0..N)
        .map(|i| GpPair::from_bits(a.get_bit(i), b.get_bit(i)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rhdl_bits::bits;

    #[test]
    fn gp_length_matches_width() {
        let gp = compute_gp(bits::<8>(0), bits::<8>(0));
        assert_eq!(gp.len(), 8);
    }

    #[test]
    fn zero_plus_zero_all_zero_gp() {
        let gp = compute_gp(bits::<4>(0), bits::<4>(0));
        assert!(gp.iter().all(|p| !p.generate() && !p.propagate()));
    }

    #[test]
    fn matching_ones_generate() {
        let gp = compute_gp(bits::<4>(0b1111), bits::<4>(0b1111));
        assert!(gp.iter().all(|p| p.generate() && !p.propagate()));
    }

    #[test]
    fn complementary_bits_propagate() {
        let gp = compute_gp(bits::<4>(0b1010), bits::<4>(0b0101));
        assert!(gp.iter().all(|p| !p.generate() && p.propagate()));
    }
}
