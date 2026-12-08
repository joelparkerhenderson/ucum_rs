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
/// Special units (on non-ratio scales, such as `Cel`) can only be used alone
/// (possibly prefixed and/or annotated), since multiplying, dividing or raising them
/// is not meaningful.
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
    /// Special units (e.g. `Cel`) are handled correctly
    /// when they constitute the whole AST.
    ///
    /// # Errors
    /// Returns an error if the AST contains an unrecognized or invalid unit,
    /// an invalid or zero factor, an incompatible combination of arbitrary units,
    /// a dimension exponent overflow, or a special unit used inside a compound term.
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
        if let AST::Unit {
            label, exponent, ..
        } = self
            && !label.is_empty()
            && *exponent == 1
        {
            let label_str: &str =
                from_utf8(label).map_err(|_| located_error("invalid unit label", label, input))?;
            // handle special unit correctly
            let (pd, ud) = system
                .get_descriptions(label_str)
                .ok_or_else(|| located_error("unrecognized unit label", label, input))?;
            let value: T = if let Some(pd) = pd {
                pd.value() * value
            } else {
                value
            };
            return Ok(ud.make_quantity(value));
        }
        let q = self.as_unit_quantity_in(system, input)?;
        Ok(Quantity::new(q.magnitude() * value, q.dimension()))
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
        match self {
            AST::Factor(txt) => {
                if txt.is_empty() || !txt.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(located_error("can not parse factor", txt.as_bytes(), input));
                }
                if txt.bytes().all(|b| b == b'0') {
                    return Err(located_error("factor can not be 0", txt.as_bytes(), input));
                }
                txt.parse()
                    .map(|value| Quantity::new(value, DIMLESS))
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
                    return Ok(Quantity::new(1.into(), DIMLESS));
                }
                let label_str: &str = from_utf8(label)
                    .map_err(|_| located_error("invalid unit label", label, input))?;
                let (pd, ud) = system
                    .get_descriptions(label_str)
                    .ok_or_else(|| located_error("unrecognized unit label", label, input))?;
                if ud.is_special() {
                    return Err(located_error(SPECIAL_UNIT_ERROR, label, input));
                }
                let mut q = ud.quantity();
                if let Some(pd) = pd {
                    q = Quantity::new(q.magnitude() * pd.value(), q.dimension());
                }
                if *exponent != 1 {
                    if q.dimension().checked_raise(*exponent).is_none() {
                        return Err(located_error(DIMENSION_OVERFLOW, label, input));
                    }
                    q.raise(*exponent);
                }
                Ok(q)
            }
            AST::Product(lhs, rhs) => {
                let lhs_q = lhs.as_unit_quantity_in(system, input)?;
                let rhs_q = rhs.as_unit_quantity_in(system, input)?;
                let lhs_dim = lhs_q.dimension();
                let rhs_dim = rhs_q.dimension();
                lhs_q
                    .checked_mul(rhs_q)
                    .ok_or_else(|| combination_error(lhs_dim, rhs_dim, rhs, input))
            }
            AST::Division(lhs, rhs) => {
                let lhs_q = lhs.as_unit_quantity_in(system, input)?;
                let rhs_q = rhs.as_unit_quantity_in(system, input)?;
                let lhs_dim = lhs_q.dimension();
                let rhs_dim = rhs_q.dimension();
                lhs_q
                    .checked_div(rhs_q)
                    .ok_or_else(|| combination_error(lhs_dim, rhs_dim, rhs, input))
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
