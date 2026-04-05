//! Level specification for one row of the prefix network.
//!
//! A [`LevelSpec`] maps each column to its processor kind and the
//! column index that feeds the "prime" input.

use crate::error::Error;
use crate::gp::GpPair;
use crate::processor::ProcessorKind;

/// Specification of one level (row) of the prefix network.
///
/// For each column index, stores the [`ProcessorKind`] and the column
/// that feeds the "prime" input to that processor.
///
/// # Examples
///
/// ```
/// use cpa_cat::level::LevelSpec;
/// use cpa_cat::processor::ProcessorKind;
///
/// // A 4-bit level: col 0 is White, cols 1-3 are Black with prime = col - 1
/// let spec = LevelSpec::new(
///     vec![ProcessorKind::White, ProcessorKind::Gray, ProcessorKind::Black, ProcessorKind::Black],
///     vec![0, 0, 1, 2],
/// );
/// assert!(spec.is_ok());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct LevelSpec {
    processors: Vec<ProcessorKind>,
    prime_sources: Vec<usize>,
}

impl LevelSpec {
    /// Construct a level spec from processors and prime source columns.
    ///
    /// # Errors
    ///
    /// Returns [`Error::LevelSpecLengthMismatch`] if the two slices
    /// have different lengths.
    pub fn new(processors: Vec<ProcessorKind>, prime_sources: Vec<usize>) -> Result<Self, Error> {
        if processors.len() == prime_sources.len() {
            Ok(Self {
                processors,
                prime_sources,
            })
        } else {
            Err(Error::LevelSpecLengthMismatch {
                processors_len: processors.len(),
                prime_sources_len: prime_sources.len(),
            })
        }
    }

    /// The bit width (number of columns) of this level.
    #[must_use]
    pub const fn width(&self) -> usize {
        self.processors.len()
    }

    /// The processor kind at the given column.
    #[must_use]
    pub fn processor_at(&self, col: usize) -> Option<ProcessorKind> {
        self.processors.get(col).copied()
    }

    /// The prime source column for the given column.
    #[must_use]
    pub fn prime_source_at(&self, col: usize) -> Option<usize> {
        self.prime_sources.get(col).copied()
    }

    /// Apply this level to a GP array, producing a new GP array.
    ///
    /// For each column, the processor is applied to the column's own
    /// GP pair and the GP pair at the prime source column.
    #[must_use]
    pub fn apply(&self, gp: &[GpPair]) -> Vec<GpPair> {
        self.processors
            .iter()
            .zip(self.prime_sources.iter())
            .enumerate()
            .map(|(col, (proc_kind, &prime_col))| {
                let own = gp[col];
                let prime = gp[prime_col];
                proc_kind.apply(own, prime)
            })
            .collect()
    }
}

impl core::fmt::Display for LevelSpec {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let procs: String = self.processors.iter().map(std::string::ToString::to_string).collect();
        write!(f, "[{procs}]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_mismatch_is_error() {
        let result = LevelSpec::new(
            vec![ProcessorKind::White],
            vec![0, 1],
        );
        assert!(result.is_err());
    }

    #[test]
    fn width_matches_processor_count() -> Result<(), Error> {
        let spec = LevelSpec::new(
            vec![ProcessorKind::White, ProcessorKind::Gray, ProcessorKind::Black],
            vec![0, 0, 1],
        )?;
        assert_eq!(spec.width(), 3);
        Ok(())
    }

    #[test]
    fn apply_white_is_passthrough() -> Result<(), Error> {
        let spec = LevelSpec::new(
            vec![ProcessorKind::White, ProcessorKind::White],
            vec![0, 0],
        )?;
        let gp = vec![GpPair::new(true, false), GpPair::new(false, true)];
        assert_eq!(spec.apply(&gp), gp);
        Ok(())
    }

    #[test]
    fn apply_gray_resolves_carry() -> Result<(), Error> {
        let spec = LevelSpec::new(
            vec![ProcessorKind::White, ProcessorKind::Gray],
            vec![0, 0],
        )?;
        let gp = vec![
            GpPair::new(true, false),
            GpPair::new(false, true),
        ];
        let result = spec.apply(&gp);
        assert!(result[1].generate());
        Ok(())
    }
}
