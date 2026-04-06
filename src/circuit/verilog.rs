//! Verilog emission for the CPA circuit.
//!
//! Wraps [`hdl_cat_verilog::emit_graph`] to produce a `SystemVerilog`
//! module from a [`CpaArrow`].

use comp_cat_rs::effect::io::Io;
use hdl_cat_verilog::emit_graph;

use crate::circuit::build::{cpa_circuit, CpaArrow};
use crate::error::Error;
use crate::topology::Topology;

/// Emit a Verilog module for an N-bit carry-propagate adder with the
/// given topology.
///
/// The module is named `name` and has:
/// - inputs: `w0` (`N`-bit operand a), `w1` (`N`-bit operand b)
/// - outputs: `wM` (`N`-bit sum), `wK` (1-bit carry)
///
/// # Errors
///
/// Returns an error if the circuit cannot be built or Verilog
/// emission fails.
///
/// # Examples
///
/// ```
/// use cpa_cat::circuit::verilog::cpa_verilog;
/// use cpa_cat::error::Error;
/// use cpa_cat::topology::kogge_stone::KoggeStone;
///
/// let verilog = cpa_verilog::<8>("cpa_ks_8", &KoggeStone)
///     .flat_map(|m| m.render().map_error(Error::from));
/// assert!(verilog.run().is_ok());
/// ```
pub fn cpa_verilog<const N: usize>(
    name: &str,
    topology: &impl Topology,
) -> Io<Error, hdl_cat_verilog::Module> {
    let name_owned = name.to_string();
    let result = build_arrow::<N>(topology);
    Io::suspend(move || {
        let arrow = result?;
        let (graph, inputs, outputs) = arrow.into_raw_parts();
        emit_graph(&graph, &name_owned, &inputs, &outputs)
            .run()
            .map_err(Error::from)
    })
}

fn build_arrow<const N: usize>(
    topology: &impl Topology,
) -> Result<CpaArrow<N>, Error> {
    cpa_circuit::<N>(topology)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology::kogge_stone::KoggeStone;

    #[test]
    fn emits_verilog_for_kogge_stone_8bit() -> Result<(), Error> {
        let module = cpa_verilog::<8>("cpa_ks_8", &KoggeStone).run()?;
        assert_eq!(module.name(), "cpa_ks_8");
        // two inputs + two outputs = 4 ports
        assert_eq!(module.ports().len(), 4);
        Ok(())
    }

    #[test]
    fn verilog_renders_to_string() -> Result<(), Error> {
        let text = cpa_verilog::<4>("cpa_test", &KoggeStone)
            .flat_map(|m| m.render().map_error(Error::from))
            .run()?;
        assert!(text.contains("module cpa_test"));
        assert!(text.contains("endmodule"));
        Ok(())
    }
}
