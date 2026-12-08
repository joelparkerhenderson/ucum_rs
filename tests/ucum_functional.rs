use test_case::test_case;
use ucum::ast::AST;
use ucum::prelude::*;

fn assert_rel_close(actual: f64, expected: f64, tol: f64, ctx: &str) {
    if expected == 0.0 {
        assert!(
            (actual - expected).abs() <= tol,
            "{}: actual={}, expected={}, tol={}",
            ctx,
            actual,
            expected,
            tol
        );
    } else {
        let rel = (1.0 - actual / expected).abs();
        assert!(
            !rel.is_nan() && rel <= tol,
            "{}: actual={}, expected={}, rel_err={}",
            ctx,
            actual,
            expected,
            rel
        );
    }
}

#[test_case("100 Cel", "[degF]", 212.0, 1e-9; "boiling water Cel to degF")]
#[test_case("0 Cel", "[degF]", 32.0, 1e-9; "freezing water Cel to degF")]
#[test_case("-40 Cel", "[degF]", -40.0, 1e-9; "Celsius Fahrenheit fixed point")]
#[test_case("98.6 [degF]", "Cel", 37.0, 1e-9; "body temp degF to Cel")]
#[test_case("100 Cel", "[degRe]", 80.0, 1e-9; "boiling water Cel to degRe")]
#[test_case("0 [degRe]", "K", 273.15, 1e-9; "freezing degRe to K")]
#[test_case("491.67 [degR]", "Cel", 0.0, 1e-9; "degR to Cel")]
#[test_case("20 Cel", "K", 293.15, 1e-9; "Cel to K")]
#[test_case("1 kCel", "Cel", 1000.0, 1e-9; "metric kCel to Cel")]
#[test_case("760 mm[Hg]", "atm", 760.0 * 133.3220 / 101_325.0, 1e-9; "mmHg to atm")]
#[test_case("1 att", "kPa", 98.0665, 1e-9; "technical atm to kPa")]
#[test_case("1 bar", "kPa", 100.0, 1e-9; "bar to kPa")]
#[test_case("10 m[H2O]", "kPa", 98.0665, 1e-9; "water column to kPa")]
#[test_case("14.6959487755 [psi]", "atm", 1.0, 1e-9; "psi to atm")]
#[test_case("2 B", "1", 100.0, 1e-9; "bel to ratio")]
#[test_case("20 dB", "1", 100.0, 1e-9; "decibel to ratio")]
#[test_case("1 Np", "1", std::f64::consts::E, 1e-9; "neper to ratio")]
#[test_case("20 dB[SPL]", "mPa", 0.2, 1e-9; "dB SPL to mPa")]
#[test_case("0 dB[V]", "V", 1.0, 1e-9; "0 dBV to V")]
#[test_case("60 dB[mV]", "V", 1.0, 1e-9; "60 dBmV to V")]
#[test_case("120 dB[uV]", "V", 1.0, 1e-9; "120 dBuV to V")]
#[test_case("0 dB[10.nV]", "nV", 10.0, 1e-9; "0 dB 10nV")]
#[test_case("30 dB[W]", "kW", 1.0, 1e-9; "30 dBW to kW")]
#[test_case("0 dB[kW]", "W", 1000.0, 1e-9; "0 dBkW to W")]
#[test_case("180 deg", "rad", std::f64::consts::PI, 1e-9; "deg to rad")]
#[test_case("1 deg", "'", 60.0, 1e-9; "deg to arcmin")]
#[test_case("1 '", "''", 60.0, 1e-9; "arcmin to arcsec")]
#[test_case("200 gon", "deg", 180.0, 1e-9; "gon to deg")]
#[test_case("100 [p'diop]", "deg", 45.0, 1e-9; "prism diopter to deg")]
#[test_case("100 %[slope]", "rad", std::f64::consts::FRAC_PI_4, 1e-9; "percent slope to rad")]
#[test_case("180 mg/dL", "g/L", 1.8, 1e-9; "glucose mass concentration")]
#[test_case("1 mmol/L", "umol/mL", 1.0, 1e-9; "molar concentration")]
#[test_case("4.5 10*6{cells}/uL", "10*12/L", 4.5, 1e-9; "annotated RBC count")]
#[test_case("10 [iU]/L", "m[IU]/mL", 10.0, 1e-9; "international units concentration")]
#[test_case("1e-4 mol/L", "[pH]", 4.0, 1e-9; "acidic pH")]
#[test_case("3 [hp'_X]", "1", 1e-3, 1e-9; "hp_X to ratio")]
#[test_case("2 [hp'_C]", "1", 1e-4, 1e-9; "hp_C to ratio")]
#[test_case("2 [hp'_M]", "1", 1e-6, 1e-9; "hp_M to ratio")]
#[test_case("1 [hp'_Q]", "1", 2e-5, 1e-9; "hp_Q to ratio")]
#[test_case("3 [m/s2/Hz^(1/2)]", "m2/s3", 9.0, 1e-9; "spectral acceleration sqrt")]
#[test_case("1 KiBy", "bit", 8192.0, 1e-9; "KiBy to bit")]
#[test_case("1 MiBy", "KiBy", 1024.0, 1e-9; "MiBy to KiBy")]
#[test_case("1 GiBy", "MiBy", 1024.0, 1e-9; "GiBy to MiBy")]
#[test_case("1 TiBy", "GiBy", 1024.0, 1e-9; "TiBy to GiBy")]
#[test_case("8 bit_s", "1", 256.0, 1e-9; "logarithmic bit_s")]
#[test_case("100 Bd", "min-1", 6000.0, 1e-9; "baud to per minute")]
fn functional_conversions(input: &str, target: &str, expected: f64, tol: f64) {
    let system = UnitSystem::<f64>::default();
    let q = system.parse(input).unwrap();
    let converted = system.convert(&q, target).unwrap();
    assert_rel_close(
        converted,
        expected,
        tol,
        &format!("{} -> {}", input, target),
    );
}

#[test]
fn functional_valid_unit_expressions() {
    let system = UnitSystem::<f64>::default();
    let valid_units = [
        "1",
        "10*3/uL",
        "10^6{WBC}/mL",
        "4.[pi].10*-7.N/A2",
        "kg.m2/s3",
        "m/s/s",
        "/s",
        "/(m.s)",
        "((mg)/(dL))",
        "mg/{dl}",
        "{cells}/(mL)",
        "{}",
        "Cel",
        "kCel",
        "(Cel{body_temp})",
        "[pH]{arterial}",
        "dB[SPL]{A}",
        "[iU]/L",
        "m[IU]/mL",
        "%",
        "%[slope]",
        "KiBy/s",
    ];
    for unit in valid_units {
        assert!(
            system.validate_unit(unit).is_ok(),
            "expected valid unit {:?}",
            unit
        );
        assert!(
            system.make_quantity(2.0, unit).is_ok(),
            "expected make_quantity ok for {:?}",
            unit
        );
    }
}

#[test]
fn functional_invalid_unit_expressions() {
    let system = UnitSystem::<f64>::default();
    let invalid_units = [
        "",
        "   ",
        "[]",
        "m[]",
        "m[[]]",
        "m[unclosed",
        "m{{}}",
        "m{unclosed",
        "()",
        "m()",
        "(m)2",
        "(m){a}{b}",
        "2{a}{b}",
        "{a}2",
        "2m",
        "10*m",
        "10*[pi]",
        "10^m",
        "(/s)",
        "//s",
        "/.s",
        "m/",
        ".m",
        "m.",
        "m..s",
        "m//s",
        "0.m",
        "m.0",
        "m/0",
        "m0",
        "m+0",
        "m-0",
        "m+",
        "m-",
        "m128",
        "m-129",
        "Cel1",
        "Cel+1",
        "(Cel1)",
        "Cel/s",
        "1/Cel",
        "4/Cel",
        "(m/m).Cel",
        "Cel.B",
        "4.Cel",
        "Cel.4",
        "Cel/2",
        "10*3.Cel",
        "(8/2).Cel",
        "Cel.{a}",
        "k[in_i]",
        "k[arb'U]",
        "k%",
        "k[ppm]",
        "k10*3",
        "k[lbf_av]",
        "kAo",
        "kb",
        "[iU].[CFU]",
        "[iU]/[arb'U]",
        "unknown_unit",
        "µm",
        "°C",
    ];
    for unit in invalid_units {
        assert!(
            system.validate_unit(unit).is_err(),
            "expected validate_unit error for {:?}",
            unit
        );
        assert!(
            system.make_quantity(1.0, unit).is_err(),
            "expected make_quantity error for {:?}",
            unit
        );
        assert!(
            system
                .convert(&Quantity::new(1.0, Dimension::meter()), unit)
                .is_err(),
            "expected convert error for {:?}",
            unit
        );
    }
}

#[test]
fn manual_ast_invariant_validation() {
    let system = UnitSystem::<f64>::default();
    for bad_factor in ["", "0", "000", "0.0", "-5", "1.5", "NaN", "inf", "1e2"] {
        let ast = AST::factor(bad_factor.as_bytes());
        assert!(
            ast.as_unit_quantity(&system).is_err(),
            "expected factor error for {:?}",
            bad_factor
        );
        assert!(
            ast.make_quantity(1.0, &system).is_err(),
            "expected factor make_quantity error for {:?}",
            bad_factor
        );
    }

    for zero_exp in [AST::unit(b"m", 0, None), AST::unit(b"Cel", 0, None)] {
        assert!(zero_exp.as_unit_quantity(&system).is_err());
        assert!(zero_exp.make_quantity(1.0, &system).is_err());
    }

    for invalid_unit in [AST::unit(b"", 1, None), AST::unit(b"", 2, Some(b"pcs"))] {
        assert!(invalid_unit.as_unit_quantity(&system).is_err());
        assert!(invalid_unit.make_quantity(1.0, &system).is_err());
    }

    for special_exp in [b"Cel1".as_slice(), b"Cel+1", b"kCel1", b"(Cel1)"] {
        assert!(
            system.parser(special_exp).parse_to_ast().is_err(),
            "expected parse_to_ast error for {:?}",
            std::str::from_utf8(special_exp)
        );
    }

    // Empty input without fragment or with invalid fragment behaves safely without panicking
    let err = AST::factor(b"0").as_unit_quantity(&system).unwrap_err();
    assert_eq!(err.position(), 0);
    let _ = format!("{}", err);
}

#[test]
fn adversarial_fuzz_no_panics() {
    let cs = UnitSystem::<f64>::default();
    let ci = UnitSystemFactory::<f64>::new()
        .case_sensitive(false)
        .build();
    let tokens: [&[u8]; 32] = [
        b"1",
        b"0",
        b"-3.5e-2",
        b"m",
        b"s",
        b"km",
        b"Cel",
        b"[degF]",
        b"[pH]",
        b"[iU]",
        b"[CFU]",
        b"10*",
        b"10^",
        b"/",
        b".",
        b"(",
        b")",
        b"[",
        b"]",
        b"{",
        b"}",
        b"+",
        b"-",
        b"127",
        b"-128",
        b" ",
        b"\t",
        b"\n",
        "μ".as_bytes(),
        "é".as_bytes(),
        &[0xff],
        &[0x00],
    ];

    let mut state: u64 = 0x517c_c1b7_2722_0a95;
    let mut next_u64 = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };

    let ref_q = cs.parse("1 m/s").unwrap();
    for iter in 0..5_000 {
        let len = (next_u64() as usize % 8) + 1;
        let mut bytes = Vec::with_capacity(32);
        for _ in 0..len {
            let tok = tokens[next_u64() as usize % tokens.len()];
            bytes.extend_from_slice(tok);
        }
        if iter % 5 == 0 {
            let idx = next_u64() as usize % bytes.len().max(1);
            bytes[idx] = (next_u64() & 0xff) as u8;
        }

        let sys = if iter % 2 == 0 { &cs } else { &ci };
        let res = sys.parse_bytes(&bytes);
        if let Ok(q) = &res {
            let _ = format!("{}", q);
            let _ = format!("{:#}", q);
        } else if let Err(err) = res {
            assert!(err.position() <= err.text().len());
            let _ = format!("{}", err);
        }

        let _ = sys.parser(&bytes).ignore_ws(false).parse_value();
        let _ = sys.parser(&bytes).exhaustive(false).parse_unit();
        if let Ok(ast) = sys.parser(&bytes).parse_to_ast() {
            let _ = ast.as_unit_quantity(sys);
            let _ = ast.make_quantity(2.5, sys);
        }

        if let Ok(s) = std::str::from_utf8(&bytes) {
            let _ = sys.validate_unit(s);
            let _ = sys.make_quantity(1.5, s);
            let _ = sys.convert(&ref_q, s);
            let _ = sys.get_descriptions(s);
        }
    }
}

#[test]
fn published_validation_cases() {
    let system = UnitSystem::<f64>::default();
    for line in include_str!("fixtures/ucum-validation.tsv").lines() {
        if line.starts_with('#') {
            continue;
        }
        let (id, case) = line.split_once('\t').unwrap();
        let (expected, unit) = case.split_once('\t').unwrap();
        let result = system.validate_unit(unit);
        assert_eq!(
            result.is_ok(),
            expected.parse::<bool>().unwrap(),
            "{id} {unit:?}: {result:?}"
        );
    }
}

#[test]
fn arbitrary_ratios_preserve_identity() {
    let system = UnitSystem::<f64>::default();
    let ratio = system.parse("1 [iU]/[iU]").unwrap();
    assert!(system.convert(&ratio, "%").is_err());
    assert!(system.convert(&ratio, "[CFU]/[CFU]").is_err());
    assert!(ratio.checked_add(system.parse("1").unwrap()).is_none());
    assert_eq!(system.convert(&ratio, "[IU]/[iU]").unwrap(), 1.0);
    assert_eq!(system.parse(&format!("{ratio:#}")).unwrap(), ratio);
}

#[test]
fn special_conversion_domains() {
    let system = UnitSystem::<f64>::default();
    for (quantity, target) in [
        ("-1", "B"),
        ("0", "dB"),
        ("-1 V", "B[V]"),
        ("0 mol/L", "[pH]"),
        ("-1 m2/s3", "[m/s2/Hz^(1/2)]"),
        ("90 deg", "%[slope]"),
        ("-90 deg", "[p'diop]"),
    ] {
        let error = system
            .convert(&system.parse(quantity).unwrap(), target)
            .unwrap_err();
        assert_eq!(error.text(), target.as_bytes());
    }
    let sqrt_unit = "[m/s2/Hz^(1/2)]";
    assert!(system.make_quantity(-2.0, sqrt_unit).is_err());
    assert!(system.parse("-2 [m/s2/Hz^(1/2)]").is_err());
    assert!(system[sqrt_unit].try_make_quantity(-2.0).is_err());
    assert!(system["B"].try_from_standard(0.0).is_err());
    for value in [0.0, 2.0] {
        let q = system.make_quantity(value, sqrt_unit).unwrap();
        assert_eq!(system.convert(&q, sqrt_unit).unwrap(), value);
    }
    let q = system.make_quantity(-2.0, "B").unwrap();
    assert_rel_close(
        system.convert(&q, "1").unwrap(),
        0.01,
        1e-15,
        "negative bels",
    );
}

#[test]
fn negative_powers_retain_subnormal_magnitudes() {
    let single = UnitSystem::<f32>::default();
    let q = single.make_quantity(1.0, "km-13").unwrap();
    assert_eq!(single.convert(&q, "m-13").unwrap(), 1e-39_f32);
    assert_eq!(single.convert(&q, "km-13").unwrap(), 1.0);

    let double = UnitSystem::<f64>::default();
    let q = double.make_quantity(1.0, "Ym-13").unwrap();
    assert_rel_close(double.convert(&q, "m-13").unwrap(), 1e-312, 1e-11, "Ym-13");
    assert_eq!(double.convert(&q, "Ym-13").unwrap(), 1.0);
}

#[test]
fn standalone_and_compound_ratio_scales_agree() {
    let system = UnitSystem::<f64>::default();
    for unit in ["kL", "kL.1", "(kL)"] {
        let q = system.make_quantity(1e307, unit).unwrap();
        assert_eq!(system.convert(&q, "m3").unwrap(), 1e307);
        assert_eq!(system.convert(&q, unit).unwrap(), 1e307);
    }
}

#[test]
fn numeric_factors_can_not_scale_special_units() {
    // UCUM does not define a number times a special unit, so all uses are rejected
    let system = UnitSystem::<f64>::default();
    let ci = UnitSystemFactory::<f64>::new()
        .case_sensitive(false)
        .build();
    let temp = system.parse("281.15 K").unwrap();
    for unit in [
        "4.Cel",
        "Cel.4",
        "(8/2).Cel",
        "Cel/(1/4)",
        "4000.mCel",
        "2.[degF]",
    ] {
        let error = system.validate_unit(unit).unwrap_err();
        assert_eq!(
            error.message(),
            "special unit cannot be combined with other units or exponents"
        );
        assert!(system.make_quantity(2.0, unit).is_err(), "{unit}");
        assert!(system.convert(&temp, unit).is_err(), "{unit}");
        assert!(system.parse(&format!("2 {unit}")).is_err(), "{unit}");
        assert!(
            ci.parse(&format!("2 {}", unit.to_uppercase())).is_err(),
            "{unit}"
        );
    }
}

#[test]
fn annotated_factors_and_groups_keep_their_values() {
    let system = UnitSystem::<f64>::default();
    for (unit, plain) in [("/100{WBC}", "/100"), ("g/(8.h){shift}", "g/(8.h)")] {
        let expected = system.make_quantity(2.0, plain).unwrap();
        assert_eq!(system.make_quantity(2.0, unit).unwrap(), expected);
        assert_eq!(system.convert(&expected, unit).unwrap(), 2.0);
    }
}

#[test]
fn leading_solidus_errors_reference_the_input() {
    let system = UnitSystem::<f64>::default();
    let q = system.parse("1 m").unwrap();
    for target in ["/s", "  /s", "/s.g"] {
        let error = system.convert(&q, target).unwrap_err();
        assert_eq!(error.text(), target.as_bytes());
        assert_eq!(error.position(), target.find('/').unwrap());
    }
}

#[test]
fn special_domain_errors_in_single_precision() {
    // 1e15 YCel is 10^39 Cel, which overflows f32: the value is not finite and is rejected
    let system = UnitSystem::<f32>::default();
    let error = system.make_quantity(1e15, "YCel").unwrap_err();
    assert_eq!(
        error.text(),
        b"YCel",
        "the error points at the special unit"
    );
    assert!(system.make_quantity(1e3, "YCel").is_ok());
}

#[test]
fn prefixed_and_annotated_special_units_round_trip() {
    let system = UnitSystem::<f64>::default();
    for unit in [
        "kCel",
        "mCel",
        "(Cel)",
        "[degF]{body}",
        "[pH]",
        "dB[W]",
        "cNp",
    ] {
        for value in [-3.5, 0.0, 1.0, 42.0] {
            let q = system.make_quantity(value, unit).unwrap();
            // the offset of a temperature scale (273.15 K) dwarfs small prefixed values
            // such as -3.5 mCel, so the round trip loses a few digits of precision
            assert_rel_close(system.convert(&q, unit).unwrap(), value, 1e-9, unit);
        }
    }
}

#[test]
fn special_units_are_invalid_in_parse_unit() {
    // a unit-only parse yields a ratio Quantity, which can not hold a special scale
    let system = UnitSystem::<f64>::default();
    for unit in ["Cel", "kCel", "(Cel)", "Cel{room}"] {
        assert!(
            system.parser(unit.as_bytes()).parse_unit().is_err(),
            "{unit}"
        );
    }
}
