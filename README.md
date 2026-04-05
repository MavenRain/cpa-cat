# cpa-cat

A carry-propagate adder (CPA) built on [`comp-cat-rs`](https://github.com/MavenRain/comp-cat-rs) and [`rhdl-bits`](https://github.com/samitbasu/rhdl).

Parallel prefix networks expressed as morphisms in a free category: the prefix tree is a linear-chain graph, each edge is one level of the tree, and the universal property of the free category composes per-level descriptors into the full adder.

Modeled on the [supranational/hardware](https://github.com/supranational/hardware/tree/master/rtl/cpa) parallel prefix adder library.

## Topologies

| Topology | Depth | Cells (16-bit) | Style |
|---|---|---|---|
| Kogge-Stone | `⌈log₂ N⌉` | 49 | maximum parallelism |
| Brent-Kung | `2⌈log₂ N⌉ − 1` | 26 | area-efficient |
| Ripple-Carry | `N − 1` | 15 | reference |

All three produce identical results; they differ only in depth/area trade-off.

## Architecture

```
Topology ──► PrefixGraph + CpaMorphism
          ─► full_prefix_path (Path through all levels)
          ─► interpret (compose PrefixDescriptor along path)
          ─► evaluate with (a, b) inputs
          ─► CpaResult<N> { sum: Bits<N>, carry: bool }
```

- **`PrefixGraph`** implements `comp_cat_rs::collapse::free_category::Graph`: a linear chain of ROWS edges, one per prefix level.
- **`CpaMorphism<T>`** implements `GraphMorphism<PrefixGraph>`: maps edge *k* to the `LevelSpec` returned by the topology for row *k*.
- **`PrefixDescriptor`** is the morphism type (`Identity` / `Level { .. }` / `Composed`) with associative `compose` and `PrefixDescriptor::Identity` as neutral element.
- **`interpret`** from `comp-cat-rs` folds the morphism along the full path, yielding the composed descriptor.
- **Evaluation** is separate from construction: compute initial `(g, p)` pairs, fold the descriptor's levels over them, then XOR resolved carries into initial propagate bits for the sum.

## Usage

```rust
use cpa_cat::evaluate::cpa::cpa_add;
use cpa_cat::topology::kogge_stone::KoggeStone;
use rhdl_bits::bits;

let result = cpa_add(bits::<8>(42), bits::<8>(58), &KoggeStone).ok();
assert_eq!(result.map(|r| r.to_wide_value()), Some(100));
```

Swap `KoggeStone` for `BrentKung` or `RippleCarry` to pick a different prefix network.

## Development

```bash
cargo test                                           # 67 unit + 7 proptest + 14 doctests
RUSTFLAGS="-D warnings" cargo clippy --all-targets   # pedantic + nursery, clean
cargo doc --no-deps --document-private-items --open  # preview docs locally
```

API docs are auto-published to GitHub Pages via `.github/workflows/docs.yml` on push to `main`. Enable in repo **Settings > Pages > Source > GitHub Actions**.

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
