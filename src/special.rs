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
pub trait Converter<T>: Send + Sync {
    /// Convert a value expressed in the special unit
    /// into a multiple of the unit's base quantity.
    fn to_standard(&self, value: T) -> T;
    /// Convert a multiple of the unit's base quantity
    /// into a value expressed in the special unit.
    #[allow(clippy::wrong_self_convention)]
    fn from_standard(&self, value: T) -> T;

    /// Like [`Converter::to_standard`], but return `None` when `value` is outside the
    /// domain of the special scale (e.g. a negative value on a square-root scale),
    /// or when the result is outside the range of the standard scale.
    ///
    /// The default implementation accepts every value; override it together with
    /// [`Converter::checked_from_standard`] for a partial conversion function.
    fn checked_to_standard(&self, value: T) -> Option<T> {
        Some(self.to_standard(value))
    }

    /// Like [`Converter::from_standard`], but return `None` when `value` is outside the
    /// domain of the inverse conversion (e.g. a non-positive value on a logarithmic scale),
    /// or when the result is not a finite value of the special scale.
    ///
    /// The default implementation accepts every value.
    fn checked_from_standard(&self, value: T) -> Option<T> {
        Some(self.from_standard(value))
    }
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
    T: Add<T, Output = T> + Clone + FromStr + Send + Sync + Sub<T, Output = T> + 'static,
    <T as FromStr>::Err: fmt::Debug,
{
    /// Build a boxed converter for degrees Celsius.
    ///
    /// # Panics
    /// Panics if `T::from_str` fails on `"273.15"`.
    #[allow(clippy::new_ret_no_self)]
    #[must_use]
    pub fn new() -> Box<dyn Converter<T>> {
        Box::new(Celsius {
            delta: "273.15".parse().unwrap(),
        })
    }
}

impl<T> Converter<T> for Celsius<T>
where
    T: Add<T, Output = T> + Clone + Send + Sync + Sub<T, Output = T>,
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
/// Custom numeric types used in a [`UnitSystem`] also need [`PartialOrd`]
/// so special units can check their conversion domains.
pub trait Real: Sized {
    /// Whether this is a finite real number (neither infinite nor NaN).
    ///
    /// Special units use it to reject conversions that overflow or are undefined.
    /// The default returns `true`, which is correct for types that can only represent
    /// finite values; types with infinities or NaNs must override it.
    fn is_finite(&self) -> bool {
        true
    }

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
    /// Raise `self` to the floating-point power `n`.
    fn powf(self, n: Self) -> Self
    where
        Self: Mul<Self, Output = Self>,
    {
        (n * self.ln()).exp()
    }
    /// Base-2 exponential (`2^self`).
    fn exp2(self) -> Self
    where
        Self: From<i8> + Mul<Self, Output = Self>,
    {
        Self::from(2).powf(self)
    }
    /// Base-10 logarithm.
    fn log10(self) -> Self
    where
        Self: From<i8> + Div<Self, Output = Self>,
    {
        self.ln() / Self::from(10).ln()
    }
    /// Base-2 logarithm.
    fn log2(self) -> Self
    where
        Self: From<i8> + Div<Self, Output = Self>,
    {
        self.ln() / Self::from(2).ln()
    }
}

macro_rules! impl_real {
    ($t: ty) => {
        impl Real for $t {
            fn is_finite(&self) -> bool {
                <$t>::is_finite(*self)
            }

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
            fn powf(self, n: Self) -> Self {
                <$t>::powf(self, n)
            }
            fn exp2(self) -> Self {
                <$t>::exp2(self)
            }
            fn log10(self) -> Self {
                <$t>::log10(self)
            }
            fn log2(self) -> Self {
                <$t>::log2(self)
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

fn num<T: From<i8>>(i: i8) -> T {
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
    T: Real + From<i8> + Mul<T, Output = T>,
{
    num::<T>(4) * num::<T>(1).atan()
}

/// Logarithm of `x` in base `base`.
fn log_base<T>(base: T, x: T) -> T
where
    T: Real + Div<T, Output = T>,
{
    x.ln() / base.ln()
}

/// The domains of the conversion functions, used by the checked conversions.
impl Function {
    /// Whether `v`, a value on this special scale, can be converted to the standard scale.
    ///
    /// Every finite value is accepted, except negative values on the square-root scale.
    fn accepts_special<T: Real + PartialOrd + From<i8>>(&self, v: &T) -> bool {
        v.is_finite() && (*self != Self::Sqrt || *v >= T::from(0))
    }

    /// Whether `x`, a multiple of the base quantity, can be expressed on this special scale.
    ///
    /// - temperatures (`Cel`, `[degF]`, `[degRe]`) accept every finite value;
    /// - the square-root scale needs `x ≥ 0`;
    /// - the tangent scales need an angle strictly between -90° and 90°
    ///   (in radians for `[p'diop]`, in degrees for `%[slope]`);
    /// - logarithmic scales (`B`, `Np`, `[pH]`, homeopathic potencies…) need `x > 0`.
    fn accepts_standard<T>(&self, x: &T) -> bool
    where
        T: Real
            + PartialOrd
            + From<i8>
            + Sub<T, Output = T>
            + Mul<T, Output = T>
            + Div<T, Output = T>
            + Clone,
    {
        use Function::*;
        if !x.is_finite() {
            return false;
        }
        match self {
            Cel | DegF | DegRe => true,
            Sqrt => *x >= T::from(0),
            TanTimes100 => {
                let half_pi = pi::<T>() / T::from(2);
                *x > T::from(0) - half_pi.clone() && *x < half_pi
            }
            HundredTan => *x > T::from(-90) && *x < T::from(90),
            HpX | HpC | HpM | HpQ | PH | Ln | Lg | TwoLg | Ld => *x > T::from(0),
        }
    }
}

impl<T> Converter<T> for Function
where
    T: Real + PartialOrd + Clone + From<i8> + FromStr,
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
            HundredTan => (v / num(100)).atan() * dec("180") / pi(),
            HpX => num::<T>(10).powf(num::<T>(0) - v),
            HpC => num::<T>(100).powf(num::<T>(0) - v),
            HpM => dec::<T>("1000").powf(num::<T>(0) - v),
            HpQ => dec::<T>("50000").powf(num::<T>(0) - v),
            PH => num::<T>(10).powf(num::<T>(0) - v),
            Ln => v.exp(),
            Lg => num::<T>(10).powf(v),
            TwoLg => num::<T>(10).powf(v / num(2)),
            Ld => v.exp2(),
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
            HundredTan => num::<T>(100) * (x * pi() / dec("180")).tan(),
            HpX => num::<T>(0) - x.log10(),
            HpC => num::<T>(0) - log_base(num::<T>(100), x),
            HpM => num::<T>(0) - log_base(dec("1000"), x),
            HpQ => num::<T>(0) - log_base(dec("50000"), x),
            PH => num::<T>(0) - x.log10(),
            Ln => x.ln(),
            Lg => x.log10(),
            TwoLg => num::<T>(2) * x.log10(),
            Ld => x.log2(),
            Sqrt => x.sqrt(),
        }
    }

    fn checked_to_standard(&self, value: T) -> Option<T> {
        if !self.accepts_special(&value) {
            return None;
        }
        let standard = self.to_standard(value);
        self.accepts_standard(&standard).then_some(standard)
    }

    fn checked_from_standard(&self, standard: T) -> Option<T> {
        if !self.accepts_standard(&standard) {
            return None;
        }
        let value = self.from_standard(standard);
        self.accepts_special(&value).then_some(value)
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

    // Values on the special scale that `checked_to_standard` must reject.
    #[test_case(Function::Sqrt, -1.0; "negative square root")]
    #[test_case(Function::Cel, f64::NAN; "NaN temperature")]
    #[test_case(Function::Cel, f64::INFINITY; "infinite temperature")]
    #[test_case(Function::Lg, f64::NEG_INFINITY; "infinite level")]
    #[test_case(Function::Lg, -400.0; "level underflowing to zero")]
    #[test_case(Function::Ln, 1000.0; "level overflowing to infinity")]
    fn checked_to_standard_rejects(function: Function, value: f64) {
        assert_eq!(
            Converter::<f64>::checked_to_standard(&function, value),
            None
        );
    }

    // Multiples of the base quantity that `checked_from_standard` must reject.
    #[test_case(Function::Sqrt, -1.0; "negative square")]
    #[test_case(Function::Lg, 0.0; "log of zero")]
    #[test_case(Function::Ln, -1.0; "log of negative")]
    #[test_case(Function::PH, 0.0; "pH of zero concentration")]
    #[test_case(Function::HpX, -1.0; "negative dilution")]
    #[test_case(Function::TanTimes100, std::f64::consts::FRAC_PI_2; "right angle in radians")]
    #[test_case(Function::TanTimes100, -std::f64::consts::FRAC_PI_2; "negative right angle")]
    #[test_case(Function::HundredTan, 90.0; "right angle in degrees")]
    #[test_case(Function::HundredTan, -90.0; "negative right angle in degrees")]
    #[test_case(Function::Cel, f64::NAN; "NaN temperature")]
    fn checked_from_standard_rejects(function: Function, standard: f64) {
        assert_eq!(
            Converter::<f64>::checked_from_standard(&function, standard),
            None
        );
    }

    // Boundary values just inside each domain are accepted, and agree with the unchecked
    // conversion.
    #[test_case(Function::Sqrt, 0.0)]
    #[test_case(Function::Cel, -273.15)]
    #[test_case(Function::Lg, f64::MIN_POSITIVE)]
    #[test_case(Function::TanTimes100, 1.57)]
    #[test_case(Function::HundredTan, -89.9)]
    fn checked_from_standard_accepts(function: Function, standard: f64) {
        assert_eq!(
            Converter::<f64>::checked_from_standard(&function, standard),
            Some(Converter::<f64>::from_standard(&function, standard))
        );
    }

    #[test]
    fn checked_conversions_default_to_unchecked() {
        // a custom converter that does not override the checked methods accepts everything
        struct Double;
        impl Converter<f64> for Double {
            fn to_standard(&self, value: f64) -> f64 {
                value * 2.0
            }
            fn from_standard(&self, value: f64) -> f64 {
                value / 2.0
            }
        }
        assert_eq!(Double.checked_to_standard(-3.0), Some(-6.0));
        assert_eq!(
            Double.checked_from_standard(f64::NAN).map(f64::is_nan),
            Some(true)
        );
    }

    #[test]
    fn real_is_finite() {
        assert!(Real::is_finite(&1.0_f64));
        assert!(!Real::is_finite(&f64::INFINITY));
        assert!(!Real::is_finite(&f32::NAN));
    }
}
