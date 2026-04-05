//! Carry-propagate adder built on comp-cat-rs and RHDL.
//!
//! This crate implements parallel prefix adders (Kogge-Stone,
//! Brent-Kung, ripple-carry) using the free category framework
//! from [`comp_cat_rs`].  The prefix network is modeled as a
//! linear-chain graph where each edge represents one level of
//! the prefix tree, and the
//! [`interpret`](comp_cat_rs::collapse::free_category::interpret)
//! function composes level descriptors along the path.
//!
//! Hardware bit types are provided by [`rhdl_bits`] (`Bits<N>`).
//!
//! # Architecture
//!
//! ```text
//! Topology -> PrefixGraph + CpaMorphism
//!          -> full_prefix_path (build Path through all levels)
//!          -> interpret (compose PrefixDescriptor along path)
//!          -> evaluate with (a, b) inputs
//!          -> CpaResult<N>
//! ```
//!
//! # Examples
//!
//! ```
//! use cpa_cat::evaluate::cpa::cpa_add;
//! use cpa_cat::topology::kogge_stone::KoggeStone;
//! use rhdl_bits::bits;
//!
//! let result = cpa_add(bits::<8>(42), bits::<8>(58), &KoggeStone).ok();
//! assert_eq!(result.map(|r| r.to_wide_value()), Some(100));
//! ```

pub mod error;
pub mod evaluate;
pub mod gp;
pub mod graph;
pub mod interpret;
pub mod level;
pub mod processor;
pub mod topology;
