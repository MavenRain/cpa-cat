//! Property-based correctness tests for all topologies.

use cpa_cat::evaluate::cpa::cpa_add;
use cpa_cat::evaluate::sum_stage::CpaResult;
use cpa_cat::topology::brent_kung::BrentKung;
use cpa_cat::topology::kogge_stone::KoggeStone;
use cpa_cat::topology::ripple_carry::RippleCarry;
use hdl_cat_bits::Bits;
use proptest::prelude::*;

/// Reference addition: compute a + b as u128 and compare.
const fn reference_add(a: u128, b: u128, width: usize) -> u128 {
    let mask = (1_u128 << width) - 1;
    (a & mask) + (b & mask)
}

// --- Kogge-Stone ---

proptest! {
    #[test]
    fn kogge_stone_8bit_matches_reference(a in 0_u128..256, b in 0_u128..256) {
        let result = cpa_add(Bits::<8>::new_wrapping(a), Bits::<8>::new_wrapping(b), &KoggeStone)
            .ok()
            .map(CpaResult::to_wide_value);
        prop_assert_eq!(result, Some(reference_add(a, b, 8)));
    }

    #[test]
    fn kogge_stone_16bit_matches_reference(a in 0_u128..65536, b in 0_u128..65536) {
        let result = cpa_add(Bits::<16>::new_wrapping(a), Bits::<16>::new_wrapping(b), &KoggeStone)
            .ok()
            .map(CpaResult::to_wide_value);
        prop_assert_eq!(result, Some(reference_add(a, b, 16)));
    }

    #[test]
    fn kogge_stone_4bit_matches_reference(a in 0_u128..16, b in 0_u128..16) {
        let result = cpa_add(Bits::<4>::new_wrapping(a), Bits::<4>::new_wrapping(b), &KoggeStone)
            .ok()
            .map(CpaResult::to_wide_value);
        prop_assert_eq!(result, Some(reference_add(a, b, 4)));
    }
}

// --- Brent-Kung ---

proptest! {
    #[test]
    fn brent_kung_8bit_matches_reference(a in 0_u128..256, b in 0_u128..256) {
        let result = cpa_add(Bits::<8>::new_wrapping(a), Bits::<8>::new_wrapping(b), &BrentKung)
            .ok()
            .map(CpaResult::to_wide_value);
        prop_assert_eq!(result, Some(reference_add(a, b, 8)));
    }

    #[test]
    fn brent_kung_16bit_matches_reference(a in 0_u128..65536, b in 0_u128..65536) {
        let result = cpa_add(Bits::<16>::new_wrapping(a), Bits::<16>::new_wrapping(b), &BrentKung)
            .ok()
            .map(CpaResult::to_wide_value);
        prop_assert_eq!(result, Some(reference_add(a, b, 16)));
    }
}

// --- Ripple-Carry ---

proptest! {
    #[test]
    fn ripple_carry_8bit_matches_reference(a in 0_u128..256, b in 0_u128..256) {
        let result = cpa_add(Bits::<8>::new_wrapping(a), Bits::<8>::new_wrapping(b), &RippleCarry)
            .ok()
            .map(CpaResult::to_wide_value);
        prop_assert_eq!(result, Some(reference_add(a, b, 8)));
    }
}

// --- Cross-topology agreement ---

proptest! {
    #[test]
    fn all_topologies_agree_8bit(a in 0_u128..256, b in 0_u128..256) {
        let ks = cpa_add(Bits::<8>::new_wrapping(a), Bits::<8>::new_wrapping(b), &KoggeStone)
            .ok().map(CpaResult::to_wide_value);
        let bk = cpa_add(Bits::<8>::new_wrapping(a), Bits::<8>::new_wrapping(b), &BrentKung)
            .ok().map(CpaResult::to_wide_value);
        let rc = cpa_add(Bits::<8>::new_wrapping(a), Bits::<8>::new_wrapping(b), &RippleCarry)
            .ok().map(CpaResult::to_wide_value);
        prop_assert_eq!(ks, bk);
        prop_assert_eq!(bk, rc);
    }
}
