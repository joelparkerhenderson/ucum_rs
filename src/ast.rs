//! Abstract Syntax Tree for UCUM units.

use super::dimension::base::DIMLESS;
use super::*;
use std::str::from_utf8;

/// Error message for dimensions whose exponents do not fit in an `i8`.
const DIMENSION_OVERFLOW: &str = "dimension exponent out of range";

/// Error message for terms combining different arbitrary units.
const DIFFERENT_ARBITRARY_UNITS: &str = "can not combine different arbitrary units";

/// Return the leftmost byte slice of `ast`, for error location reporting.
pub(crate) fn ast_fragment<'a>(ast: &'a AST<'a>) -> &'a [u8] {
    match ast {
        AST::Factor(s) => s.as_bytes(),
        AST::Unit {
            label, annotation, ..
        } => {
            if label.is_empty() {
                annotation.unwrap_or(&[])
            } else {
                label
            }
        }
        AST::Product(lhs, _) | AST::Division(lhs, _) => ast_fragment(lhs),
    }
}

/// The error to report when two dimensions can not be combined.
fn combination_error(lhs: Dimension, rhs: Dimension, rhs_ast: &AST<'_>, input: &[u8]) -> UcumError {
    let msg = match (lhs.arbitrary_unit(), rhs.arbitrary_unit()) {
        (Some(u1), Some(u2)) if u1 != u2 => DIFFERENT_ARBITRARY_UNITS,
        _ => DIMENSION_OVERFLOW,
    };
    located_error(msg, ast_fragment(rhs_ast), input)
}

/// Error message for special units used in algebraic terms.
///
/// Special units (on non-ratio scales, such as `Cel` or `[pH]`) may carry a prefix,
/// an annotation, and numeric scale factors (e.g. `kCel`, `Cel{room}`, `4.Cel`, `Cel/2`),
/// but they cannot be multiplied or divided by other units, divide a term,
/// or be raised to an explicit exponent: their conversion functions are not linear,
/// so such products have no meaning.
pub(crate) const SPECIAL_UNIT_ERROR: &str =
    "special unit cannot be combined with other units or exponents";

/// The abstract syntax tree of a UCUM unit term, as produced by the [`Parser`].
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum AST<'a> {
    /// A positive integer factor, e.g. `2` or `1000` (kept as text, parsed when evaluated).
    Factor(&'a str),
    /// A (possibly prefixed) unit symbol, raised to some exponent, e.g. `km2`.
    Unit {
        /// The symbol of the unit, including its prefix, if any.
        label: &'a [u8],
        /// The exponent of the unit (1 if not specified).
        exponent: i8,
        /// The annotation in curly braces following the unit, if any (it has no effect on the semantics).
        annotation: Option<&'a [u8]>,
    },
    /// The product of two terms (`lhs.rhs`).
    Product(Box<AST<'a>>, Box<AST<'a>>),
    /// The division of two terms (`lhs/rhs`).
    Division(Box<AST<'a>>, Box<AST<'a>>),
}

/// The result of evaluating an [`AST`] against a [`UnitSystem`], before any measurement
/// value is applied.
///
/// A unit on a ratio scale (e.g. `km/h`) is fully described by the quantity of one unit,
/// so a value `v` simply multiplies it. A special unit (e.g. `Cel`) is not linear: its
/// conversion function must be kept until the value is known, so it is resolved separately.
///
/// Lifetimes: `'s` borrows from the unit system, `'a` from the parsed input text.
pub(crate) enum ResolvedUnit<'s, 'a, T> {
    /// A unit on a ratio scale, as the quantity corresponding to one of that unit.
    Ratio(Quantity<T>),
    /// A special unit, possibly prefixed and scaled by numeric factors.
    Special(ScaledSpecial<'s, 'a, T>),
}

/// A special unit together with the linear scale applied to its measurement values.
///
/// For a term such as `4.kCel`, `scale` is `4 × 1000`: a value `v` in that term is
/// `v × scale` in the bare special unit (`Cel`), and only then is the conversion
/// function applied.
pub(crate) struct ScaledSpecial<'s, 'a, T> {
    /// The description of the special unit, holding its conversion function.
    pub(crate) description: &'s UnitDescription<T>,
    /// The unit label as written in the input (prefix included), used to locate errors.
    pub(crate) label: &'a [u8],
    /// The product of the prefix value and all numeric factors applied to the unit.
    pub(crate) scale: T,
}

impl<T> ResolvedUnit<'_, '_, T> {
    /// The dimension of the resolved unit, which for a special unit is the dimension
    /// of its base quantity (e.g. `K` for `Cel`).
    #[must_use]
    pub(crate) fn dimension(&self) -> Dimension {
        match self {
            Self::Ratio(q) => q.dimension(),
            Self::Special(special) => special.description.dimension(),
        }
    }
}

impl<'a> AST<'a> {
    /// Build a boxed [`AST::Factor`].
    ///
    /// # Panics
    /// Panics if `txt` is not ASCII.
    #[must_use]
    pub fn factor(txt: &[u8]) -> Box<AST<'_>> {
        assert!(txt.is_ascii(), "factor must be ASCII");
        let txt: &str = from_utf8(txt).expect("ASCII is valid UTF-8");
        Box::new(AST::Factor(txt))
    }

    /// Build a boxed [`AST::Unit`].
    #[must_use]
    pub fn unit(label: &'a [u8], exponent: i8, annotation: Option<&'a [u8]>) -> Box<AST<'a>> {
        Box::new(AST::Unit {
            label,
            exponent,
            annotation,
        })
    }

    /// Build a boxed [`AST::Product`].
    #[must_use]
    pub fn product(lhs: Box<AST<'a>>, rhs: Box<AST<'a>>) -> Box<AST<'a>> {
        Box::new(AST::Product(lhs, rhs))
    }

    /// Build a boxed [`AST::Division`].
    #[must_use]
    pub fn division(lhs: Box<AST<'a>>, rhs: Box<AST<'a>>) -> Box<AST<'a>> {
        Box::new(AST::Division(lhs, rhs))
    }

    /// Evaluate this AST as a unit, and multiply it by `value`.
    ///
    /// Special units (e.g. `Cel`) are handled correctly, including when prefixed
    /// or scaled by numeric factors: the value is first scaled (e.g. `2` in `4.Cel`
    /// is 8 `Cel`), and then converted with the unit's conversion function.
    ///
    /// # Errors
    /// Returns an error if the AST contains an unrecognized or invalid unit,
    /// an invalid or zero factor, an incompatible combination of arbitrary units,
    /// a dimension exponent overflow, an invalid combination of special units,
    /// or a measurement outside a special unit’s domain.
    pub fn make_quantity<T>(&self, value: T, system: &UnitSystem<T>) -> UcumResult<Quantity<T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        self.make_quantity_in(value, system, &[])
    }

    /// Evaluate this AST as a unit (i.e. with a value of 1).
    ///
    /// # Errors
    /// Returns an error if the AST contains an unrecognized or invalid unit,
    /// an invalid or zero factor, an incompatible combination of arbitrary units,
    /// a dimension exponent overflow, or a special unit (such as `Cel`).
    pub fn as_unit_quantity<T>(&self, system: &UnitSystem<T>) -> UcumResult<Quantity<T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        self.as_unit_quantity_in(system, &[])
    }

    /// Same as [`AST::make_quantity`],
    /// but errors are located in `input` (the text this AST was parsed from), if possible.
    pub(crate) fn make_quantity_in<T>(
        &self,
        value: T,
        system: &UnitSystem<T>,
        input: &[u8],
    ) -> UcumResult<Quantity<T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        match self.resolve(system, input)? {
            ResolvedUnit::Ratio(q) => Ok(Quantity::new(q.magnitude() * value, q.dimension())),
            ResolvedUnit::Special(special) => special
                .description
                .try_make_quantity(special.scale * value)
                .map_err(|e| located_error(e.message(), special.label, input)),
        }
    }

    /// Same as [`AST::as_unit_quantity`],
    /// but errors are located in `input` (the text this AST was parsed from), if possible.
    pub(crate) fn as_unit_quantity_in<T>(
        &self,
        system: &UnitSystem<T>,
        input: &[u8],
    ) -> UcumResult<Quantity<T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        match self.resolve(system, input)? {
            ResolvedUnit::Ratio(q) => Ok(q),
            ResolvedUnit::Special(special) => {
                Err(located_error(SPECIAL_UNIT_ERROR, special.label, input))
            }
        }
    }

    /// Whether this term is a pure number, and so may scale a special unit.
    ///
    /// Numeric terms are factors (`4`), powers of ten (`10*3`, `10^-2`),
    /// lone annotations (`{cells}`, which mean 1), and products and quotients of those.
    /// A term such as `m/m` is not numeric, even though its dimension cancels:
    /// it still contains physical units, which cannot combine with a special unit.
    fn is_numeric_scale(&self) -> bool {
        match self {
            Self::Factor(_) => true,
            Self::Unit { label, .. } => matches!(*label, b"" | b"10*" | b"10^"),
            Self::Product(lhs, rhs) | Self::Division(lhs, rhs) => {
                lhs.is_numeric_scale() && rhs.is_numeric_scale()
            }
        }
    }

    /// Evaluate this AST as a unit, keeping special units apart from ratio-scale units.
    ///
    /// This is the single evaluation routine behind [`AST::make_quantity`],
    /// [`AST::as_unit_quantity`], [`UnitSystem::validate_unit`] and [`UnitSystem::convert`],
    /// so that all of them agree on which terms are valid.
    /// Errors are located in `input`, the text this AST was parsed from.
    pub(crate) fn resolve<'s, T>(
        &self,
        system: &'s UnitSystem<T>,
        input: &[u8],
    ) -> UcumResult<ResolvedUnit<'s, 'a, T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        use ResolvedUnit::{Ratio, Special};
        match self {
            AST::Factor(txt) => {
                if txt.is_empty() || !txt.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(located_error("can not parse factor", txt.as_bytes(), input));
                }
                if txt.bytes().all(|b| b == b'0') {
                    return Err(located_error("factor can not be 0", txt.as_bytes(), input));
                }
                txt.parse()
                    .map(|value| Ratio(Quantity::new(value, DIMLESS)))
                    .map_err(|e| {
                        located_error("can not parse factor", txt.as_bytes(), input)
                            .with_cause(Box::new(e))
                    })
            }
            AST::Unit {
                label,
                exponent,
                annotation,
            } => {
                if *exponent == 0 {
                    let frag = if label.is_empty() {
                        annotation.unwrap_or(&[])
                    } else {
                        label
                    };
                    return Err(located_error("exponent can not be 0", frag, input));
                }
                if label.is_empty() {
                    if annotation.is_none() {
                        return Err(located_error("empty unit label", label, input));
                    }
                    if *exponent != 1 {
                        return Err(located_error(
                            "annotation can not have an exponent",
                            annotation.unwrap_or(&[]),
                            input,
                        ));
                    }
                    return Ok(Ratio(Quantity::new(1.into(), DIMLESS)));
                }
                let label_str: &str = from_utf8(label)
                    .map_err(|_| located_error("invalid unit label", label, input))?;
                let (pd, ud) = system
                    .get_descriptions(label_str)
                    .ok_or_else(|| located_error("unrecognized unit label", label, input))?;
                if ud.is_special() {
                    if *exponent != 1 {
                        return Err(located_error(SPECIAL_UNIT_ERROR, label, input));
                    }
                    return Ok(Special(ScaledSpecial {
                        description: ud,
                        label,
                        scale: pd.map_or_else(|| 1.into(), PrefixDescription::value),
                    }));
                }
                let mut q = ud.quantity();
                if let Some(pd) = pd {
                    q = Quantity::new(q.magnitude() * pd.value(), q.dimension());
                }
                if *exponent != 1 {
                    q = q
                        .checked_raise(*exponent)
                        .ok_or_else(|| located_error(DIMENSION_OVERFLOW, label, input))?;
                }
                Ok(Ratio(q))
            }
            AST::Product(lhs, rhs) | AST::Division(lhs, rhs) => {
                let divide = matches!(self, AST::Division(..));
                match (lhs.resolve(system, input)?, rhs.resolve(system, input)?) {
                    // Ordinary unit algebra: combine magnitudes and dimensions.
                    (Ratio(left), Ratio(right)) => {
                        let (ld, rd) = (left.dimension(), right.dimension());
                        let combined = if divide {
                            left.checked_div(right)
                        } else {
                            left.checked_mul(right)
                        };
                        combined
                            .map(Ratio)
                            .ok_or_else(|| combination_error(ld, rd, rhs, input))
                    }
                    // A special unit times or divided by a number, e.g. `Cel.4` or `Cel/2`.
                    (Special(mut special), Ratio(factor)) if rhs.is_numeric_scale() => {
                        special.scale = if divide {
                            special.scale / factor.magnitude()
                        } else {
                            special.scale * factor.magnitude()
                        };
                        Ok(Special(special))
                    }
                    // A number times a special unit, e.g. `4.Cel`. A number divided by a
                    // special unit (`2/Cel`) would invert it, so it falls through to an error.
                    (Ratio(factor), Special(mut special)) if !divide && lhs.is_numeric_scale() => {
                        special.scale = factor.magnitude() * special.scale;
                        Ok(Special(special))
                    }
                    // Anything else involving a special unit: a physical unit, another
                    // special unit, or an inversion. Report the (first) special unit.
                    (Special(special), _) | (_, Special(special)) => {
                        Err(located_error(SPECIAL_UNIT_ERROR, special.label, input))
                    }
                }
            }
        }
    }
}

/// Build an error about `fragment`, located in `input` if `fragment` is a sub-slice of it,
/// or in `fragment` itself otherwise.
pub(crate) fn located_error(message: &'static str, fragment: &[u8], input: &[u8]) -> UcumError {
    if !input.is_empty() {
        let input_start = input.as_ptr() as usize;
        let fragment_start = fragment.as_ptr() as usize;
        if fragment_start >= input_start
            && fragment_start + fragment.len() <= input_start + input.len()
        {
            return UcumError::new(message, input, fragment_start - input_start);
        }
        if fragment.is_empty() {
            return UcumError::new(message, input, 0);
        }
    } else if fragment.is_empty() {
        return message.into();
    }
    UcumError::new(message, fragment, 0)
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    /// Parse `txt` as a unit term with the default (case-sensitive) system.
    fn with_ast<R>(txt: &str, f: impl FnOnce(&AST<'_>, &UnitSystem<f64>) -> R) -> R {
        let system = UnitSystem::<f64>::default();
        let ast = system.parser(txt.as_bytes()).parse_to_ast().unwrap();
        f(&ast, &system)
    }

    #[test_case("4"; "factor")]
    #[test_case("10*3"; "power of ten star")]
    #[test_case("10^-2"; "power of ten caret")]
    #[test_case("{cells}"; "lone annotation")]
    #[test_case("8/2"; "quotient of factors")]
    #[test_case("2.10*3.{a}"; "product of numeric terms")]
    fn is_numeric_scale_true(txt: &str) {
        with_ast(txt, |ast, _| assert!(ast.is_numeric_scale(), "{txt}"));
    }

    #[test_case("m"; "unit")]
    #[test_case("m/m"; "cancelling units")]
    #[test_case("%"; "dimensionless unit")]
    #[test_case("[pi]"; "dimensionless constant")]
    #[test_case("2.m"; "factor times unit")]
    fn is_numeric_scale_false(txt: &str) {
        with_ast(txt, |ast, _| assert!(!ast.is_numeric_scale(), "{txt}"));
    }

    #[test_case("Cel", 1.0; "bare")]
    #[test_case("kCel", 1000.0; "prefixed")]
    #[test_case("4.Cel", 4.0; "factor before")]
    #[test_case("Cel.4", 4.0; "factor after")]
    #[test_case("Cel/4", 0.25; "divided")]
    #[test_case("10*3.mCel", 1.0; "power of ten and prefix")]
    #[test_case("2.(Cel/4)", 0.5; "nested")]
    #[test_case("Cel{room}.{a}", 1.0; "annotations")]
    fn resolve_special_scale(txt: &str, scale: f64) {
        with_ast(txt, |ast, system| {
            match ast.resolve(system, txt.as_bytes()).unwrap() {
                ResolvedUnit::Special(special) => {
                    assert!(
                        (special.scale - scale).abs() < 1e-12,
                        "{txt}: {}",
                        special.scale
                    );
                    assert_eq!(special.description.dimension(), Dimension::kelvin());
                }
                ResolvedUnit::Ratio(_) => panic!("{txt} resolved to a ratio unit"),
            }
        });
    }

    #[test_case("km/h", 1000.0 / 3600.0; "speed")]
    #[test_case("4.m", 4.0; "factor")]
    #[test_case("{a}", 1.0; "annotation")]
    fn resolve_ratio(txt: &str, magnitude: f64) {
        with_ast(txt, |ast, system| {
            match ast.resolve(system, txt.as_bytes()).unwrap() {
                ResolvedUnit::Ratio(q) => assert!((q.magnitude() - magnitude).abs() < 1e-12),
                ResolvedUnit::Special(_) => panic!("{txt} resolved to a special unit"),
            }
        });
    }

    // Each case gives the byte offset where the error is reported:
    // always the special unit, never the term it was combined with.
    #[test_case("2/Cel", 2; "inverted by division")]
    #[test_case("Cel.m", 0; "times a unit")]
    #[test_case("m.Cel", 2; "unit times special")]
    #[test_case("Cel.Cel", 0; "two special units")]
    #[test_case("(m/m).Cel", 6; "cancelling units")]
    #[test_case("Cel.%", 0; "dimensionless unit")]
    fn resolve_special_rejected(txt: &str, position: usize) {
        with_ast(txt, |ast, system| {
            let error = ast.resolve(system, txt.as_bytes()).err().unwrap();
            assert_eq!(error.message(), SPECIAL_UNIT_ERROR, "{txt}");
            assert_eq!(error.position(), position, "{txt}");
        });
    }

    #[test]
    fn as_unit_quantity_rejects_special() {
        // a unit Quantity can not represent the offset of a special unit, even when scaled
        with_ast("4.Cel", |ast, system| {
            assert!(ast.as_unit_quantity(system).is_err())
        });
    }

    #[test_case("4.Cel", 2.0, 281.15; "scaled before conversion")]
    #[test_case("Cel/2", 4.0, 275.15; "divided before conversion")]
    #[test_case("km", 2.0, 2000.0; "ratio unit")]
    fn make_quantity(txt: &str, value: f64, kelvin_or_meter: f64) {
        with_ast(txt, |ast, system| {
            let q = ast.make_quantity(value, system).unwrap();
            assert!((q.magnitude() - kelvin_or_meter).abs() < 1e-9, "{txt}");
        });
    }

    #[test]
    fn make_quantity_checks_special_domain() {
        // the square-root scale is undefined for negative values
        with_ast("[m/s2/Hz^(1/2)]", |ast, system| {
            assert!(ast.make_quantity(-1.0, system).is_err());
            assert!(ast.make_quantity(1.0, system).is_ok());
        });
    }

    #[test_case("m", b"m"; "unit")]
    #[test_case("{a}", b"a"; "annotation")]
    #[test_case("km/s", b"km"; "leftmost of division")]
    #[test_case("2.m", b"2"; "leftmost factor")]
    fn ast_fragment_is_leftmost(txt: &str, fragment: &[u8]) {
        with_ast(txt, |ast, _| assert_eq!(ast_fragment(ast), fragment));
    }
}
