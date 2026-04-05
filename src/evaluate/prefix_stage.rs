//! Prefix stage: evaluate the composed [`PrefixDescriptor`] on a GP array.

use crate::gp::GpPair;
use crate::interpret::descriptor::PrefixDescriptor;

/// Evaluate the prefix descriptor on an initial GP array.
///
/// Delegates to [`PrefixDescriptor::evaluate`], which folds the
/// descriptor's levels sequentially over the GP state.
#[must_use]
pub fn evaluate_prefix(initial: &[GpPair], descriptor: &PrefixDescriptor) -> Vec<GpPair> {
    descriptor.evaluate(initial)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::LevelSpec;
    use crate::processor::ProcessorKind;

    #[test]
    fn identity_is_passthrough() {
        let gp = vec![GpPair::new(true, false), GpPair::new(false, true)];
        let result = evaluate_prefix(&gp, &PrefixDescriptor::identity());
        assert_eq!(result, gp);
    }

    #[test]
    fn single_gray_resolves_carry_chain() -> Result<(), crate::error::Error> {
        // Bit 0 generates, bit 1 propagates.
        // After one Gray level (col 1 prime from col 0), bit 1 should generate.
        let gp = vec![
            GpPair::new(true, false),  // g=1, p=0
            GpPair::new(false, true),  // g=0, p=1
        ];
        let spec = LevelSpec::new(
            vec![ProcessorKind::White, ProcessorKind::Gray],
            vec![0, 0],
        )?;
        let desc = PrefixDescriptor::level(0, spec);
        let result = evaluate_prefix(&gp, &desc);
        assert!(result[1].generate());
        Ok(())
    }
}
