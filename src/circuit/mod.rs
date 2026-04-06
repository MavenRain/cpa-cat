//! Gate-level circuit representation, simulation, and Verilog emission.
//!
//! This module expresses the carry-propagate adder as an hdl-cat
//! [`CircuitArrow`](hdl_cat_circuit::CircuitArrow), enabling:
//!
//! - **Simulation**: interpret the circuit through hdl-cat's IR
//!   interpreter to verify gate-level correctness
//!   ([`sim::cpa_simulate`]).
//! - **Verilog emission**: produce a synthesizable `SystemVerilog`
//!   module for FPGA or ASIC targets
//!   ([`verilog::cpa_verilog`]).
//!
//! The circuit is built at the IR level by [`build::cpa_circuit`],
//! which translates the topology's per-level processor layout into
//! individual AND, OR, and XOR gates connected by 1-bit wires.

pub mod build;
pub mod sim;
pub mod verilog;
