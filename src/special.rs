//! Special units conversion functions.
//! See <http://unitsofmeasure.org/ucum.html#section-Special-Units-on-non-ratio-Scales>

use super::*;
use std::fmt;

/// The conversion function of a special unit.
///
/// A special unit is described by a base quantity `b` (its magnitude and dimension)
/// and a converter.
/// A value `v` expressed in the special unit corresponds to the quantity
/// `to_standard(v)` times `b`;
/// conversely, a quantity `q` corresponds to the value `from_standard(q / b)`.
pub trait Converter<T> {
    /// Convert a value expressed in the special unit
    /// into a multiple of the unit's base quantity.
    fn to_standard(&self, value: T) -> T;
    /// Convert a multiple of the unit's base quantity
    /// into a value expressed in the special unit.
    #[allow(clippy::wrong_self_convention)]
    fn from_standard(&self, value: T) -> T;
}

impl<T> fmt::Debug for Box<dyn Converter<T>> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[converter]")
    }
}

/// The converter of degrees Celsius.
///
/// Kept for backward compatibility; [`Function::Cel`] is now used instead.
#[derive(Clone, Debug)]
pub struct Celsius<T> {
    delta: T,
}

impl<T> Celsius<T>
where
    T: Add<T, Output = T> + Clone + FromStr + Sub<T, Output = T> + 'static,
    <T as FromStr>::Err: fmt::Debug,
{
    /// Build a boxed converter for degrees Celsius.
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Box<dyn Converter<T>> {
        Box::new(Celsius {
            delta: "273.15".parse().unwrap(),
        })
    }
}

impl<T> Converter<T> for Celsius<T>
where
    T: Add<T, Output = T> + Clone + Sub<T, Output = T>,
{
    fn to_standard(&self, value: T) -> T {
        value + self.delta.clone()
    }
    fn from_standard(&self, value: T) -> T {
        value - self.delta.clone()
    }
}

/// Real numbers supporting the transcendental functions
/// needed by some UCUM special units (e.g. logarithmic units).
///
/// It is implemented for `f32` and `f64`.
/// Implement it for your own numeric type in order to use that type in a
/// [`UnitSystem`].
pub trait Real: Sized {
    /// The exponential function.
    fn exp(self) -> Self;
    /// The natural logarithm.
    fn ln(self) -> Self;
    /// The tangent (of an angle in radians).
    fn tan(self) -> Self;
    /// The arctangent (in radians).
    fn atan(self) -> Self;
    /// The square root.
    fn sqrt(self) -> Self;
}

macro_rules! impl_real {
    ($t: ty) => {
        impl Real for $t {
            fn exp(self) -> Self {
                <$t>::exp(self)
            }
            fn ln(self) -> Self {
                <$t>::ln(self)
            }
            fn tan(self) -> Self {
                <$t>::tan(self)
            }
            fn atan(self) -> Self {
                <$t>::atan(self)
            }
            fn sqrt(self) -> Self {
                <$t>::sqrt(self)
            }
        }
    };
}
impl_real!(f32);
impl_real!(f64);

/// The functions used by UCUM to define special units.
///
/// Each variant converts a value `v` expressed in the special unit
/// into a multiple of the unit's base quantity (see [`Converter`]).
/// See <http://unitsofmeasure.org/ucum.html#section-Special-Units-on-non-ratio-Scales>
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Function {
    /// Degree Celsius: `v + 273.15` (base: 1 K)
    Cel,
    /// Degree Fahrenheit: `v + 459.67` (base: 5/9 K)
    DegF,
    /// Degree Réaumur: `v + 218.52` (base: 5/4 K)
    DegRe,
    /// Prism diopter: `atan(v / 100)` (base: 1 rad)
    TanTimes100,
    /// Percent of slope: `atan(v / 100)`, expressed in degrees (base: 1 deg)
    HundredTan,
    /// Homeopathic potency of the decimal series: `10^-v`
    HpX,
    /// Homeopathic potency of the centesimal series: `100^-v`
    HpC,
    /// Homeopathic potency of the millesimal series: `1000^-v`
    HpM,
    /// Homeopathic potency of the quintamillesimal series: `50000^-v`
    HpQ,
    /// pH: `10^-v` (base: 1 mol/l)
    PH,
    /// Natural logarithm (neper): `e^v`
    Ln,
    /// Decimal logarithm (bel): `10^v`
    Lg,
    /// Twice the decimal logarithm (bel of a field quantity): `10^(v/2)`
    TwoLg,
    /// Binary logarithm: `2^v`
    Ld,
    /// Square root: `v²`
    Sqrt,
}

fn num<T: From<i32>>(i: i32) -> T {
    T::from(i)
}

fn dec<T>(txt: &str) -> T
where
    T: FromStr,
    <T as FromStr>::Err: fmt::Debug,
{
    txt.parse().expect("valid decimal constant")
}

fn pi<T>() -> T
where
    T: Real + From<i32> + Mul<T, Output = T>,
{
    num::<T>(4) * num::<T>(1).atan()
}

/// `base` raised to the power `exponent`
fn pow<T>(base: i32, exponent: T) -> T
where
    T: Real + From<i32> + Mul<T, Output = T>,
{
    (exponent * num::<T>(base).ln()).exp()
}

/// logarithm of `x` in base `base`
fn log<T>(base: i32, x: T) -> T
where
    T: Real + From<i32> + Div<T, Output = T>,
{
    x.ln() / num::<T>(base).ln()
}

impl<T> Converter<T> for Function
where
    T: Real + Clone + From<i32> + FromStr,
    T: Add<T, Output = T> + Sub<T, Output = T> + Mul<T, Output = T> + Div<T, Output = T>,
    <T as FromStr>::Err: fmt::Debug,
{
    fn to_standard(&self, v: T) -> T {
        use Function::*;
        match self {
            Cel => v + dec("273.15"),
            DegF => v + dec("459.67"),
            DegRe => v + dec("218.52"),
            TanTimes100 => (v / num(100)).atan(),
            HundredTan => (v / num(100)).atan() * num(180) / pi(),
            HpX => pow(10, num::<T>(0) - v),
            HpC => pow(100, num::<T>(0) - v),
            HpM => pow(1000, num::<T>(0) - v),
            HpQ => pow(50000, num::<T>(0) - v),
            PH => pow(10, num::<T>(0) - v),
            Ln => v.exp(),
            Lg => pow(10, v),
            TwoLg => pow(10, v / num(2)),
            Ld => pow(2, v),
            Sqrt => v.clone() * v,
        }
    }

    fn from_standard(&self, x: T) -> T {
        use Function::*;
        match self {
            Cel => x - dec("273.15"),
            DegF => x - dec("459.67"),
            DegRe => x - dec("218.52"),
            TanTimes100 => num::<T>(100) * x.tan(),
            HundredTan => num::<T>(100) * (x * pi() / num(180)).tan(),
            HpX => num::<T>(0) - log(10, x),
            HpC => num::<T>(0) - log(100, x),
            HpM => num::<T>(0) - log(1000, x),
            HpQ => num::<T>(0) - log(50000, x),
            PH => num::<T>(0) - log(10, x),
            Ln => x.ln(),
            Lg => log(10, x),
            TwoLg => num::<T>(2) * log(10, x),
            Ld => log(2, x),
            Sqrt => x.sqrt(),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test_case(Function::Cel, 20.0, 293.15)]
    #[test_case(Function::DegF, 32.0, 491.67)]
    #[test_case(Function::DegRe, 80.0, 298.52)]
    #[test_case(Function::TanTimes100, 100.0, std::f64::consts::FRAC_PI_4)]
    #[test_case(Function::HundredTan, 100.0, 45.0)]
    #[test_case(Function::HpX, 3.0, 1e-3)]
    #[test_case(Function::HpC, 3.0, 1e-6)]
    #[test_case(Function::HpM, 2.0, 1e-6)]
    #[test_case(Function::HpQ, 1.0, 2e-5)]
    #[test_case(Function::PH, 7.0, 1e-7)]
    #[test_case(Function::Ln, 1.0, std::f64::consts::E)]
    #[test_case(Function::Lg, 3.0, 1000.0)]
    #[test_case(Function::TwoLg, 6.0, 1000.0)]
    #[test_case(Function::Ld, 10.0, 1024.0)]
    #[test_case(Function::Sqrt, 3.0, 9.0)]
    fn function_round_trip(function: Function, value: f64, standard: f64) {
        let computed = Converter::<f64>::to_standard(&function, value);
        assert!(
            (1.0 - computed / standard).abs() < 1e-9,
            "{} != {}",
            computed,
            standard
        );
        let back = Converter::<f64>::from_standard(&function, standard);
        assert!((1.0 - back / value).abs() < 1e-9, "{} != {}", back, value);
    }
}
