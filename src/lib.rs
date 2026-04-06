//! Carry-propagate adder built on comp-cat-rs and hdl-cat.
//!
//! This crate implements parallel prefix adders (Kogge-Stone,
//! Brent-Kung, ripple-carry) using the free category framework
//! from [`comp_cat_rs`].  The prefix network is modeled as a
//! linear-chain graph where each edge represents one level of
//! the prefix tree, and the
//! [`interpret`](comp_cat_rs::collapse::free_category::interpret)
//! function composes level descriptors along the path.
//!
//! Hardware bit types are provided by [`hdl_cat_bits`] (`Bits<N>`).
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
//! The same topology can also be lowered to a gate-level circuit
//! via the [`circuit`] module, which builds an hdl-cat
//! [`CircuitArrow`](hdl_cat_circuit::CircuitArrow).  From there:
//!
//! - **Simulation**: [`circuit::sim::cpa_simulate`] interprets the
//!   IR graph to verify gate-level correctness.
//! - **Verilog emission**: [`circuit::verilog::cpa_verilog`] emits
//!   a synthesizable `SystemVerilog` module for FPGA or ASIC targets.
//!
//! # Examples
//!
//! Categorical evaluation:
//!
//! ```
//! use cpa_cat::evaluate::cpa::cpa_add;
//! use cpa_cat::topology::kogge_stone::KoggeStone;
//! use hdl_cat_bits::Bits;
//!
//! let result = cpa_add(Bits::<8>::new_wrapping(42), Bits::<8>::new_wrapping(58), &KoggeStone).ok();
//! assert_eq!(result.map(|r| r.to_wide_value()), Some(100));
//! ```
//!
//! Gate-level simulation:
//!
//! ```
//! use cpa_cat::circuit::sim::cpa_simulate;
//! use cpa_cat::topology::kogge_stone::KoggeStone;
//! use hdl_cat_bits::Bits;
//!
//! let result = cpa_simulate(
//!     Bits::<8>::new_wrapping(42),
//!     Bits::<8>::new_wrapping(58),
//!     &KoggeStone,
//! );
//! assert_eq!(result.ok().map(|r| r.to_wide_value()), Some(100));
//! ```
//!
//! Verilog emission:
//!
//! ```
//! use cpa_cat::circuit::verilog::cpa_verilog;
//! use cpa_cat::error::Error;
//! use cpa_cat::topology::kogge_stone::KoggeStone;
//!
//! let verilog = cpa_verilog::<8>("cpa_ks_8", &KoggeStone)
//!     .flat_map(|m| m.render().map_error(Error::from));
//! assert!(verilog.run().is_ok());
//! ```

pub mod circuit;
pub mod error;
pub mod evaluate;
pub mod gp;
pub mod graph;
pub mod interpret;
pub mod level;
pub mod processor;
pub mod topology;
