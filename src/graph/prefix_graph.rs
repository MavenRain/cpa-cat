//! Linear-chain graph for the prefix tree.
//!
//! Vertex k represents the GP state after k levels of prefix processing.
//! Edge k represents level k of the prefix tree.  This mirrors
//! `PipelineGraph` from dsp-cat: a linear chain where each edge is
//! one processing stage.

use comp_cat_rs::collapse::free_category::{Edge, FreeCategoryError, Graph, Path, Vertex};

/// A linear-chain graph with `level_count` edges.
///
/// Vertex k = GP state boundary after k prefix levels.
/// Edge k = the k-th prefix level.
///
/// # Examples
///
/// ```
/// use cpa_cat::graph::prefix_graph::PrefixGraph;
/// use comp_cat_rs::collapse::free_category::Graph;
///
/// let g = PrefixGraph::new(4);
/// assert_eq!(g.vertex_count(), 5);
/// assert_eq!(g.edge_count(), 4);
/// ```
#[derive(Debug, Clone)]
pub struct PrefixGraph {
    level_count: usize,
}

impl PrefixGraph {
    /// Create a prefix graph with the given number of levels.
    #[must_use]
    pub const fn new(level_count: usize) -> Self {
        Self { level_count }
    }

    /// The number of levels (edges) in this prefix tree.
    #[must_use]
    pub const fn level_count(&self) -> usize {
        self.level_count
    }
}

impl Graph for PrefixGraph {
    fn vertex_count(&self) -> usize {
        self.level_count + 1
    }

    fn edge_count(&self) -> usize {
        self.level_count
    }

    fn source(&self, edge: Edge) -> Result<Vertex, FreeCategoryError> {
        if edge.index() < self.level_count {
            Ok(Vertex::new(edge.index()))
        } else {
            Err(FreeCategoryError::EdgeOutOfBounds {
                edge,
                count: self.level_count,
            })
        }
    }

    fn target(&self, edge: Edge) -> Result<Vertex, FreeCategoryError> {
        if edge.index() < self.level_count {
            Ok(Vertex::new(edge.index() + 1))
        } else {
            Err(FreeCategoryError::EdgeOutOfBounds {
                edge,
                count: self.level_count,
            })
        }
    }
}

/// Build the full prefix path through all levels.
///
/// # Errors
///
/// Returns a [`FreeCategoryError`] if path construction fails.
///
/// # Examples
///
/// ```
/// use cpa_cat::graph::prefix_graph::{PrefixGraph, full_prefix_path};
///
/// let g = PrefixGraph::new(5);
/// let path = full_prefix_path(&g).ok();
/// assert_eq!(path.map(|p| p.len()), Some(5));
/// ```
pub fn full_prefix_path(graph: &PrefixGraph) -> Result<Path, FreeCategoryError> {
    (0..graph.level_count())
        .map(|k| Path::singleton(graph, Edge::new(k)))
        .try_fold(Path::identity(Vertex::new(0)), |acc, edge_path| {
            acc.compose(edge_path?)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_levels_has_one_vertex() {
        let g = PrefixGraph::new(0);
        assert_eq!(g.vertex_count(), 1);
        assert_eq!(g.edge_count(), 0);
    }

    #[test]
    fn edge_connects_adjacent_vertices() -> Result<(), FreeCategoryError> {
        let g = PrefixGraph::new(5);
        (0..5).try_for_each(|k| {
            let s = g.source(Edge::new(k))?;
            let t = g.target(Edge::new(k))?;
            assert_eq!(s.index(), k);
            assert_eq!(t.index(), k + 1);
            Ok(())
        })
    }

    #[test]
    fn out_of_bounds_edge_is_error() {
        let g = PrefixGraph::new(3);
        assert!(g.source(Edge::new(3)).is_err());
        assert!(g.target(Edge::new(5)).is_err());
    }

    #[test]
    fn full_path_spans_all_levels() -> Result<(), FreeCategoryError> {
        let g = PrefixGraph::new(4);
        let path = full_prefix_path(&g)?;
        assert_eq!(path.source().index(), 0);
        assert_eq!(path.target().index(), 4);
        assert_eq!(path.len(), 4);
        Ok(())
    }

    #[test]
    fn empty_graph_full_path_is_identity() -> Result<(), FreeCategoryError> {
        let g = PrefixGraph::new(0);
        let path = full_prefix_path(&g)?;
        assert!(path.is_identity());
        Ok(())
    }
}
