# ucum: Unified Code for Units of Measure in Rust

[![crates.io](https://img.shields.io/crates/v/ucum.svg)](https://crates.io/crates/ucum)
[![docs.rs](https://docs.rs/ucum/badge.svg)](https://docs.rs/ucum)
[![CI](https://github.com/joelparkerhenderson/ucum_rs/actions/workflows/ci.yml/badge.svg)](https://github.com/joelparkerhenderson/ucum_rs/actions/workflows/ci.yml)
![MSRV 1.100.1](https://img.shields.io/badge/rustc-1.100.1+-blue.svg)
![license CeCILL-B](https://img.shields.io/badge/license-CeCILL--B-blue.svg)

A Rust implementation of [UCUM](https://unitsofmeasure.org/), the
[Unified Code for Units of Measure](http://unitsofmeasure.org/ucum.html), version 2.2.

UCUM is a code system for unambiguous, machine-readable units of measure,
used in healthcare (HL7, FHIR, LOINC), science, and engineering.
This crate parses UCUM expressions such as `mg/dL`, `km/h`, `[degF]` or `10*3/uL`,
checks them, compares them, and converts quantities between compatible units.

## Contents

- [Features](#features)
- [Installation](#installation)
- [Quick start](#quick-start)
- [Core concepts](#core-concepts)
- [Usage guide](#usage-guide)
  - [Parsing quantities](#parsing-quantities)
  - [Converting between units](#converting-between-units)
  - [Validating unit expressions](#validating-unit-expressions)
  - [Comparing and calculating](#comparing-and-calculating)
  - [Formatting](#formatting)
  - [Special units](#special-units)
  - [Arbitrary units](#arbitrary-units)
  - [Case-insensitive codes](#case-insensitive-codes)
  - [Looking up units and prefixes](#looking-up-units-and-prefixes)
  - [Configuring the parser](#configuring-the-parser)
  - [Handling errors](#handling-errors)
  - [Choosing a number type](#choosing-a-number-type)
- [Command-line examples](#command-line-examples)
- [Safety and robustness](#safety-and-robustness)
- [Conformance and testing](#conformance-and-testing)
- [Changes in 0.2.0](#changes-in-020)
- [License and credits](#license-and-credits)

## Features

- **Complete unit tables:** all 23 tables of UCUM 2.2, including SI, customary, clinical,
  laboratory, information-technology units, and the binary prefixes (`Ki`, `Mi`…).
- **Full syntax:** prefixes, exponents, products (`.`), quotients (`/`), parentheses,
  integer factors, powers of ten (`10*3`, `10^-6`), and `{annotations}`.
- **Special units** on non-ratio scales: temperatures (`Cel`, `[degF]`, `[degRe]`),
  levels (`B`, `dB`, `Np`, `B[V]`, `dB[SPL]`…), `[pH]`, homeopathic potencies,
  prism diopters, slopes, and more, with domain checks on every conversion.
- **Arbitrary units** such as `[iU]` or `[CFU]`, which are kept apart from all other units.
- **Case-sensitive and case-insensitive** UCUM codes.
- **Dimensional analysis:** compare, add, multiply and divide quantities, and convert them
  to any commensurable unit.
- **Precise errors:** each error reports the position of the offending text.
- **Safe on untrusted input:** no `unsafe` code, no panics from parsing, and limits on
  nesting depth and expression size.
- **Generic numbers:** works with `f64` or `f32`, and with your own numeric type.
- **No runtime dependencies.**

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
ucum = "0.2"
```

Or run `cargo add ucum`. The minimum supported Rust version is 1.100.1 (edition 2024).

## Quick start

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();

    // Parse a quantity, and convert it to another unit.
    let glucose = system.parse("180 mg/dL")?;
    assert!((system.convert(&glucose, "g/L")? - 1.8).abs() < 1e-9);

    // Build a quantity from a value and a unit, including special units.
    let fever = system.make_quantity(38.5, "Cel")?;
    assert!((system.convert(&fever, "[degF]")? - 101.3).abs() < 1e-9);

    // Compare quantities expressed in different units.
    assert!(system.parse("1 km")? > system.parse("500 m")?);

    // Check a unit expression, and get its dimension.
    assert_eq!(
        system.validate_unit("km/h")?,
        Dimension::meter() / Dimension::second()
    );
    Ok(())
}
```

## Core concepts

| Type | Role |
|---|---|
| [`UnitSystem<T>`](https://docs.rs/ucum/latest/ucum/system/struct.UnitSystem.html) | The table of all UCUM units and prefixes. Build it once and reuse it: everything else goes through it. |
| [`Quantity<T>`](https://docs.rs/ucum/latest/ucum/quantity/struct.Quantity.html) | A magnitude together with a dimension, always stored in the base units of UCUM (m, s, g, rad, K, C, cd). `1 km` is stored as `1000 m`. |
| [`Dimension`](https://docs.rs/ucum/latest/ucum/dimension/enum.Dimension.html) | The exponents of the seven base units, plus an optional arbitrary unit. Two quantities are commensurable when their dimensions are equal. |
| [`UcumError`](https://docs.rs/ucum/latest/ucum/error/struct.UcumError.html) | An error with a message, and the location of the problem in the input text. |

Import the most common types at once with `use ucum::prelude::*;`.

Since a `Quantity` is stored in base units, it does not remember the unit it was written in.
To present a quantity in a particular unit, convert it with `UnitSystem::convert`.

## Usage guide

### Parsing quantities

`UnitSystem::parse` reads a value followed by a unit.
The value may be an integer or a decimal number, with an optional exponent.
A unit alone means one of that unit, and a value alone is dimensionless.

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();

    let speed = system.parse("1.1e1 m.s-1")?;     // value with exponent
    let one_km = system.parse("km")?;             // unit alone: 1 km
    let ratio = system.parse("0.5")?;             // value alone: dimensionless
    let count = system.parse("4.5 10*6/uL")?;     // powers of ten
    let dose = system.parse("2 mg{dose}")?;       // annotations are ignored

    assert_eq!(one_km.magnitude(), 1000.0);
    assert_eq!(speed.dimension(), Dimension::meter() / Dimension::second());
    assert!(ratio.dimension().is_dimensionless());
    assert_eq!(dose, system.parse("2 mg")?);
    assert!((system.convert(&count, "10*12/L")? - 4.5).abs() < 1e-9);
    Ok(())
}
```

Use `UnitSystem::make_quantity` when the value and the unit are already separate,
for example when they come from two fields of a record:

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();
    let weight = system.make_quantity(72.5, "kg")?;
    assert_eq!(weight, system.parse("72500 g")?);
    Ok(())
}
```

### Converting between units

`UnitSystem::convert` returns the magnitude of a quantity expressed in another unit.
It fails if the two units are not commensurable.

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();

    let pressure = system.parse("760 mm[Hg]")?;
    assert!((system.convert(&pressure, "kPa")? - 101.325).abs() < 0.01);

    let distance = system.parse("26.2 [mi_i]")?;
    assert!((system.convert(&distance, "km")? - 42.165).abs() < 0.001);

    let storage = system.parse("1 GiBy")?;
    assert_eq!(system.convert(&storage, "MiBy")?, 1024.0);

    // Meters can not be converted to seconds.
    assert!(system.convert(&distance, "s").is_err());
    Ok(())
}
```

### Validating unit expressions

`UnitSystem::validate_unit` checks a unit expression, without a value,
and returns its dimension. Use it to validate units from forms, files or APIs.

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();

    assert!(system.validate_unit("mmol/L").is_ok());
    assert!(system.validate_unit("kg.m/s2").is_ok());
    assert!(system.validate_unit("10*3/uL").is_ok());
    assert_eq!(system.validate_unit("Cel")?, Dimension::kelvin());

    assert!(system.validate_unit("foo").is_err());   // unknown unit
    assert!(system.validate_unit("m/").is_err());    // incomplete expression
    assert!(system.validate_unit("k[in_i]").is_err()); // non-metric unit with a prefix
    Ok(())
}
```

### Comparing and calculating

Quantities with the same dimension can be compared and added, whatever units they
were written in. Quantities of any dimension can be multiplied and divided.

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();

    let a = system.parse("35.5 km/h")?;
    let b = system.parse("11 m/s")?;
    assert!(a < b);
    assert!(2 * a > b);

    // Addition and subtraction need the same dimension.
    let total = system.parse("1 km")? + system.parse("500 m")?;
    assert_eq!(system.convert(&total, "m")?, 1500.0);

    // Multiplication and division combine dimensions.
    let area = system.parse("3 m")? * system.parse("4 m")?;
    assert_eq!(area, system.parse("12 m2")?);
    let speed = system.parse("100 m")? / system.parse("10 s")?;
    assert_eq!(system.convert(&speed, "m/s")?, 10.0);

    // Quantities with different dimensions are not ordered.
    let time = system.parse("1 s")?;
    assert!(a.partial_cmp(&time).is_none());
    Ok(())
}
```

The `+` and `-` operators panic when dimensions differ.
With quantities from untrusted input, use `checked_add`, `checked_sub`, `checked_mul`,
`checked_div` and `checked_raise`, which return `None` instead:

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();
    let length = system.parse("1 m")?;
    let time = system.parse("1 s")?;
    assert!(length.checked_add(time).is_none());
    Ok(())
}
```

### Formatting

A quantity is displayed in base units.
The default format is meant for people, with superscript exponents;
the alternate format (`{:#}`) is valid UCUM, and can be parsed back.

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();
    let acceleration = system.parse("9.81 m/s2")?;
    assert_eq!(format!("{acceleration}"), "9.81 m.s⁻²");
    assert_eq!(format!("{acceleration:#}"), "9.81 m.s-2");
    assert_eq!(system.parse(&format!("{acceleration:#}"))?, acceleration);
    Ok(())
}
```

### Special units

[Special units](http://unitsofmeasure.org/ucum.html#section-Special-Units-on-non-ratio-Scales)
are not proportional to their base unit: converting them needs a function, not a factor.
For example, 0 °C is 273.15 K, and 20 dB is a ratio of 100.

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();

    let body = system.parse("98.6 [degF]")?;
    assert!((system.convert(&body, "Cel")? - 37.0).abs() < 1e-9);

    let gain = system.parse("20 dB")?;
    assert!((system.convert(&gain, "1")? - 100.0).abs() < 1e-9);

    let acidity = system.parse("7 [pH]")?;
    assert!((system.convert(&acidity, "mol/L")? - 1e-7).abs() < 1e-15);
    Ok(())
}
```

A special unit may have a prefix, an annotation and parentheses
(`kCel`, `Cel{room}`, `(Cel)`), but otherwise it must stand alone.
Combining it with another unit, scaling it by a number, inverting it,
or giving it an exponent is an error, because UCUM does not define what such terms mean.
Values outside the domain of a conversion function are rejected too,
such as the logarithm of zero:

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();

    assert!(system.validate_unit("kCel").is_ok());
    assert!(system.validate_unit("Cel/s").is_err()); // combined with a unit
    assert!(system.validate_unit("4.Cel").is_err()); // scaled by a number
    assert!(system.validate_unit("Cel2").is_err());  // given an exponent

    let none = system.parse("0 mol/L")?;
    assert!(system.convert(&none, "[pH]").is_err());  // log(0) is undefined
    Ok(())
}
```

To work with rates of change of a special unit, use its base unit instead:
`K/s` rather than `Cel/s`.

### Arbitrary units

[Arbitrary units](http://unitsofmeasure.org/ucum.html#section-Arbitrary-Units),
such as international units (`[iU]`) or colony-forming units (`[CFU]`), are defined by
a procedure rather than by a physical quantity.
They can only be converted to themselves (and to prefixed forms, where allowed),
never to another unit:

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();

    let insulin = system.parse("10 [iU]/mL")?;
    assert_eq!(system.convert(&insulin, "[iU]/L")?, 10_000.0);
    assert!(system.convert(&insulin, "[CFU]/L").is_err());

    // A ratio keeps the identity of its arbitrary unit: it is not dimensionless.
    let ratio = system.parse("1 [iU]/[iU]")?;
    assert!(!ratio.dimension().is_dimensionless());
    assert!(system.convert(&ratio, "%").is_err());
    Ok(())
}
```

### Case-insensitive codes

UCUM defines case-sensitive codes (`Pa` for pascal, `PA` for peta-ampere)
and case-insensitive codes for systems that can not keep case.
`UnitSystem::default()` uses case-sensitive codes; build a case-insensitive system with
`UnitSystemFactory`:

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystemFactory::<f64>::new()
        .case_sensitive(false)
        .build();
    assert!(!system.is_case_sensitive());
    assert_eq!(system.parse("1 KM")?, system.parse("1000 m")?);
    assert_eq!(system.parse("37 CEL")?, system.parse("310.15 K")?);
    Ok(())
}
```

### Looking up units and prefixes

The unit system describes every unit and prefix it knows.
Index it with a code, or use `get_unit` and `get_prefix`, which return an `Option`:

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();

    let inch = &system["[in_i]"];
    assert_eq!(inch.name(), "inch");
    assert!(!inch.metric());
    assert!(system["Cel"].is_special());

    assert_eq!(system.get_prefix("k").map(|p| p.value()), Some(1000.0));
    assert!(system.get_unit("foo").is_none());

    // Iterate over all units.
    let special = system.units().filter(|(_, unit)| unit.is_special()).count();
    assert!(special > 20);
    Ok(())
}
```

### Configuring the parser

`UnitSystem::parser` builds a parser that you can configure before use:

- `exhaustive(false)` stops at the end of a valid expression instead of failing on
  trailing text, which `remaining` then returns;
- `ignore_ws(false)` rejects whitespace inside expressions (it is ignored by default).

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f64>::default();

    let mut parser = system.parser(b"5 mg twice daily").exhaustive(false);
    let dose = parser.parse_value()?;
    assert_eq!(dose, system.parse("5 mg")?);
    assert_eq!(parser.remaining(), b"twice daily");

    assert!(system.parser(b"5 m g").ignore_ws(false).parse_value().is_err());
    Ok(())
}
```

### Handling errors

All fallible operations return `UcumResult<T>`, an alias for `Result<T, UcumError>`.
`UcumError` implements `std::error::Error`, is `Send + Sync`, and locates the problem:

```rust
use ucum::prelude::*;

fn main() {
    let system = UnitSystem::<f64>::default();
    let error = system.parse("1 m/foo").unwrap_err();

    assert_eq!(error.message(), "unrecognized unit label");
    assert_eq!(error.position(), 4); // the byte offset of "foo"
    println!("{error}");
}
```

The `Display` output points at the error:

```text
UcumError at 4: unrecognized unit label
1 m/foo
    ^
```

### Choosing a number type

`UnitSystem` is generic over its number type. `f64` is the usual choice; `f32` saves
memory where precision matters less:

```rust
use ucum::prelude::*;

fn main() -> Result<(), UcumError> {
    let system = UnitSystem::<f32>::default();
    let q = system.parse("2.5 km")?;
    assert_eq!(system.convert(&q, "m")?, 2500.0);
    Ok(())
}
```

To use your own type, such as a decimal or fixed-point number, implement the
[`Real`](https://docs.rs/ucum/latest/ucum/special/trait.Real.html) trait for it
(exponential, logarithm, trigonometric functions…). The type also needs the usual
arithmetic operators, `From<i8>`, `FromStr` and `PartialOrd`.

## Command-line examples

The repository includes two small programs:

```sh
# Convert a quantity to base units, or to another unit.
cargo run --example convert -- "1 [mi_i]" km
cargo run --example convert -- "98.6 [degF]" Cel

# Read quantities from standard input, and print them as valid UCUM in base units.
echo "35.5 km/h" | cargo run --example parse
```

## Safety and robustness

- The crate forbids `unsafe` code.
- Parsing never panics: invalid input returns an error.
  This is checked by a fuzz-style test with adversarial inputs.
- To protect against stack exhaustion, expressions are limited to 32 levels of
  nested parentheses and 256 components.
- Exponent overflow and non-finite results of special conversions are reported as errors.
- The few remaining panics (such as `+` on quantities of different dimensions)
  are documented in the API.

## Conformance and testing

The crate is tested against:

- every unit and prefix of `ucum-essence.xml`, the official UCUM definitions;
- the published UCUM functional validation cases from
  [Ucum-java](https://github.com/FHIR/Ucum-java), which decide whether an
  expression is valid;
- several hundred unit tests and documentation examples, including every example in this
  README.

Run the whole suite with:

```sh
cargo test
```

## Changes in 0.2.0

0.2.0 is a large update of 0.1.0, with some breaking changes:

- **All 23 UCUM tables are now implemented**, including special units and arbitrary units.
- **New API:** `UnitSystem::make_quantity`, `validate_unit`, `convert`, `units`,
  `prefixes` and `get_descriptions`; checked and operator arithmetic on `Quantity`.
- **`UcumError` is owned**, thread-safe, and reports accurate locations.
- **No `unsafe` code** and no panics on hostile input.
- **Stricter semantics:** special units must stand alone, conversions check their domains,
  and arbitrary units keep their identity in ratios such as `[iU]/[iU]`.
- **Breaking:** `UnitSystem::full()` was removed (use `UnitSystem::default()`);
  custom number types must implement `PartialOrd`; Rust 1.100.1 and edition 2024 are
  required.

## License and credits

Licensed under the [CeCILL-B](https://cecill.info/licences/Licence_CeCILL-B_V1-en.html)
free software license, which is compatible with BSD-style licenses.

Authors:

- Pierre-Antoine Champin, original author
- Joel Parker Henderson

The UCUM specification is published by the
[Regenstrief Institute](https://unitsofmeasure.org/).
The validation cases in `tests/fixtures` come from Ucum-java, under the Eclipse Public
License 1.0, whose text is included alongside them.
