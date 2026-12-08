//! A Quantity has a magnitude and a dimension.

use super::*;
use std::cmp::{Ordering, PartialOrd};
use std::fmt::{self, Write};
use std::ops::{AddAssign, DivAssign, MulAssign, Neg, SubAssign};

/// A physical quantity: a magnitude, expressed in the base units of UCUM
/// (m, s, g, rad, K, C, cd), together with a [`Dimension`].
///
/// Quantities with the same dimension can be compared and added;
/// quantities can always be multiplied and divided.
#[derive(Copy, Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct Quantity<T> {
    /// The magnitude of this quantity (compared to the base units)
    magnitude: T,
    /// The dimension of this quantity
    dimension: Dimension,
}

impl<T> Quantity<T> {
    /// Build a quantity from its magnitude (in base units) and its dimension.
    #[must_use]
    pub fn new(magnitude: T, dimension: Dimension) -> Self {
        Quantity {
            magnitude,
            dimension,
        }
    }

    /// The magnitude of this quantity, expressed in base units.
    #[inline]
    #[must_use]
    pub fn magnitude(&self) -> T
    where
        T: Clone,
    {
        self.magnitude.clone()
    }

    /// A reference to the magnitude of this quantity, expressed in base units.
    #[inline]
    #[must_use]
    pub fn borrow_magnitude(&self) -> &T {
        &self.magnitude
    }

    /// The dimension of this quantity.
    #[inline]
    #[must_use]
    pub fn dimension(&self) -> Dimension {
        self.dimension
    }

    /// Convert the magnitude of this quantity into another numeric type.
    #[must_use]
    pub fn cast<U>(self) -> Quantity<U>
    where
        U: From<T>,
    {
        Quantity {
            magnitude: self.magnitude.into(),
            dimension: self.dimension,
        }
    }

    /// Raise this quantity to the given (possibly negative) power,
    /// returning `None` if any resulting dimension exponent does not fit in an `i8`.
    #[must_use]
    pub fn checked_raise(&self, power: i8) -> Option<Quantity<T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + MulAssign,
    {
        let dimension = self.dimension.checked_raise(power)?;
        let positive_power = |mut exp: u8| {
            let mut base = self.magnitude.clone();
            let mut acc = T::from(1);
            while exp > 0 {
                if exp & 1 == 1 {
                    acc *= base.clone();
                }
                exp >>= 1;
                if exp > 0 {
                    base *= base.clone();
                }
            }
            acc
        };
        let exp = power.unsigned_abs();
        let magnitude = if power < 0 {
            // Divide by two half-powers so the full denominator need never fit in T.
            let half = positive_power(exp / 2);
            let even = T::from(1) / half.clone() / half;
            if exp % 2 == 1 {
                even / self.magnitude.clone()
            } else {
                even
            }
        } else {
            positive_power(exp)
        };
        Some(Quantity {
            magnitude,
            dimension,
        })
    }

    /// Raise this quantity to the given (possibly negative) power.
    ///
    /// # Panics
    /// Panics if any resulting dimension exponent does not fit in an `i8`
    /// (see [`Quantity::checked_raise`]).
    pub fn raise(&mut self, power: i8)
    where
        T: Clone + Div<T, Output = T> + From<i8> + MulAssign,
    {
        *self = self
            .checked_raise(power)
            .expect("dimension exponent overflow");
    }

    /// Return a copy of this quantity raised to the given (possibly negative) power.
    ///
    /// # Panics
    /// Panics if any resulting dimension exponent does not fit in an `i8`
    /// (see [`Quantity::checked_raise`]).
    #[inline]
    #[must_use]
    pub fn raised(&self, power: i8) -> Quantity<T>
    where
        T: Clone + Div<T, Output = T> + From<i8> + MulAssign,
    {
        self.checked_raise(power)
            .expect("dimension exponent overflow")
    }

    /// Invert this quantity (i.e. raise it to the power -1).
    ///
    /// # Panics
    /// Panics if any dimension exponent is `i8::MIN`.
    pub fn invert(&mut self)
    where
        T: Clone + Div<T, Output = T> + From<i8> + MulAssign,
    {
        self.raise(-1)
    }

    /// Return an inverted copy of this quantity.
    ///
    /// # Panics
    /// Panics if any dimension exponent is `i8::MIN`.
    #[inline]
    #[must_use]
    pub fn inverted(&self) -> Quantity<T>
    where
        T: Clone + Div<T, Output = T> + From<i8> + MulAssign,
    {
        self.raised(-1)
    }

    /// Return a copy of this quantity with a non-negative magnitude.
    #[inline]
    #[must_use]
    pub fn abs(&self) -> Quantity<T>
    where
        T: Clone + From<i8> + MulAssign + PartialOrd,
    {
        let mut r = self.clone();
        if r.magnitude < 0.into() {
            r.magnitude *= (-1).into();
        } else if r.magnitude == 0.into() {
            r.magnitude = 0.into();
        }
        r
    }

    /// Add `rhs` to `self`, returning `None` if their dimensions differ.
    #[inline]
    #[must_use]
    pub fn checked_add(self, rhs: Quantity<T>) -> Option<Quantity<T>>
    where
        T: Add<T, Output = T>,
    {
        if self.dimension == rhs.dimension {
            Some(Quantity {
                magnitude: self.magnitude + rhs.magnitude,
                dimension: self.dimension,
            })
        } else {
            None
        }
    }

    /// Subtract `rhs` from `self`, returning `None` if their dimensions differ.
    #[inline]
    #[must_use]
    pub fn checked_sub(self, rhs: Quantity<T>) -> Option<Quantity<T>>
    where
        T: Sub<T, Output = T>,
    {
        if self.dimension == rhs.dimension {
            Some(Quantity {
                magnitude: self.magnitude - rhs.magnitude,
                dimension: self.dimension,
            })
        } else {
            None
        }
    }

    /// Multiply `self` by `rhs`, returning `None` if they involve different arbitrary units,
    /// or if any resulting dimension exponent does not fit in an `i8`.
    #[inline]
    #[must_use]
    pub fn checked_mul(self, rhs: Quantity<T>) -> Option<Quantity<T>>
    where
        T: Mul<T, Output = T>,
    {
        Some(Quantity {
            dimension: self.dimension.checked_mul(rhs.dimension)?,
            magnitude: self.magnitude * rhs.magnitude,
        })
    }

    /// Divide `self` by `rhs`, returning `None` if they involve different arbitrary units,
    /// or if any resulting dimension exponent does not fit in an `i8`.
    #[inline]
    #[must_use]
    pub fn checked_div(self, rhs: Quantity<T>) -> Option<Quantity<T>>
    where
        T: Div<T, Output = T>,
    {
        Some(Quantity {
            dimension: self.dimension.checked_div(rhs.dimension)?,
            magnitude: self.magnitude / rhs.magnitude,
        })
    }
}

/// # Panics
/// Panics if `self` and `rhs` have different dimensions
/// (see [`Quantity::checked_add`]).
impl<T> Add<Quantity<T>> for Quantity<T>
where
    T: Add<T, Output = T>,
{
    type Output = Quantity<T>;

    fn add(self, rhs: Quantity<T>) -> Quantity<T> {
        self.checked_add(rhs)
            .expect("can not add quantities with different dimensions")
    }
}

/// # Panics
/// Panics if `self` and `rhs` have different dimensions.
impl<T> AddAssign<Quantity<T>> for Quantity<T>
where
    T: AddAssign<T>,
{
    fn add_assign(&mut self, rhs: Quantity<T>) {
        assert_eq!(
            self.dimension, rhs.dimension,
            "can not add quantities with different dimensions"
        );
        self.magnitude += rhs.magnitude;
    }
}

/// # Panics
/// Panics if `self` and `rhs` have different dimensions
/// (see [`Quantity::checked_sub`]).
impl<T> Sub<Quantity<T>> for Quantity<T>
where
    T: Sub<T, Output = T>,
{
    type Output = Quantity<T>;

    fn sub(self, rhs: Quantity<T>) -> Quantity<T> {
        self.checked_sub(rhs)
            .expect("can not subtract quantities with different dimensions")
    }
}

/// # Panics
/// Panics if `self` and `rhs` have different dimensions.
impl<T> SubAssign<Quantity<T>> for Quantity<T>
where
    T: SubAssign<T>,
{
    fn sub_assign(&mut self, rhs: Quantity<T>) {
        assert_eq!(
            self.dimension, rhs.dimension,
            "can not subtract quantities with different dimensions"
        );
        self.magnitude -= rhs.magnitude;
    }
}

impl<T> Neg for Quantity<T>
where
    T: Neg<Output = T>,
{
    type Output = Quantity<T>;

    fn neg(self) -> Quantity<T> {
        Quantity {
            magnitude: -self.magnitude,
            dimension: self.dimension,
        }
    }
}

impl<T> Mul<Quantity<T>> for f64
where
    T: Clone + From<f64> + Mul<T, Output = T>,
{
    type Output = Quantity<T>;

    fn mul(self, mut rhs: Quantity<T>) -> Quantity<T> {
        let lhs: T = self.into();
        rhs.magnitude = lhs * rhs.magnitude.clone();
        rhs
    }
}

impl Mul<Quantity<f32>> for f32 {
    type Output = Quantity<f32>;

    fn mul(self, mut rhs: Quantity<f32>) -> Quantity<f32> {
        rhs.magnitude *= self;
        rhs
    }
}

impl<T> Mul<Quantity<T>> for i32
where
    T: Clone + From<i32> + Mul<T, Output = T>,
{
    type Output = Quantity<T>;

    fn mul(self, mut rhs: Quantity<T>) -> Quantity<T> {
        let lhs: T = self.into();
        rhs.magnitude = lhs * rhs.magnitude.clone();
        rhs
    }
}

/// # Panics
/// Panics if `self` and `rhs` involve different arbitrary units,
/// or if any resulting dimension exponent does not fit in an `i8`
/// (see [`Quantity::checked_mul`]).
impl<T> Mul<Quantity<T>> for Quantity<T>
where
    T: Mul<T, Output = T>,
{
    type Output = Quantity<T>;

    fn mul(self, rhs: Quantity<T>) -> Quantity<T> {
        self.checked_mul(rhs)
            .expect("Can not multiply: different arbitrary units or exponent overflow")
    }
}

/// # Panics
/// Panics if `self` and `rhs` involve different arbitrary units,
/// or if any resulting dimension exponent does not fit in an `i8`.
impl<T> Mul<Dimension> for Quantity<T> {
    type Output = Quantity<T>;

    fn mul(self, rhs: Dimension) -> Quantity<T> {
        Quantity {
            magnitude: self.magnitude,
            dimension: self.dimension * rhs,
        }
    }
}

impl<T, U> MulAssign<U> for Quantity<T>
where
    T: MulAssign<T> + From<U>,
{
    fn mul_assign(&mut self, rhs: U) {
        self.magnitude *= rhs.into();
    }
}

impl<T> Div<f64> for Quantity<T>
where
    T: Clone + From<f64> + Div<T, Output = T>,
{
    type Output = Quantity<T>;

    fn div(mut self, rhs: f64) -> Quantity<T> {
        let rhs: T = rhs.into();
        self.magnitude = self.magnitude / rhs;
        self
    }
}

impl Div<f32> for Quantity<f32> {
    type Output = Quantity<f32>;

    fn div(mut self, rhs: f32) -> Quantity<f32> {
        self.magnitude /= rhs;
        self
    }
}

impl<T> Div<i32> for Quantity<T>
where
    T: Clone + From<i32> + Div<T, Output = T>,
{
    type Output = Quantity<T>;

    fn div(mut self, rhs: i32) -> Quantity<T> {
        let rhs: T = rhs.into();
        self.magnitude = self.magnitude / rhs;
        self
    }
}

/// # Panics
/// Panics if `self` and `rhs` involve different arbitrary units,
/// or if any resulting dimension exponent does not fit in an `i8`
/// (see [`Quantity::checked_div`]).
impl<T> Div<Quantity<T>> for Quantity<T>
where
    T: Div<T, Output = T>,
{
    type Output = Quantity<T>;

    fn div(self, rhs: Quantity<T>) -> Quantity<T> {
        self.checked_div(rhs)
            .expect("Can not divide: different arbitrary units or exponent overflow")
    }
}

/// # Panics
/// Panics if `self` and `rhs` involve different arbitrary units,
/// or if any resulting dimension exponent does not fit in an `i8`.
impl<T> Div<Dimension> for Quantity<T> {
    type Output = Quantity<T>;

    fn div(self, rhs: Dimension) -> Quantity<T> {
        Quantity {
            magnitude: self.magnitude,
            dimension: self.dimension / rhs,
        }
    }
}

impl<T, U> DivAssign<U> for Quantity<T>
where
    T: DivAssign<T> + From<U>,
{
    fn div_assign(&mut self, rhs: U) {
        self.magnitude /= rhs.into();
    }
}

impl<T> PartialOrd for Quantity<T>
where
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &Quantity<T>) -> Option<Ordering> {
        if self.dimension == other.dimension {
            self.magnitude.partial_cmp(&other.magnitude)
        } else {
            None
        }
    }
}

/*
impl<T> PartialOrd<f64> for Quantity<T>
where
    T: PartialOrd<f64>,
{
    fn partial_cmp(&self, other: &f64) -> Option<Ordering> {
        if self.dimension == DIMLESS {
            self.magnitude.partial_cmp(&other)
        } else {
            None
        }
    }
}
*/

struct MagnitudeFmt<'a, T> {
    magnitude: &'a T,
    sign_plus: bool,
    precision: Option<usize>,
}

impl<T: fmt::Display> fmt::Display for MagnitudeFmt<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match (self.sign_plus, self.precision) {
            (false, None) => write!(f, "{}", self.magnitude),
            (true, None) => write!(f, "{:+}", self.magnitude),
            (false, Some(p)) => write!(f, "{:.*}", p, self.magnitude),
            (true, Some(p)) => write!(f, "{:+.*}", p, self.magnitude),
        }
    }
}

fn pad_display(f: &mut fmt::Formatter, width: usize, s: &str) -> fmt::Result {
    let len = s.chars().count();
    if len >= width {
        return f.write_str(s);
    }
    let pad = width - len;
    let fill = f.fill();
    let (left, right) = match f.align().unwrap_or(fmt::Alignment::Left) {
        fmt::Alignment::Left => (0, pad),
        fmt::Alignment::Right => (pad, 0),
        fmt::Alignment::Center => (pad / 2, pad - pad / 2),
    };
    for _ in 0..left {
        f.write_char(fill)?;
    }
    f.write_str(s)?;
    for _ in 0..right {
        f.write_char(fill)?;
    }
    Ok(())
}

impl<T> fmt::Display for Quantity<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mag = MagnitudeFmt {
            magnitude: &self.magnitude,
            sign_plus: f.sign_plus(),
            precision: f.precision(),
        };
        if let Some(width) = f.width() {
            let buf = if self.dimension.is_dimensionless() {
                format!("{}", mag)
            } else if f.alternate() {
                format!("{} {:#}", mag, self.dimension)
            } else {
                format!("{} {}", mag, self.dimension)
            };
            pad_display(f, width, &buf)
        } else {
            mag.fmt(f)?;
            if !self.dimension.is_dimensionless() {
                write!(f, " ")?;
                self.dimension.fmt(f)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use dimension::base::*;

    #[test]
    fn add_sub_neg() {
        let a = Quantity::new(3.0, M);
        let b = Quantity::new(2.0, M);
        assert_eq!(a + b, Quantity::new(5.0, M));
        assert_eq!(a - b, Quantity::new(1.0, M));
        assert_eq!(-a, Quantity::new(-3.0, M));
        assert_eq!(a.checked_add(b), Some(Quantity::new(5.0, M)));
        assert_eq!(a.checked_sub(b), Some(Quantity::new(1.0, M)));

        let mut c = a;
        c += b;
        assert_eq!(c, Quantity::new(5.0, M));
        c -= b;
        assert_eq!(c, a);

        let s = Quantity::new(1.0, S);
        assert!(a.checked_add(s).is_none());
        assert!(a.checked_sub(s).is_none());
    }

    #[test]
    #[should_panic(expected = "different dimensions")]
    fn add_incompatible_panics() {
        let _ = Quantity::new(1.0, M) + Quantity::new(1.0, S);
    }

    #[test]
    #[should_panic(expected = "different dimensions")]
    fn sub_incompatible_panics() {
        let _ = Quantity::new(1.0, M) - Quantity::new(1.0, S);
    }

    #[test]
    fn checked_raise_and_negative_precision() {
        let ten = Quantity::new(10.0, DIMLESS);
        assert_eq!(ten.checked_raise(-3).unwrap().magnitude(), 0.001);
        assert_eq!(ten.checked_raise(-6).unwrap().magnitude(), 1e-6);
        assert_eq!(ten.checked_raise(-9).unwrap().magnitude(), 1e-9);
        assert_eq!(ten.checked_raise(0).unwrap().magnitude(), 1.0);

        let m = Quantity::new(2.0, M);
        assert!(m.checked_raise(i8::MIN).is_some());
        assert_eq!(
            m.checked_raise(i8::MIN).unwrap().dimension()[BaseDimension::Length],
            i8::MIN
        );
        let m2 = Quantity::new(2.0, M * M);
        assert!(m2.checked_raise(64).is_none());
    }

    #[test]
    fn display_formatting() {
        let dimless = Quantity::new(42.0, DIMLESS);
        assert_eq!(&format!("{}", dimless), "42");
        assert_eq!(&format!("{:#}", dimless), "42");
        assert_eq!(&format!("{:.2}", dimless), "42.00");

        let speed = Quantity::new(10.0, M / S);
        assert_eq!(&format!("{}", speed), "10 m.s⁻¹");
        assert_eq!(&format!("{:#}", speed), "10 m.s-1");
        assert_eq!(&format!("{:.2}", speed), "10.00 m.s⁻¹");
        assert_eq!(&format!("{:#.2}", speed), "10.00 m.s-1");
        assert_eq!(&format!("{:+}", speed), "+10 m.s⁻¹");
        assert_eq!(&format!("{:+.2}", speed), "+10.00 m.s⁻¹");
        assert_eq!(&format!("{:>12.2}", speed), " 10.00 m.s⁻¹");
        assert_eq!(&format!("{:<12.2}", speed), "10.00 m.s⁻¹ ");
        assert_eq!(&format!("{:>#14.2}", speed), "   10.00 m.s-1");
        assert_eq!(&format!("{:*>10.2}", Quantity::new(1.5, M)), "****1.50 m");
    }

    #[test]
    fn f32_scalar_ops() {
        let q = 2.0f32 * Quantity::new(3.0f32, M);
        assert_eq!(q.magnitude(), 6.0f32);
        assert_eq!((q / 2.0f32).magnitude(), 3.0f32);
    }

    #[test]
    fn abs_normalizes_negative_zero() {
        assert_eq!(Quantity::new(-5.0, M).abs().magnitude(), 5.0);
        assert_eq!(Quantity::new(5.0, M).abs().magnitude(), 5.0);
        let neg_zero = Quantity::new(-0.0_f64, M).abs();
        assert_eq!(neg_zero.magnitude(), 0.0);
        assert!(neg_zero.magnitude().is_sign_positive());
    }

    #[test]
    fn checked_mul_div_and_assign_ops() {
        let m64 = Quantity::new(2.0, M.raised(64));
        assert!(m64.checked_mul(m64).is_none());
        let mm64 = Quantity::new(2.0, M.raised(-64));
        assert!(m64.checked_div(mm64).is_none());

        let iu = Quantity::new(3.0, Dimension::arbitrary("[iU]"));
        let cfu = Quantity::new(4.0, Dimension::arbitrary("[CFU]"));
        assert!(iu.checked_mul(cfu).is_none());
        assert!(iu.checked_div(cfu).is_none());
        assert_eq!(
            iu.checked_div(iu).unwrap(),
            Quantity::new(1.0, iu.dimension() / iu.dimension())
        );

        let mut q64 = Quantity::new(3.0_f64, M);
        q64 *= 2.0_f64;
        assert_eq!(q64.magnitude(), 6.0_f64);
        q64 *= 2_i32;
        assert_eq!(q64.magnitude(), 12.0_f64);
        q64 /= 4.0_f64;
        assert_eq!(q64.magnitude(), 3.0_f64);

        let mut q32 = Quantity::new(3.0_f32, M);
        q32 *= 2.0_f32;
        assert_eq!(q32.magnitude(), 6.0_f32);
        q32 /= 2.0_f32;
        assert_eq!(q32.magnitude(), 3.0_f32);
    }

    #[test]
    fn display_zero_exponent_arbitrary_dimension() {
        let q = Quantity::new(
            42.0,
            Dimension::Arbitrary {
                unit: "[iU]",
                exponent: 0,
                standard: [0; 7],
            },
        );
        assert_eq!(&format!("{}", q), "42 [iU]/[iU]");
        assert_eq!(&format!("{:#}", q), "42 [iU]/[iU]");
    }
}
