//! Abstract Syntax Tree for UCUM units.

use super::dimension::base::DIMLESS;
use super::*;
use std::str::from_utf8;

/// Error message for dimensions whose exponents do not fit in an `i8`.
const DIMENSION_OVERFLOW: &str = "dimension exponent out of range";

/// Error message for terms combining different arbitrary units.
const DIFFERENT_ARBITRARY_UNITS: &str = "can not combine different arbitrary units";

/// The error to report when two dimensions can not be combined.
fn combination_error(lhs: Dimension, rhs: Dimension) -> UcumError {
    match (lhs.arbitrary_unit(), rhs.arbitrary_unit()) {
        (Some(u1), Some(u2)) if u1 != u2 => DIFFERENT_ARBITRARY_UNITS.into(),
        _ => DIMENSION_OVERFLOW.into(),
    }
}

/// Error message for special units used in algebraic terms.
///
/// Special units (on non-ratio scales, such as `Cel`) can only be used alone
/// (possibly prefixed and/or annotated), since multiplying, dividing or raising them
/// is not meaningful.
const SPECIAL_UNIT_ERROR: &str = "special unit cannot be combined with other units or exponents";

/// The abstract syntax tree of a UCUM unit term, as produced by the [`Parser`].
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum AST<'a> {
    /// A numeric factor, e.g. `10*3` or `1000` (kept as text, parsed when evaluated).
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
    pub fn factor(txt: &[u8]) -> Box<AST<'_>> {
        assert!(txt.is_ascii(), "factor must be ASCII");
        let txt: &str = from_utf8(txt).expect("ASCII is valid UTF-8");
        Box::new(AST::Factor(txt))
    }

    /// Build a boxed [`AST::Unit`].
    pub fn unit(label: &'a [u8], exponent: i8, annotation: Option<&'a [u8]>) -> Box<AST<'a>> {
        Box::new(AST::Unit {
            label,
            exponent,
            annotation,
        })
    }

    /// Build a boxed [`AST::Product`].
    pub fn product(lhs: Box<AST<'a>>, rhs: Box<AST<'a>>) -> Box<AST<'a>> {
        Box::new(AST::Product(lhs, rhs))
    }

    /// Build a boxed [`AST::Division`].
    pub fn division(lhs: Box<AST<'a>>, rhs: Box<AST<'a>>) -> Box<AST<'a>> {
        Box::new(AST::Division(lhs, rhs))
    }

    /// Evaluate this AST as a unit, and multiply it by `value`.
    ///
    /// Special units (e.g. `Cel`) are handled correctly
    /// when they constitute the whole AST.
    pub fn make_quantity<T>(&self, value: T, system: &UnitSystem<T>) -> UcumResult<Quantity<T>>
    where
        T: Clone
            + Div<T, Output = T>
            + From<i32>
            + From<T>
            + FromStr
            + Mul<T, Output = T>
            + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        self.make_quantity_in(value, system, &[])
    }

    /// Evaluate this AST as a unit (i.e. with a value of 1).
    pub fn as_unit_quantity<T>(&self, system: &UnitSystem<T>) -> UcumResult<Quantity<T>>
    where
        T: Clone
            + Div<T, Output = T>
            + From<i32>
            + From<T>
            + FromStr
            + Mul<T, Output = T>
            + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        self.as_unit_quantity_in(system, &[])
    }

    /// Same as [`make_quantity`](#method.make_quantity),
    /// but errors are located in `input` (the text this AST was parsed from), if possible.
    pub(crate) fn make_quantity_in<T>(
        &self,
        value: T,
        system: &UnitSystem<T>,
        input: &[u8],
    ) -> UcumResult<Quantity<T>>
    where
        T: Clone
            + Div<T, Output = T>
            + From<i32>
            + From<T>
            + FromStr
            + Mul<T, Output = T>
            + MulAssign,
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
        let mut q = self.as_unit_quantity_in(system, input)?;
        q *= value;
        Ok(q)
    }

    /// Same as [`as_unit_quantity`](#method.as_unit_quantity),
    /// but errors are located in `input` (the text this AST was parsed from), if possible.
    pub(crate) fn as_unit_quantity_in<T>(
        &self,
        system: &UnitSystem<T>,
        input: &[u8],
    ) -> UcumResult<Quantity<T>>
    where
        T: Clone
            + Div<T, Output = T>
            + From<i32>
            + From<T>
            + FromStr
            + Mul<T, Output = T>
            + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        match self {
            AST::Factor(txt) => txt
                .parse()
                .map(|value| Quantity::new(value, DIMLESS))
                .map_err(|e| {
                    located_error("Can not parse factor", txt.as_bytes(), input)
                        .with_cause(Box::new(e))
                }),
            AST::Unit {
                label, exponent, ..
            } => {
                if label.is_empty() {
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
                    q *= pd.value();
                }
                if *exponent != 1 {
                    if q.dimension().checked_raise(*exponent).is_none() {
                        return Err(located_error(DIMENSION_OVERFLOW, label, input));
                    }
                    q.raise(*exponent)
                }
                Ok(q)
            }
            AST::Product(lhs, rhs) => {
                let lhs = lhs.as_unit_quantity_in(system, input)?;
                let rhs = rhs.as_unit_quantity_in(system, input)?;
                if lhs.dimension().checked_mul(rhs.dimension()).is_none() {
                    return Err(combination_error(lhs.dimension(), rhs.dimension()));
                }
                Ok(lhs * rhs)
            }
            AST::Division(lhs, rhs) => {
                let lhs = lhs.as_unit_quantity_in(system, input)?;
                let rhs = rhs.as_unit_quantity_in(system, input)?;
                if lhs.dimension().checked_div(rhs.dimension()).is_none() {
                    return Err(combination_error(lhs.dimension(), rhs.dimension()));
                }
                Ok(lhs / rhs)
            }
        }
    }
}

/// Build an error about `fragment`, located in `input` if `fragment` is a sub-slice of it,
/// or in `fragment` itself otherwise.
fn located_error(message: &'static str, fragment: &[u8], input: &[u8]) -> UcumError {
    let input_start = input.as_ptr() as usize;
    let fragment_start = fragment.as_ptr() as usize;
    if fragment_start >= input_start && fragment_start + fragment.len() <= input_start + input.len()
    {
        UcumError::new(message, input, fragment_start - input_start)
    } else {
        UcumError::new(message, fragment, 0)
    }
}
