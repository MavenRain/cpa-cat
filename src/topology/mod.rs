//! Prefix tree topology definitions.
//!
//! A [`Topology`] describes the structure of a parallel prefix network:
//! how many levels it has and which processors are placed at each
//! `(level, column)` position.

pub mod brent_kung;
pub mod kogge_stone;
pub mod ripple_carry;

use crate::error::Error;
use crate::level::LevelSpec;

/// A prefix tree topology for an N-bit carry-propagate adder.
///
/// Implementations produce [`LevelSpec`] values that define the
/// processor layout for each level of the prefix tree.  Different
/// topologies trade off depth (latency) against area (cell count).
pub trait Topology {
    /// The number of prefix levels (rows) for the given bit width.
    fn level_count(&self, width: usize) -> usize;

    /// The specification for a given level (row index).
    ///
    /// # Errors
    ///
    /// Returns an error if the level is out of bounds or the width
    /// is invalid.
    fn level_spec(&self, width: usize, level: usize) -> Result<LevelSpec, Error>;
}
