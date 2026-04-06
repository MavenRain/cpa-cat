//! Single project-wide error type.

use comp_cat_rs::collapse::free_category::FreeCategoryError;

/// All errors produced by the cpa-cat crate.
#[derive(Debug)]
pub enum Error {
    /// Graph construction or traversal error from comp-cat-rs.
    Graph(FreeCategoryError),

    /// Error from hdl-cat (circuit, IR, simulation, Verilog).
    HdlCat(hdl_cat_error::Error),

    /// Topology level index out of bounds.
    LevelOutOfBounds {
        /// The requested level.
        level: usize,
        /// The total number of levels.
        count: usize,
    },

    /// Column index out of bounds for the given bit width.
    ColumnOutOfBounds {
        /// The requested column.
        column: usize,
        /// The operand bit width.
        width: usize,
    },

    /// [`LevelSpec`](crate::level::LevelSpec) construction:
    /// processors and prime sources have different lengths.
    LevelSpecLengthMismatch {
        /// Length of the processors slice.
        processors_len: usize,
        /// Length of the prime sources slice.
        prime_sources_len: usize,
    },

    /// Bit width must be positive.
    ZeroBitWidth,

    /// A topology produced a prime source index that exceeds the bit width.
    InvalidPrimeSource {
        /// The level where the invalid prime source was found.
        level: usize,
        /// The column with the invalid prime source.
        column: usize,
        /// The out-of-range prime source index.
        prime_source: usize,
        /// The operand bit width.
        width: usize,
    },
}

impl From<FreeCategoryError> for Error {
    fn from(e: FreeCategoryError) -> Self {
        Self::Graph(e)
    }
}

impl From<hdl_cat_error::Error> for Error {
    fn from(e: hdl_cat_error::Error) -> Self {
        Self::HdlCat(e)
    }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Graph(e) => write!(f, "graph error: {e}"),
            Self::HdlCat(e) => write!(f, "hdl-cat error: {e}"),
            Self::LevelOutOfBounds { level, count } => {
                write!(f, "level {level} out of bounds (count: {count})")
            }
            Self::ColumnOutOfBounds { column, width } => {
                write!(f, "column {column} out of bounds (width: {width})")
            }
            Self::LevelSpecLengthMismatch {
                processors_len,
                prime_sources_len,
            } => write!(
                f,
                "level spec length mismatch: {processors_len} processors vs {prime_sources_len} prime sources"
            ),
            Self::ZeroBitWidth => write!(f, "bit width must be positive"),
            Self::InvalidPrimeSource {
                level,
                column,
                prime_source,
                width,
            } => write!(
                f,
                "invalid prime source {prime_source} at level {level}, column {column} (width: {width})"
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Graph(e) => Some(e),
            Self::HdlCat(e) => Some(e),
            Self::LevelOutOfBounds { .. }
            | Self::ColumnOutOfBounds { .. }
            | Self::LevelSpecLengthMismatch { .. }
            | Self::ZeroBitWidth
            | Self::InvalidPrimeSource { .. } => None,
        }
    }
}
