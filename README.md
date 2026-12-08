Rust implementation of UCUM
===========================

UCUM is the [Unified Code for Units of Measure](https://unitsofmeasure.org/).

This crate is an implementation of the
[UCUM specification](http://unitsofmeasure.org/ucum.html), version 2.2,
covering all its unit tables, special units and arbitrary units.

```rust
use ucum::prelude::*;

let system = UnitSystem::<f64>::default();
let q = system.parse("98.6 [degF]").unwrap();
assert!((system.convert(&q, "Cel").unwrap() - 37.0).abs() < 1e-9);
```

Requires Rust 1.100.1 or later (edition 2024).

See [crate documentation](https://docs.rs/ucum/latest/ucum/) for more detail.