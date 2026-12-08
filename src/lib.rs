//! UCUM is the [Unified Code for Units of Measure](https://unitsofmeasure.org/).
//!
//! This crate is an implementation of the
//! [UCUM specification](http://unitsofmeasure.org/ucum.html), version 2.2.
//! It is checked against all the units and prefixes of `ucum-essence.xml`.
//!
//! # Quick start
//! ```
//! use ucum::prelude::*;
//!
//! let system = UnitSystem::<f64>::default();
//! let q1 = system.parse("35.5 km/h")?;
//! let q2 = system.parse("1.1e1 m.s-1")?;
//! assert!(q1 < q2);
//! assert!(2 * q1 > q2);
//!
//! let body_temp = system.make_quantity(37.0, "Cel")?;
//! assert!((system.convert(&body_temp, "[degF]")? - 98.6).abs() < 1e-9);
//! assert_eq!(system.validate_unit("Cel")?, Dimension::kelvin());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Special units
//!
//! [Special units](http://unitsofmeasure.org/ucum.html#section-Special-Units-on-non-ratio-Scales)
//! such as `Cel`, `[degF]`, `B` or `[pH]` are not on a ratio scale:
//! converting them needs a function, not just a factor.
//! They may carry a prefix and an annotation, and the prefix applies to the value
//! *before* the conversion function: `2 kCel` is 2000 °C.
//! Otherwise they must stand alone: they can not be combined with other units,
//! scaled by a number, inverted, or raised to an exponent,
//! because UCUM does not define what such terms mean.
//! Values outside the domain of a conversion function are rejected.
//! ```
//! use ucum::prelude::*;
//!
//! let system = UnitSystem::<f64>::default();
//! assert_eq!(system.make_quantity(2.0, "kCel")?, system.parse("2000 Cel")?);
//! assert_eq!(system.convert(&system.parse("0 Cel")?, "Cel{room}")?, 0.0);
//! assert!(system.validate_unit("Cel/s").is_err()); // combined with a unit
//! assert!(system.validate_unit("4.Cel").is_err()); // scaled by a number
//! assert!(system.validate_unit("2/Cel").is_err()); // inverted
//! assert!(system.convert(&system.parse("0 mol/L")?, "[pH]").is_err()); // log(0)
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Arbitrary units
//!
//! [Arbitrary units](http://unitsofmeasure.org/ucum.html#section-Arbitrary-Units)
//! such as `[iU]` are not commensurable with any other unit.
//! A ratio such as `[iU]/[iU]` keeps the identity of its arbitrary unit,
//! so it can not be converted to a dimensionless unit, nor to another arbitrary ratio.
//! ```
//! use ucum::prelude::*;
//!
//! let system = UnitSystem::<f64>::default();
//! let ratio = system.parse("1 [iU]/[iU]")?;
//! assert!(system.convert(&ratio, "%").is_err());
//! assert!(system.convert(&ratio, "[CFU]/[CFU]").is_err());
//! assert_eq!(format!("{ratio:#}"), "1 [iU]/[iU]");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Implementation status
//!
//! ## Syntax and semantics
//!
//! + [x] Parser for UCUM complex units
//! + [x] Semantics of standard units
//! + [x] Semantics of [special units](http://unitsofmeasure.org/ucum.html#section-Special-Units-on-non-ratio-Scales)
//! + [x] Semantics of [arbitrary units](http://unitsofmeasure.org/ucum.html#section-Arbitrary-Units)
//!
//! ## Unit tables
//!
//! + [x] [Table 1: prefix symbols](http://unitsofmeasure.org/ucum.html#prefixes)
//! + [x] [Table 2: base units](http://unitsofmeasure.org/ucum.html#baseunits)
//! + [x] [Table 3: dimensionless units](http://unitsofmeasure.org/ucum.html#dimless)
//! + [x] [Table 4: SI units](http://unitsofmeasure.org/ucum.html#si)
//! + [x] [Table 5: Other units from ISO 1000, ISO 2955, and some from ANSI X3.50](http://unitsofmeasure.org/ucum.html#iso1000)
//! + [x] [Table 6: Natural units](http://unitsofmeasure.org/ucum.html#const)
//! + [x] [Table 7: CGS units](http://unitsofmeasure.org/ucum.html#cgs)
//! + [x] [Table 8: International customary units](http://unitsofmeasure.org/ucum.html#intcust)
//! + [x] [Table 9: Older U.S. “survey” lengths (also called "statute" lengths)](http://unitsofmeasure.org/ucum.html#us-lengths)
//! + [x] [Table 10: British Imperial lengths](http://unitsofmeasure.org/ucum.html#brit-length)
//! + [x] [Table 11: U.S. volumes including so called “dry measures”](http://unitsofmeasure.org/ucum.html#us-volumes)
//! + [x] [Table 12: British Imperial volumes](http://unitsofmeasure.org/ucum.html#brit-volumes)
//! + [x] [Table 13: Avoirdupois weights](http://unitsofmeasure.org/ucum.html#avoirdupois)
//! + [x] [Table 14: Troy weights](http://unitsofmeasure.org/ucum.html#troy)
//! + [x] [Table 15: Apothecaries' weights](http://unitsofmeasure.org/ucum.html#apoth)
//! + [x] [Table 16: Units used in typesetting](http://unitsofmeasure.org/ucum.html#typeset)
//! + [x] [Table 17: Other Units for Heat and Temperature](http://unitsofmeasure.org/ucum.html#heat)
//! + [x] [Table 18: Units Used Predominantly in Clinical Medicine](http://unitsofmeasure.org/ucum.html#clinical)
//! + [x] [Table 19: Units used in Chemical and Biomedical Laboratories](http://unitsofmeasure.org/ucum.html#chemical)
//! + [x] [Table 20: Levels](http://unitsofmeasure.org/ucum.html#levels)
//! + [x] [Table 21: Miscellaneous Units](http://unitsofmeasure.org/ucum.html#misc)
//! + [x] [Table 22: Units used in Information Science and Technology](http://unitsofmeasure.org/ucum.html#infotech)
//! + [x] [Table 23: The special prefix symbols for powers of 2](http://unitsofmeasure.org/ucum.html#infopfx)
//!
//! ## Misc
//!
//! + [x] Full crate documentation

#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![forbid(unsafe_code)]

/// Check that the examples of the README compile and run.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

use std::ops::{Add, Div, Mul, MulAssign, Sub};
use std::str::FromStr;

#[cfg(test)]
/// Macro to check equality of floats with a % of error
macro_rules! assert_eq_err {
    ($lhs: expr, $rhs: expr, $err: expr) => {
        let lhs = $lhs as f64;
        let rhs = $rhs as f64;
        if !(lhs == rhs || (1.0 - lhs / rhs).abs() < $err) {
            panic!("{} != {}", lhs, rhs);
        }
    };
    ($lhs: expr, $rhs: expr) => {
        assert_eq_err!($lhs, $rhs, 1e-6)
    };
}

#[cfg(test)]
/// Macro to check equality of quantities with a % of error
macro_rules! assert_eq_q {
    ($lhs: expr, $rhs: expr, $err: expr) => {
        assert_eq!($lhs.dimension(), $rhs.dimension());
        assert_eq_err!($lhs.magnitude(), $rhs.magnitude(), $err);
    };
    ($lhs: expr, $rhs: expr) => {
        assert_eq_q!($lhs, $rhs, 1e-6)
    };
}

pub mod ast;
use ast::*;

pub mod dimension;
use dimension::*;

pub mod error;
use error::*;

pub mod parser;
use parser::*;

pub mod quantity;
use quantity::*;

pub mod special;

pub mod system;
use system::*;

/// Re-exports most useful symbols from the `ucum` crate.
pub mod prelude {
    pub use crate::dimension::{BaseDimension, Dimension};
    pub use crate::error::{UcumError, UcumResult};
    pub use crate::quantity::Quantity;
    pub use crate::system::{UnitSystem, UnitSystemFactory};
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    // prefixes
    #[test_case("1000 ms", "1 s")]
    // prefixes with exponents
    #[test_case("2 dam2", "200m2")]
    #[test_case("200 dm2", "2m2")]
    // semantic equivalent
    #[test_case("3J", "3 kg.m2/s2")]
    #[test_case("3kHz", "3000s-1")]
    // syntactic variations
    #[test_case("40 m/s", "40 m.s-1")]
    #[test_case("41 m/s2", "41 m.s-2")]
    #[test_case("42 m/s2", "42 m/(s.s)")]
    #[test_case("43 m/s2", "43 s-2/m-1")]
    #[test_case("44 m/s2", "4 s-2.11/m-1")]
    fn equivalent(txt1: &str, txt2: &str) {
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse(txt1).unwrap();
        let q2 = system.parse(txt2).unwrap();
        assert_eq!(q1.dimension(), q2.dimension());
        assert_eq_err!(q1.magnitude(), q2.magnitude(), 1e-6);
    }

    #[test_case("1m", "2m")]
    #[test_case("10cm", "2m")]
    #[test_case("1e6um", "2m")]
    fn commensurable(txt1: &str, txt2: &str) {
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse(txt1).unwrap();
        let q2 = system.parse(txt2).unwrap();
        assert!(q1 <= q2);
    }

    #[test_case("1m", "1g")]
    #[test_case("1J", "1g")]
    #[test_case("1J", "1W")]
    fn not_commensurable(txt1: &str, txt2: &str) {
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse(txt1).unwrap();
        let q2 = system.parse(txt2).unwrap();
        assert!(q1.partial_cmp(&q2).is_none());
        assert!(q2.partial_cmp(&q1).is_none());
    }

    #[test]
    fn special_alone() {
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse("0 Cel").unwrap();
        let q2 = system.parse("273.15 K").unwrap();
        assert_eq_q!(q1, q2);
    }

    #[test]
    fn special_bare() {
        // a special unit without a value means 1 of that unit
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse("Cel").unwrap();
        let q2 = system.parse("1 Cel").unwrap();
        assert_eq_q!(q1, q2);
        let q3 = system.parse("274.15 K").unwrap();
        assert_eq_q!(q1, q3);
    }

    #[test_case("1 (Cel)"; "parenthesized")]
    #[test_case("1 ((Cel))"; "double parenthesized")]
    #[test_case("1 Cel{room}"; "annotated")]
    fn special_alone_variants(txt: &str) {
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse(txt).unwrap();
        let q2 = system.parse("274.15 K").unwrap();
        assert_eq_q!(q1, q2);
    }

    #[test_case("1 Cel/s"; "divided")]
    #[test_case("2 Cel2"; "squared")]
    #[test_case("1 Cel-1"; "inverted")]
    #[test_case("1 /Cel"; "per")]
    #[test_case("1 Cel.m"; "times length")]
    #[test_case("1 Cel.1"; "times factor")]
    #[test_case("1 4.Cel"; "factor times")]
    #[test_case("1 Cel/2"; "divided by factor")]
    #[test_case("1 10*3.Cel"; "power of ten times")]
    #[test_case("1 g/(Cel)"; "denominator")]
    #[test_case("1 Cel/Cel"; "self ratio")]
    #[test_case("Cel.m"; "no value product")]
    fn special_combined_rejected(txt: &str) {
        let system = UnitSystem::<f64>::default();
        assert!(system.parse(txt).is_err());
    }

    #[test]
    fn special_parse_unit_rejected() {
        // a Quantity can not represent the offset of a special unit
        let system = UnitSystem::<f64>::default();
        assert!(system.parser(b"Cel").parse_unit().is_err());
    }

    #[test_case("300 K", "Cel", 26.85)]
    #[test_case("0 Cel", "K", 273.15)]
    #[test_case("37.5 Cel", "Cel", 37.5)]
    #[test_case("37.5 Cel", "(Cel)", 37.5; "parenthesized target")]
    #[test_case("1273.15 K", "kCel", 1.0)]
    #[test_case("1 kCel", "Cel", 1000.0)]
    #[test_case("36 km/h", "m/s", 10.0)]
    #[test_case("1 m", "cm", 100.0)]
    #[test_case("1 J", "kg.m2/s2", 1.0)]
    #[test_case("300 K", "[degF]", 80.33)]
    #[test_case("98.6 [degF]", "Cel", 37.0)]
    #[test_case("20 Cel", "[degRe]", 16.0)]
    #[test_case("100 Cel", "[degRe]", 80.0)]
    #[test_case("1 kcal", "[Cal]", 1.0)]
    #[test_case("0.785398163397 rad", "[p'diop]", 100.0)]
    #[test_case("45 deg", "%[slope]", 100.0)]
    #[test_case("0.001 1", "[hp'_X]", 3.0)]
    #[test_case("1 kPa", "mm[Hg]", 7.50063755419)]
    #[test_case("1e-7 mol/l", "[pH]", 7.0)]
    #[test_case("3.16227766e-8 mol/l", "[pH]", 7.5)]
    #[test_case("1 umol/min", "nkat", 16.6666666667)]
    #[test_case("5 [iU]/L", "m[IU]/mL", 5.0)]
    #[test_case("0.02 Pa", "dB[SPL]", 60.0)]
    #[test_case("100 1", "dB", 20.0)]
    #[test_case("10 W", "dB[W]", 10.0)]
    #[test_case("7.389056099 1", "Np", 2.0)]
    #[test_case("1024 1", "bit_s", 10.0)]
    #[test_case("1 kBy", "bit", 8000.0)]
    fn convert(txt: &str, unit: &str, exp: f64) {
        let system = UnitSystem::<f64>::default();
        let q = system.parse(txt).unwrap();
        assert_eq_err!(system.convert(&q, unit).unwrap(), exp);
    }

    #[test_case("1 m", "Cel"; "special")]
    #[test_case("1 Cel", "g"; "standard")]
    #[test_case("1 K", "Cel/s"; "combined special")]
    fn convert_err(txt: &str, unit: &str) {
        let system = UnitSystem::<f64>::default();
        let q = system.parse(txt).unwrap();
        assert!(system.convert(&q, unit).is_err());
    }

    #[test]
    fn celsius_is_metric() {
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse("1 kCel").unwrap();
        let q2 = system.parse("1273.15 K").unwrap();
        assert_eq_q!(q1, q2);
    }

    #[test]
    fn ast_with_invalid_utf8_label() {
        // AST::unit is public and accepts arbitrary bytes
        let system = UnitSystem::<f64>::default();
        let ast = AST::unit(&[0xff, 0xfe][..], 1, None);
        assert!(ast.as_unit_quantity(&system).is_err());
        assert!(ast.make_quantity(1.0, &system).is_err());
    }

    #[test]
    fn error_located_in_input() {
        let system = UnitSystem::<f64>::default();
        let err = system.parse("1 m/xyz").unwrap_err();
        assert_eq!(err.text(), b"1 m/xyz");
        assert_eq!(err.position(), 4);
    }

    #[test]
    fn error_outlives_input() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let system = UnitSystem::<f64>::default();
        let err = {
            let txt = String::from("1 xyz");
            system.parse(&txt).unwrap_err()
        };
        assert_eq!(err.position(), 2);
        // and `?` into a thread-safe boxed error works
        let ok = system.parse(&String::from("1 m"))?;
        assert_eq!(ok.magnitude(), 1.0);
        Ok(())
    }

    #[test_case("42", 42.0)]
    #[test_case(" 7 ", 7.0; "with spaces")]
    #[test_case("-1.5e3", -1500.0)]
    #[test_case("0.001", 0.001)]
    #[test_case("10", 10.0; "ten")]
    fn value_without_unit(txt: &str, exp: f64) {
        let system = UnitSystem::<f64>::default();
        let q = system.parse(txt).unwrap();
        assert_eq!(q.dimension(), Dimension::less());
        assert_eq_err!(q.magnitude(), exp);
        assert_eq_q!(q, system.parse(&format!("{} 1", txt.trim())).unwrap());
    }

    #[test]
    fn arbitrary_units() {
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse("6 [hp_C]").unwrap();
        assert!(q1.dimension().is_arbitrary());
        assert_eq!(q1.magnitude(), 6.0);
        // arbitrary units are only commensurable with themselves
        let q2 = system.parse("6 [kp_C]").unwrap();
        assert!(q1.partial_cmp(&q2).is_none());
        assert!(q1.partial_cmp(&system.parse("6 1").unwrap()).is_none());
        assert!(q1 < system.parse("7 [hp_C]").unwrap());
        // they can not be converted to anything else
        assert!(system.convert(&q1, "1").is_err());
        assert!(system.convert(&q1, "[kp_C]").is_err());
        assert_eq!(system.convert(&q1, "[hp_C]").unwrap(), 6.0);
        // and can not be combined with each other
        assert!(system.parse("1 [hp_C].[kp_C]").is_err());
    }

    #[test]
    fn laboratory_arbitrary_units() {
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse("5 [iU]/L").unwrap();
        let q2 = system.parse("5 m[IU]/mL").unwrap();
        assert_eq_q!(q1, q2);
        assert_eq!(q1.dimension().arbitrary_unit(), Some("[iU]"));
        let cfu = system.parse("3 [CFU]/mL").unwrap();
        assert!(q1.partial_cmp(&cfu).is_none());
        assert!(system.parse("1 [iU]/[CFU]").is_err());
    }

    #[test]
    fn ten_star() {
        // check that 10 in 10* is not mistaken for a value
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse("10*").unwrap();
        let q2 = system.parse("10 {dimless}").unwrap();
        assert_eq_q!(q1, q2);
    }

    #[test]
    fn ten_caret() {
        // check that 10 in 10^ is not mistaken for a value
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse("10^").unwrap();
        let q2 = system.parse("10 {dimless}").unwrap();
        assert_eq_q!(q1, q2);
    }

    #[test_case("s", "s")]
    #[test_case("M", "m")]
    #[test_case("CM", "cm")]
    #[test_case("km", "km")]
    #[test_case("mG", "mg")]
    #[test_case("Ms", "ms")]
    #[test_case("mam", "Mm")]
    #[test_case("HPAL", "hPa")]
    #[test_case("Sie", "S")]
    #[test_case("[FT_I]", "[ft_i]")]
    #[test_case("[CML_I]", "[cml_i]")]
    #[test_case("[MI_US]", "[mi_us]")]
    #[test_case("[NMI_BR]", "[nmi_br]")]
    #[test_case("[GAL_US]", "[gal_us]")]
    #[test_case("[GAL_BR]", "[gal_br]")]
    #[test_case("[LB_AV]", "[lb_av]")]
    #[test_case("[OZ_TR]", "[oz_tr]")]
    #[test_case("[DR_AP]", "[dr_ap]")]
    #[test_case("[PNT]", "[pnt]")]
    #[test_case("[DEGR]", "[degR]")]
    #[test_case("[BTU_IT]", "[Btu_IT]")]
    #[test_case("[P'DIOP]", "[p'diop]")]
    #[test_case("%[SLOPE]", "%[slope]")]
    #[test_case("MM[HG]", "mm[Hg]")]
    #[test_case("[HP_C]", "[hp_C]")]
    #[test_case("[PH]", "[pH]")]
    #[test_case("[IU]", "[iU]")]
    #[test_case("KAT", "kat")]
    #[test_case("[ARB'U]", "[arb'U]")]
    #[test_case("NEP", "Np")]
    #[test_case("DB[SPL]", "dB[SPL]")]
    #[test_case("STR", "st")]
    #[test_case("[PSI]", "[psi]")]
    #[test_case("AO", "Ao")]
    #[test_case("BY", "By")]
    #[test_case("BIT", "bit")]
    #[test_case("KIBBY", "KiBy")]
    #[test_case("MIBBIT", "Mibit")]
    fn case_insensitive(txt1: &str, txt2: &str) {
        let ci_system = UnitSystemFactory::<f64>::new()
            .case_sensitive(false)
            .build();
        let cs_system = UnitSystem::<f64>::default();
        let q1 = ci_system.parse(txt1).unwrap();
        let q2 = cs_system.parse(txt2).unwrap();
        assert_eq!(q1, q2);
    }

    // robustness against untrusted input: these must return an error, not panic

    #[test]
    fn exponent_min() {
        let system = UnitSystem::<f64>::default();
        let q = system.parse("m-128").unwrap();
        assert_eq!(q.dimension()[BaseDimension::Length], -128);
        assert_eq!(&format!("{}", q.dimension()), "m⁻¹²⁸");
    }

    #[test_case("m64.m64"; "product")]
    #[test_case("m100.m100"; "large product")]
    #[test_case("m127.m127"; "max product")]
    #[test_case("m-128/m"; "division")]
    #[test_case("m127/m-1"; "division by negative")]
    #[test_case("N127"; "derived unit raised")]
    #[test_case("Hz-128"; "negative unit raised")]
    fn dimension_overflow(txt: &str) {
        let system = UnitSystem::<f64>::default();
        assert!(system.parse(txt).is_err());
    }

    #[test]
    fn deep_nesting() {
        let system = UnitSystem::<f64>::default();
        let txt = format!("{}m{}", "(".repeat(100_000), ")".repeat(100_000));
        assert!(system.parse(&txt).is_err());
    }

    #[test_case("[pi]", "."; "product")]
    #[test_case("1", "/"; "division")]
    fn long_chain(component: &str, op: &str) {
        let system = UnitSystem::<f64>::default();
        let txt = vec![component; 100_000].join(op);
        assert!(system.parse(&txt).is_err());
    }

    #[test]
    fn limits_are_not_too_tight() {
        let system = UnitSystem::<f64>::default();
        let nested = format!("{}m{}", "(".repeat(32), ")".repeat(32));
        assert!(system.parse(&nested).is_ok());
        let chain = vec!["[pi]"; 256].join("/");
        assert!(system.parse(&chain).is_ok());
        let nested = format!("{}m{}", "(".repeat(33), ")".repeat(33));
        assert!(system.parse(&nested).is_err());
        let chain = vec!["[pi]"; 257].join("/");
        assert!(system.parse(&chain).is_err());
    }

    #[test_case("μm"; "multibyte prefix")]
    #[test_case("é"; "single multibyte char")]
    #[test_case("mé"; "multibyte suffix")]
    fn get_descriptions_non_ascii(label: &str) {
        let system = UnitSystem::<f64>::default();
        assert!(system.get_descriptions(label).is_none());
    }

    #[test]
    fn unit_system_is_send_sync_static() {
        fn check<T: Send + Sync + 'static>() {}
        check::<UnitSystem<f64>>();
        check::<UnitSystem<f32>>();

        let system = UnitSystem::<f64>::default();
        std::thread::scope(|s| {
            let h1 = s.spawn(|| system.parse("98.6 [degF]").unwrap());
            let h2 = s.spawn(|| system.parse("37 Cel").unwrap());
            let q1 = h1.join().unwrap();
            let q2 = h2.join().unwrap();
            assert_eq_q!(q1, q2);
        });
    }

    #[test]
    fn f32_system_works() {
        let system = UnitSystem::<f32>::default();
        let q = system.parse("98.6 [degF]").unwrap();
        let cel = system.convert(&q, "Cel").unwrap();
        assert!((cel - 37.0f32).abs() < 1e-4);
        let q2 = system.parse("1000 m").unwrap();
        assert!((system.convert(&q2, "km").unwrap() - 1.0f32).abs() < 1e-6);
        let q3 = 2.0f32 * q2;
        assert!((q3.magnitude() - 2000.0f32).abs() < 1e-6);
    }

    #[test_case("1 (m) ", 1.0, BaseDimension::Length, 1)]
    #[test_case("1 (m) / s", 1.0, BaseDimension::Length, 1)]
    #[test_case("1 1 ", 1.0, BaseDimension::Length, 0)]
    #[test_case("1 2 . m", 2.0, BaseDimension::Length, 1)]
    #[test_case("1 m{a} ", 1.0, BaseDimension::Length, 1)]
    #[test_case("1 m{a} / s", 1.0, BaseDimension::Length, 1)]
    #[test_case("((m) )", 1.0, BaseDimension::Length, 1)]
    fn whitespace_around_components(txt: &str, mag: f64, dim: BaseDimension, exp: i8) {
        let system = UnitSystem::<f64>::default();
        let q = system.parse(txt).unwrap();
        assert_eq_err!(q.magnitude(), mag);
        assert_eq!(q.dimension()[dim], exp);
    }

    #[test]
    fn whitespace_after_special_annotation() {
        let system = UnitSystem::<f64>::default();
        let q1 = system.parse("1 Cel{room} ").unwrap();
        let q2 = system.parse("274.15 K").unwrap();
        assert_eq_q!(q1, q2);
    }

    #[test_case("(/s)"; "leading slash in parens")]
    #[test_case("m/(/s)"; "leading slash in denominator parens")]
    #[test_case("1 0.m"; "zero factor in product")]
    #[test_case("m.0"; "trailing zero factor in product")]
    #[test_case("1 m/0"; "zero factor in division")]
    #[test_case("1 Cel1"; "special with explicit exponent 1")]
    #[test_case("1 Cel+1"; "special with explicit exponent +1")]
    #[test_case("1.2.3"; "invalid number with dots")]
    fn invalid_expressions_rejected(txt: &str) {
        let system = UnitSystem::<f64>::default();
        assert!(system.parse(txt).is_err(), "expected error for {:?}", txt);
    }

    #[test]
    fn convert_rejects_zero_factor_and_explicit_special_exponent() {
        let system = UnitSystem::<f64>::default();
        let q_len = system.parse("1 m").unwrap();
        assert!(system.convert(&q_len, "0.m").is_err());
        let q_temp = system.parse("300 K").unwrap();
        assert!(system.convert(&q_temp, "Cel1").is_err());
        assert!(system.convert(&q_temp, "Cel+1").is_err());
    }

    #[test]
    fn zero_exponent_error_position() {
        let system = UnitSystem::<f64>::default();
        let err = system.parse("1 m0").unwrap_err();
        assert_eq!(err.position(), 3);
    }

    #[test]
    fn factor_dot_power_of_ten() {
        let system = UnitSystem::<f64>::default();
        let mu0_a = system.parse("4.[pi].10*-7.N/A2").unwrap();
        let mu0_b = system.parse("[mu_0]").unwrap();
        assert_eq_q!(mu0_a, mu0_b);
        let q = system.parse("4.10^3").unwrap();
        assert_eq_err!(q.magnitude(), 4000.0);
        assert_eq!(q.dimension(), Dimension::less());
    }

    #[test]
    #[should_panic(expected = "parser already consumed")]
    fn parser_consumed_panics_after_failure_at_zero() {
        let system = UnitSystem::<f64>::default();
        let mut p = system.parser(b")");
        assert!(p.parse_value().is_err());
        let _ = p.parse_value();
    }

    #[test]
    fn non_exhaustive_value_before_delimiter() {
        let system = UnitSystem::<f64>::default();
        let mut p = system.parser(b"42)").exhaustive(false);
        let q = p.parse_value().unwrap();
        assert_eq!(q.magnitude(), 42.0);
        assert_eq!(q.dimension(), Dimension::less());
        assert_eq!(p.remaining(), b")");
    }

    #[test]
    fn combination_errors_are_located() {
        let system = UnitSystem::<f64>::default();
        let err1 = system.parse("1 m64.m64").unwrap_err();
        assert_eq!(err1.text(), b"1 m64.m64");
        assert_eq!(err1.position(), 6);

        let err2 = system.parse("1 [iU]/[CFU]").unwrap_err();
        assert_eq!(err2.text(), b"1 [iU]/[CFU]");
        assert_eq!(err2.position(), 7);
    }

    #[test]
    fn case_insensitive_index_and_zepto_and_lbf_av() {
        let ci = UnitSystemFactory::<f64>::new()
            .case_sensitive(false)
            .build();
        assert!(!ci.is_case_sensitive());
        assert_eq!(ci["m"].name(), "meter");
        assert_eq!(ci["M"].name(), "meter");
        assert_eq!(ci["m"].dimension(), Dimension::meter());

        let cs = UnitSystem::<f64>::default();
        assert!(cs.is_case_sensitive());
        assert_eq!(cs.get_prefix("z").unwrap().name(), "zepto");
        assert!(!cs.get_unit("[lbf_av]").unwrap().metric());
        assert!(cs.parse("k[lbf_av]").is_err());
    }

    #[test]
    fn get_descriptions_lifetime_decoupled() {
        let system = UnitSystem::<f64>::default();
        let (p_name, u_name) = {
            let label = String::from("km");
            let (pd, ud) = system.get_descriptions(&label).unwrap();
            (pd.unwrap().name(), ud.name())
        };
        assert_eq!((p_name, u_name), ("kilo", "meter"));
    }

    #[test]
    fn make_quantity_api() {
        let system = UnitSystem::<f64>::default();
        assert_eq_q!(
            system.make_quantity(0.0, "Cel").unwrap(),
            system.parse("273.15 K").unwrap()
        );
        assert_eq_q!(
            system.make_quantity(37.0, "Cel").unwrap(),
            system.parse("310.15 K").unwrap()
        );
        assert_eq_q!(
            system.make_quantity(1.0, "kCel").unwrap(),
            system.parse("1273.15 K").unwrap()
        );
        assert_eq_q!(
            system.make_quantity(98.6, "[degF]").unwrap(),
            system.parse("37 Cel").unwrap()
        );
        assert_eq_q!(
            system.make_quantity(20.0, "dB").unwrap(),
            system.parse("100 1").unwrap()
        );
        assert_eq_q!(
            system.make_quantity(5.0, "[iU]/L").unwrap(),
            system.parse("5 m[IU]/mL").unwrap()
        );
        assert_eq_q!(
            system.make_quantity(3.5, "km/h").unwrap(),
            system.parse("3.5 km/h").unwrap()
        );

        for invalid in ["2 m", "-3 m", "", "Cel1", "Cel/s", "xyz"] {
            assert!(
                system.make_quantity(1.0, invalid).is_err(),
                "expected error for {:?}",
                invalid
            );
        }
    }

    #[test]
    fn validate_unit_api() {
        let system = UnitSystem::<f64>::default();
        let m = Dimension::meter();
        let l = m * m * m;
        let g = Dimension::gram();
        let s = Dimension::second();
        let k = Dimension::kelvin();
        let p_dim = g / (m * s * s);

        assert_eq!(system.validate_unit("mg/dL").unwrap(), g / l);
        assert_eq!(system.validate_unit("Cel").unwrap(), k);
        assert_eq!(system.validate_unit("kCel").unwrap(), k);
        assert_eq!(system.validate_unit("(Cel)").unwrap(), k);
        assert_eq!(system.validate_unit("Cel{room}").unwrap(), k);
        assert_eq!(system.validate_unit("dB[SPL]").unwrap(), p_dim);
        assert_eq!(system.validate_unit("[pH]").unwrap(), Dimension::less() / l);
        assert_eq!(
            system.validate_unit("[iU]/L").unwrap(),
            Dimension::arbitrary("[iU]") / l
        );
        assert_eq!(system.validate_unit("1").unwrap(), Dimension::less());
        assert_eq!(
            system.validate_unit("10*3/uL").unwrap(),
            Dimension::less() / l
        );
        assert_eq!(
            system.validate_unit("{cells}/uL").unwrap(),
            Dimension::less() / l
        );

        for invalid in [
            "42 km",
            "-3.5",
            "",
            "xyz",
            "Cel/s",
            "Cel1",
            "Cel+1",
            "(/s)",
            "0.m",
            "[iU]/[CFU]",
            "m127.m127",
        ] {
            assert!(
                system.validate_unit(invalid).is_err(),
                "expected validate_unit error for {:?}",
                invalid
            );
        }
    }

    #[test]
    fn units_and_prefixes_iterators() {
        let cs = UnitSystem::<f64>::default();
        assert_eq!(cs.units().count(), 312);
        assert_eq!(cs.prefixes().count(), 24);
        assert!(
            cs.units()
                .any(|(code, desc)| code == "m" && desc.name() == "meter")
        );
        assert!(
            cs.prefixes()
                .any(|(code, desc)| code == "k" && desc.name() == "kilo")
        );

        let ci = UnitSystemFactory::<f64>::new()
            .case_sensitive(false)
            .build();
        assert_eq!(ci.units().count(), 310);
        assert_eq!(ci.prefixes().count(), 24);
    }

    #[test]
    fn convert_special_error_locations() {
        let system = UnitSystem::<f64>::default();
        let q_temp = system.parse("300 K").unwrap();
        let err1 = system.convert(&q_temp, "  (Cel1)").unwrap_err();
        assert_eq!(err1.position(), 3);

        let q_len = system.parse("1 m").unwrap();
        let err2 = system.convert(&q_len, "  Cel").unwrap_err();
        assert_eq!(err2.position(), 2);

        let err3 = system.convert(&q_len, "  (g)").unwrap_err();
        assert_eq!(err3.position(), 3);

        let err4 = system.convert(&q_len, "  g").unwrap_err();
        assert_eq!(err4.position(), 2);
    }
}
