//! Graph morphism mapping the prefix graph into level descriptors.
//!
//! This is the bridge between the categorical prefix topology and
//! the concrete level specifications.  The
//! [`interpret`](comp_cat_rs::collapse::free_category::interpret)
//! function uses this morphism to compose the full prefix descriptor.

use comp_cat_rs::collapse::free_category::{Edge, GraphMorphism, Vertex};

use crate::error::Error;
use crate::graph::prefix_graph::PrefixGraph;
use crate::interpret::descriptor::PrefixDescriptor;
use crate::topology::Topology;

/// Maps the prefix graph vertices to bit widths and edges to
/// level descriptors.
///
/// # Examples
///
/// ```
/// use cpa_cat::graph::prefix_graph::{PrefixGraph, full_prefix_path};
/// use cpa_cat::interpret::morphism::CpaMorphism;
/// use cpa_cat::interpret::descriptor::PrefixDescriptor;
/// use cpa_cat::topology::kogge_stone::KoggeStone;
/// use comp_cat_rs::collapse::free_category::interpret;
///
/// let topo = KoggeStone;
/// let width = 4;
/// let morphism = CpaMorphism::new(&topo, width);
/// let graph = PrefixGraph::new(2);
/// let path = full_prefix_path(&graph).ok();
/// let desc = path.map(|p| interpret::<PrefixGraph, _>(
///     &morphism,
///     &p,
///     |_| PrefixDescriptor::identity(),
///     PrefixDescriptor::compose,
/// ));
/// assert_eq!(desc.map(|d| d.level_count()), Some(2));
/// ```
#[derive(Debug, Clone)]
pub struct CpaMorphism<'a, T: Topology> {
    topology: &'a T,
    width: usize,
}

impl<'a, T: Topology> CpaMorphism<'a, T> {
    /// Create a new morphism for the given topology and bit width.
    #[must_use]
    pub const fn new(topology: &'a T, width: usize) -> Self {
        Self { topology, width }
    }
}

impl<T: Topology> GraphMorphism<PrefixGraph> for CpaMorphism<'_, T> {
    /// The object type: the operand bit width at each boundary.
    type Object = usize;

    /// The morphism type: a prefix level descriptor.
    type Morphism = PrefixDescriptor;

    fn map_vertex(&self, _v: Vertex) -> usize {
        self.width
    }

    fn map_edge(&self, e: Edge) -> PrefixDescriptor {
        self.topology
            .level_spec(self.width, e.index())
            .map_or_else(|_| PrefixDescriptor::identity(), |spec| {
                PrefixDescriptor::level(e.index(), spec)
            })
    }
}

/// Build the interpreted prefix descriptor for the given topology and width.
///
/// Constructs the [`PrefixGraph`], builds the full path, creates the
/// [`CpaMorphism`], and calls [`comp_cat_rs::collapse::free_category::interpret`] to produce the composed
/// [`PrefixDescriptor`].
///
/// # Errors
///
/// Returns an error if graph or path operations fail, or if the width is zero.
pub fn build_prefix_descriptor<T: Topology>(
    topology: &T,
    width: usize,
) -> Result<PrefixDescriptor, Error> {
    if width == 0 {
        Err(Error::ZeroBitWidth)?;
    }
    let level_count = topology.level_count(width);
    let graph = PrefixGraph::new(level_count);
    let path = crate::graph::prefix_graph::full_prefix_path(&graph)?;
    let morphism = CpaMorphism::new(topology, width);
    Ok(comp_cat_rs::collapse::free_category::interpret::<
        PrefixGraph,
        _,
    >(
        &morphism,
        &path,
        |_| PrefixDescriptor::identity(),
        PrefixDescriptor::compose,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology::kogge_stone::KoggeStone;

    #[test]
    fn build_kogge_stone_4bit() -> Result<(), Error> {
        let desc = build_prefix_descriptor(&KoggeStone, 4)?;
        assert_eq!(desc.level_count(), 2);
        Ok(())
    }

    #[test]
    fn build_kogge_stone_16bit() -> Result<(), Error> {
        let desc = build_prefix_descriptor(&KoggeStone, 16)?;
        assert_eq!(desc.level_count(), 4);
        Ok(())
    }

    #[test]
    fn zero_width_is_error() {
        assert!(build_prefix_descriptor(&KoggeStone, 0).is_err());
    }
}
