Rust implementation of UCUM
===========================

UCUM is the [Unified Code for Units of Measure](https://unitsofmeasure.org/).

This crate is an implementation of the
[UCUM specification](http://unitsofmeasure.org/ucum.html), version 2.2,
covering all its unit tables, special units and arbitrary units.

```rust
use ucum::prelude::*;

let system = UnitSystem::<f64>::default();
let q1 = system.parse("98.6 [degF]").unwrap();
assert!((system.convert(&q1, "Cel").unwrap() - 37.0).abs() < 1e-9);

let q2 = system.make_quantity(37.0, "Cel").unwrap();
assert!((q1.magnitude() - q2.magnitude()).abs() < 1e-9);
assert!(system.parse("1 km").unwrap() > system.parse("500 m").unwrap());
assert_eq!(system.validate_unit("km/h").unwrap(), Dimension::meter() / Dimension::second());
```

Requires Rust 1.100.1 or later (edition 2024).

See [crate documentation](https://docs.rs/ucum/latest/ucum/) for more detail.
