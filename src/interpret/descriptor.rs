//! Prefix level descriptors with associative composition.
//!
//! [`PrefixDescriptor`] is the `Morphism` type produced by
//! [`GraphMorphism::map_edge`](comp_cat_rs::collapse::free_category::GraphMorphism::map_edge)
//! and composed via
//! [`interpret`](comp_cat_rs::collapse::free_category::interpret).

use crate::gp::GpPair;
use crate::level::LevelSpec;

/// Descriptor for a single prefix level or a composed sub-tree.
///
/// Composition is associative with [`Identity`](Self::Identity) as the
/// neutral element, following the same pattern as
/// `DspBlockDescriptor` in dsp-cat.
///
/// # Examples
///
/// ```
/// use cpa_cat::interpret::descriptor::PrefixDescriptor;
/// use cpa_cat::level::LevelSpec;
/// use cpa_cat::processor::ProcessorKind;
///
/// let spec = LevelSpec::new(
///     vec![ProcessorKind::White, ProcessorKind::Gray],
///     vec![0, 0],
/// ).ok();
/// let a = spec.map(|s| PrefixDescriptor::level(0, s));
/// assert_eq!(a.map(|d| d.level_count()), Some(1));
/// ```
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub enum PrefixDescriptor {
    /// Identity (passthrough, no processing).
    Identity,

    /// A single prefix level.
    Level {
        /// The level (row) index in the prefix tree.
        level_index: usize,
        /// The processor/wiring specification for this level.
        spec: LevelSpec,
    },

    /// A composed sequence of prefix level descriptors.
    Composed(Vec<Self>),
}

impl PrefixDescriptor {
    /// The identity descriptor (passthrough).
    pub const fn identity() -> Self {
        Self::Identity
    }

    /// Construct a single-level descriptor.
    pub const fn level(level_index: usize, spec: LevelSpec) -> Self {
        Self::Level { level_index, spec }
    }

    /// Compose two descriptors sequentially.
    ///
    /// Associative with [`Identity`](Self::Identity) as neutral element.
    pub fn compose(self, other: Self) -> Self {
        match (self, other) {
            (Self::Identity, b) => b,
            (a, Self::Identity) => a,
            (Self::Composed(a), Self::Composed(b)) => {
                Self::Composed(a.into_iter().chain(b).collect())
            }
            (Self::Composed(a), b) => {
                Self::Composed(a.into_iter().chain(std::iter::once(b)).collect())
            }
            (a, Self::Composed(b)) => {
                Self::Composed(std::iter::once(a).chain(b).collect())
            }
            (a, b) => Self::Composed(vec![a, b]),
        }
    }

    /// The number of non-identity levels in this descriptor.
    #[must_use]
    pub fn level_count(&self) -> usize {
        match self {
            Self::Identity => 0,
            Self::Composed(levels) => levels.iter().map(Self::level_count).sum(),
            Self::Level { .. } => 1,
        }
    }

    /// Iterate over the leaf (non-Composed, non-Identity) level descriptors.
    #[must_use]
    pub fn singles(&self) -> Vec<&Self> {
        match self {
            Self::Identity => vec![],
            Self::Composed(levels) => levels.iter().flat_map(Self::singles).collect(),
            other @ Self::Level { .. } => vec![other],
        }
    }

    /// Apply this descriptor to a GP array, returning the transformed array.
    ///
    /// Dispatches on the structure: identity passes through, a single
    /// level applies its spec, and composed descriptors fold sequentially.
    #[must_use]
    pub fn evaluate(&self, gp: &[GpPair]) -> Vec<GpPair> {
        match self {
            Self::Identity => gp.to_vec(),
            Self::Level { spec, .. } => spec.apply(gp),
            Self::Composed(levels) => {
                levels
                    .iter()
                    .fold(gp.to_vec(), |state, desc| desc.evaluate(&state))
            }
        }
    }
}

impl core::fmt::Display for PrefixDescriptor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Identity => write!(f, "Identity"),
            Self::Level { level_index, spec } => {
                write!(f, "Level({level_index}: {spec})")
            }
            Self::Composed(levels) => {
                write!(f, "Composed({} levels)", levels.len())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::processor::ProcessorKind;

    use crate::error::Error;

    fn two_bit_gray_spec() -> Result<LevelSpec, Error> {
        LevelSpec::new(
            vec![ProcessorKind::White, ProcessorKind::Gray],
            vec![0, 0],
        )
    }

    #[test]
    fn identity_is_neutral_left() -> Result<(), Error> {
        let d = PrefixDescriptor::level(0, two_bit_gray_spec()?);
        let composed = PrefixDescriptor::identity().compose(d.clone());
        assert_eq!(composed, d);
        Ok(())
    }

    #[test]
    fn identity_is_neutral_right() -> Result<(), Error> {
        let d = PrefixDescriptor::level(0, two_bit_gray_spec()?);
        let composed = d.clone().compose(PrefixDescriptor::identity());
        assert_eq!(composed, d);
        Ok(())
    }

    #[test]
    fn compose_two_singles() -> Result<(), Error> {
        let a = PrefixDescriptor::level(0, two_bit_gray_spec()?);
        let b = PrefixDescriptor::level(1, two_bit_gray_spec()?);
        let composed = a.compose(b);
        assert_eq!(composed.level_count(), 2);
        Ok(())
    }

    #[test]
    fn compose_is_associative_in_level_count() -> Result<(), Error> {
        let a = PrefixDescriptor::level(0, two_bit_gray_spec()?);
        let b = PrefixDescriptor::level(1, two_bit_gray_spec()?);
        let c = PrefixDescriptor::level(2, two_bit_gray_spec()?);

        let left = a.clone().compose(b.clone()).compose(c.clone());
        let right = a.compose(b.compose(c));
        assert_eq!(left.level_count(), right.level_count());
        assert_eq!(left.level_count(), 3);
        Ok(())
    }

    #[test]
    fn singles_flattens_composed() -> Result<(), Error> {
        let a = PrefixDescriptor::level(0, two_bit_gray_spec()?);
        let b = PrefixDescriptor::level(1, two_bit_gray_spec()?);
        let c = PrefixDescriptor::level(2, two_bit_gray_spec()?);
        let composed = a.compose(b).compose(c);
        assert_eq!(composed.singles().len(), 3);
        Ok(())
    }

    #[test]
    fn identity_level_count_is_zero() {
        assert_eq!(PrefixDescriptor::identity().level_count(), 0);
    }

    #[test]
    fn evaluate_identity_is_passthrough() {
        let gp = vec![GpPair::new(true, false), GpPair::new(false, true)];
        assert_eq!(PrefixDescriptor::identity().evaluate(&gp), gp);
    }
}
