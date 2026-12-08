//! Representation of the dimension of units and quantities.
//!
//! See <http://unitsofmeasure.org/ucum.html#section-Semantics>

use super::*;
use std::fmt;
use std::ops::Index;

/// An enum for indexing base dimensions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum BaseDimension {
    /// The index of the dimension of the base unit 'meter'
    Length = 0,
    /// The index of the dimension of the base unit 'second'
    Time = 1,
    /// The index of the dimension of the base unit 'gram'
    Mass = 2,
    /// The index of the dimension of the base unit 'radian'
    PlaneAngle = 3,
    /// The index of the dimension of the base unit 'Kelvin'
    Temperature = 4,
    /// The index of the dimension of the base unit 'Coulomb'
    ElectricCharge = 5,
    /// The index of the dimension of the base unit 'candela'
    LuminousIntensity = 6,
}

const DIMENSION_SIZE: usize = 7;
const SYMBOL: [&str; DIMENSION_SIZE] = ["m", "s", "g", "rad", "K", "C", "cd"];

/// The dimension of a unit or quantity.
#[derive(Clone, Copy, Debug)]
pub enum Dimension {
    /// The dimension of standard units.
    Standard([i8; DIMENSION_SIZE]),
    /// The dimension of terms involving an
    /// [arbitrary unit](http://unitsofmeasure.org/ucum.html#section-Arbitrary-Units),
    /// e.g. `[iU]/L`.
    ///
    /// Arbitrary units are not commensurable with any other unit,
    /// so they are kept apart from the standard dimension.
    /// A term can only involve one arbitrary unit
    /// (possibly several times, e.g. `[iU]2` or `[iU]/[iU]`).
    Arbitrary {
        /// The code of the arbitrary unit.
        unit: &'static str,
        /// The net exponent, including zero after cancellation.
        exponent: i8,
        /// The standard part of the dimension.
        standard: [i8; DIMENSION_SIZE],
    },
}

use Dimension::*;

impl Dimension {
    /// The dimension of dimension-less quantities.
    ///
    /// See also the [`base`] module.
    #[inline]
    #[must_use]
    pub const fn less() -> Dimension {
        Standard([0, 0, 0, 0, 0, 0, 0])
    }

    /// The dimension of lengths.
    ///
    /// See also the [`base`] module.
    #[inline]
    #[must_use]
    pub const fn meter() -> Dimension {
        Standard([1, 0, 0, 0, 0, 0, 0])
    }

    /// The dimension of times.
    ///
    /// See also the [`base`] module.
    #[inline]
    #[must_use]
    pub const fn second() -> Dimension {
        Standard([0, 1, 0, 0, 0, 0, 0])
    }

    /// The dimension of weights.
    ///
    /// See also the [`base`] module.
    #[inline]
    #[must_use]
    pub const fn gram() -> Dimension {
        Standard([0, 0, 1, 0, 0, 0, 0])
    }

    /// The dimension of planar angles.
    ///
    /// See also the [`base`] module.
    #[inline]
    #[must_use]
    pub const fn radian() -> Dimension {
        Standard([0, 0, 0, 1, 0, 0, 0])
    }

    /// The dimension of temperatures.
    ///
    /// See also the [`base`] module.
    #[inline]
    #[must_use]
    pub const fn kelvin() -> Dimension {
        Standard([0, 0, 0, 0, 1, 0, 0])
    }

    /// The dimension of electric charges.
    ///
    /// See also the [`base`] module.
    #[inline]
    #[must_use]
    pub const fn coulomb() -> Dimension {
        Standard([0, 0, 0, 0, 0, 1, 0])
    }

    /// The dimension of luminous intensities.
    ///
    /// See also the [`base`] module.
    #[inline]
    #[must_use]
    pub const fn candela() -> Dimension {
        Standard([0, 0, 0, 0, 0, 0, 1])
    }

    /// The dimension of the arbitrary unit with the given code
    /// (see <http://unitsofmeasure.org/ucum.html#section-Arbitrary-Units>).
    #[inline]
    #[must_use]
    pub const fn arbitrary(unit: &'static str) -> Dimension {
        Arbitrary {
            unit,
            exponent: 1,
            standard: [0; DIMENSION_SIZE],
        }
    }

    /// Whether this dimension involves an
    /// [arbitrary unit](http://unitsofmeasure.org/ucum.html#section-Arbitrary-Units).
    ///
    /// This includes ratios in which the arbitrary unit cancels out, such as `[iU]/[iU]`:
    /// arbitrary units are not commensurable with any other unit,
    /// so such a ratio is not the same as the dimensionless unit `1`.
    #[inline]
    #[must_use]
    pub fn is_arbitrary(&self) -> bool {
        self.arbitrary_part().is_some()
    }

    /// Whether this is a standard dimension with all exponents zero.
    ///
    /// A cancelled arbitrary unit (e.g. `[iU]/[iU]`) is *not* dimensionless,
    /// see [`Dimension::is_arbitrary`].
    ///
    /// ```
    /// use ucum::dimension::Dimension;
    ///
    /// let iu = Dimension::arbitrary("[iU]");
    /// assert!(Dimension::less().is_dimensionless());
    /// assert!(!(iu / iu).is_dimensionless());
    /// ```
    #[inline]
    #[must_use]
    pub fn is_dimensionless(&self) -> bool {
        self.arbitrary_part().is_none() && self.standard() == [0; DIMENSION_SIZE]
    }

    /// The code of the arbitrary unit involved in this dimension, if any.
    #[inline]
    #[must_use]
    pub fn arbitrary_unit(&self) -> Option<&'static str> {
        self.arbitrary_part().map(|(unit, _)| unit)
    }

    /// The exponent of the arbitrary unit involved in this dimension, if any.
    ///
    /// The exponent is `Some(0)` when the arbitrary unit cancels out (e.g. `[iU]/[iU]`).
    #[inline]
    #[must_use]
    pub fn arbitrary_exponent(&self) -> Option<i8> {
        self.arbitrary_part().map(|(_, exponent)| exponent)
    }

    /// The standard part of this dimension.
    #[inline]
    fn standard(&self) -> [i8; DIMENSION_SIZE] {
        match self {
            Standard(a) | Arbitrary { standard: a, .. } => *a,
        }
    }

    /// The arbitrary part of this dimension (unit code and exponent), if any.
    #[inline]
    fn arbitrary_part(&self) -> Option<(&'static str, i8)> {
        match self {
            Arbitrary { unit, exponent, .. } => Some((unit, *exponent)),
            _ => None,
        }
    }

    /// Build a dimension from its parts, retaining the identity of any arbitrary unit.
    #[inline]
    fn from_parts(arbitrary: Option<(&'static str, i8)>, standard: [i8; DIMENSION_SIZE]) -> Self {
        match arbitrary {
            Some((unit, exponent)) => Arbitrary {
                unit,
                exponent,
                standard,
            },
            None => Standard(standard),
        }
    }

    /// Raise this dimension to the given power.
    ///
    /// # Panics
    /// Panics if any resulting exponent does not fit in an `i8`
    /// (see [`Dimension::checked_raise`]).
    #[inline]
    pub fn raise(&mut self, power: i8) {
        *self = self
            .checked_raise(power)
            .expect("dimension exponent overflow");
    }

    /// Return a copy of this dimension raised to the given power,
    /// or `None` if any resulting exponent does not fit in an `i8`.
    #[must_use]
    pub fn checked_raise(self, power: i8) -> Option<Dimension> {
        let mut a = self.standard();
        for ai in a.iter_mut() {
            *ai = ai.checked_mul(power)?;
        }
        let arbitrary = match self.arbitrary_part() {
            Some((unit, exponent)) => Some((unit, exponent.checked_mul(power)?)),
            None => None,
        };
        Some(Self::from_parts(arbitrary, a))
    }

    /// Multiply this dimension by `other`,
    /// or return `None` if they involve different arbitrary units,
    /// or if any resulting exponent does not fit in an `i8`.
    #[must_use]
    pub fn checked_mul(self, other: Dimension) -> Option<Dimension> {
        self.combine(other, i8::checked_add)
    }

    /// Divide this dimension by `other`,
    /// or return `None` if they involve different arbitrary units,
    /// or if any resulting exponent does not fit in an `i8`.
    #[must_use]
    pub fn checked_div(self, other: Dimension) -> Option<Dimension> {
        self.combine(other, i8::checked_sub)
    }

    fn combine(self, other: Dimension, op: fn(i8, i8) -> Option<i8>) -> Option<Dimension> {
        let mut a1 = self.standard();
        let a2 = other.standard();
        for i in 0..DIMENSION_SIZE {
            a1[i] = op(a1[i], a2[i])?;
        }
        let arbitrary = match (self.arbitrary_part(), other.arbitrary_part()) {
            (None, None) => None,
            (Some((unit, e)), None) => Some((unit, e)),
            (None, Some((unit, e))) => Some((unit, op(0, e)?)),
            (Some((u1, e1)), Some((u2, e2))) if u1 == u2 => Some((u1, op(e1, e2)?)),
            _ => return None,
        };
        Some(Self::from_parts(arbitrary, a1))
    }

    /// Return a copy of this dimension raised to the given power.
    ///
    /// # Panics
    /// Panics if any resulting exponent does not fit in an `i8`.
    #[inline]
    #[must_use]
    pub fn raised(self, power: i8) -> Dimension {
        let mut r = self;
        r.raise(power);
        r
    }

    /// Invert this dimension.
    ///
    /// # Panics
    /// Panics if any exponent is `i8::MIN`.
    pub fn invert(&mut self) {
        self.raise(-1)
    }

    /// Return an inverted copy of this dimension.
    ///
    /// # Panics
    /// Panics if any exponent is `i8::MIN`.
    #[inline]
    #[must_use]
    pub fn inverted(&self) -> Dimension {
        self.raised(-1)
    }
}

impl PartialEq for Dimension {
    fn eq(&self, other: &Self) -> bool {
        (self.arbitrary_part(), self.standard()) == (other.arbitrary_part(), other.standard())
    }
}

impl Eq for Dimension {}

impl std::hash::Hash for Dimension {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.arbitrary_part().hash(state);
        self.standard().hash(state);
    }
}

impl Default for Dimension {
    fn default() -> Dimension {
        Dimension::less()
    }
}

impl Index<BaseDimension> for Dimension {
    type Output = i8;
    fn index(&self, i: BaseDimension) -> &i8 {
        match self {
            Standard(a) | Arbitrary { standard: a, .. } => &a[i as usize],
        }
    }
}

/// # Panics
/// Panics if self and rhs involve different arbitrary units,
/// or if any resulting exponent does not fit in an `i8`
/// (see [`Dimension::checked_mul`]).
impl Mul<Dimension> for Dimension {
    type Output = Dimension;

    fn mul(self, other: Dimension) -> Self::Output {
        self.checked_mul(other)
            .expect("Can not multiply: different arbitrary units or exponent overflow")
    }
}

/// # Panics
/// Panics if self and rhs involve different arbitrary units,
/// or if any resulting exponent does not fit in an `i8`
/// (see [`Dimension::checked_div`]).
impl Div<Dimension> for Dimension {
    type Output = Dimension;

    fn div(self, other: Dimension) -> Self::Output {
        self.checked_div(other)
            .expect("Can not divide: different arbitrary units or exponent overflow")
    }
}

impl Mul<Dimension> for f64 {
    type Output = Quantity<f64>;

    fn mul(self, rhs: Dimension) -> Quantity<f64> {
        Quantity::new(self, rhs)
    }
}

impl Mul<Dimension> for i32 {
    type Output = Quantity<f64>;

    fn mul(self, rhs: Dimension) -> Quantity<f64> {
        Quantity::new(f64::from(self), rhs)
    }
}

const SUPERSCRIPTS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];

impl fmt::Display for Dimension {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let a = self.standard();
        let mut wrote_any = false;
        if let Some((unit, 0)) = self.arbitrary_part() {
            // A zero exponent can not be written as `[iU]0` in UCUM, so write the
            // quotient `[iU]/[iU]`: it keeps the arbitrary identity and can be parsed back.
            write!(f, "{unit}/{unit}")?;
            wrote_any = true;
        }
        let factors = self
            .arbitrary_part()
            .into_iter()
            .chain((0..DIMENSION_SIZE).map(|i| (SYMBOL[i], a[i])))
            .filter(|(_, exponent)| *exponent != 0);
        for (symbol, exponent) in factors {
            if wrote_any {
                write!(f, ".")?;
            }
            wrote_any = true;
            write!(f, "{}", symbol)?;
            if exponent == 1 {
                continue;
            }
            if f.alternate() {
                write!(f, "{}", exponent)?;
            } else {
                if exponent < 0 {
                    write!(f, "⁻")?;
                }
                let abs = exponent.unsigned_abs();
                if abs >= 100 {
                    write!(f, "{}", SUPERSCRIPTS[(abs / 100) as usize])?;
                }
                if abs >= 10 {
                    write!(f, "{}", SUPERSCRIPTS[((abs / 10) % 10) as usize])?;
                }
                write!(f, "{}", SUPERSCRIPTS[(abs % 10) as usize])?;
            }
        }
        if !wrote_any && f.alternate() {
            write!(f, "1")?;
        }
        Ok(())
    }
}

/// Static symbols for base dimensions.
pub mod base {
    use super::Dimension;
    /// The dimension of dimension-less quantities.
    pub static DIMLESS: Dimension = Dimension::less();
    /// The dimension of lengths.
    pub static M: Dimension = Dimension::meter();
    /// The dimension of times.
    pub static S: Dimension = Dimension::second();
    /// The dimension of weights.
    pub static G: Dimension = Dimension::gram();
    /// The dimension of planar angles.
    pub static RAD: Dimension = Dimension::radian();
    /// The dimension of temperatures.
    pub static K: Dimension = Dimension::kelvin();
    /// The dimension of electric charges.
    pub static C: Dimension = Dimension::coulomb();
    /// The dimension of luminous intensities.
    pub static CD: Dimension = Dimension::candela();
}

#[cfg(test)]
mod test {
    use super::*;
    use base::*;
    use test_case::test_case;

    #[test]
    fn arbitrary_algebra() {
        let iu = Dimension::arbitrary("[iU]");
        let iu_per_l = iu / (M * M * M);
        assert!(iu_per_l.is_arbitrary());
        assert_eq!(iu_per_l.arbitrary_unit(), Some("[iU]"));
        assert_eq!(iu_per_l.arbitrary_exponent(), Some(1));
        assert_eq!(iu_per_l[BaseDimension::Length], -3);
        assert_eq!(&format!("{}", iu_per_l), "[iU].m⁻³");
        assert_eq!(&format!("{:#}", iu_per_l), "[iU].m-3");
        assert_eq!(iu_per_l * M * M * M, iu);
        // Cancellation retains the arbitrary identity.
        assert_eq!(iu_per_l / iu, (iu / iu) / (M * M * M));
        assert!((iu / iu).is_arbitrary());
        assert_eq!((iu / iu).arbitrary_exponent(), Some(0));
        // raising
        let iu2 = iu.raised(2);
        assert_eq!(iu2.arbitrary_exponent(), Some(2));
        assert_eq!(&format!("{}", iu2 / S), "[iU]².s⁻¹");
        assert_eq!(iu.inverted() * iu, iu / iu);
        // different arbitrary units can not be combined
        let arb = Dimension::arbitrary("[arb'U]");
        assert!(iu.checked_mul(arb).is_none());
        assert!(iu.checked_div(arb).is_none());
        // and are not equal
        assert_ne!(iu, arb);
    }

    #[test]
    #[should_panic(expected = "Can not divide")]
    fn div_different_arbitrary_panics() {
        let _ = Dimension::arbitrary("[iU]") / Dimension::arbitrary("[arb'U]");
    }

    #[test]
    fn test_dimless() {
        let u = Dimension::less();
        assert_eq!(u[BaseDimension::Length], 0);
        assert_eq!(u[BaseDimension::Time], 0);
        assert_eq!(u[BaseDimension::Mass], 0);
        assert_eq!(u[BaseDimension::PlaneAngle], 0);
        assert_eq!(u[BaseDimension::Temperature], 0);
        assert_eq!(u[BaseDimension::ElectricCharge], 0);
        assert_eq!(u[BaseDimension::LuminousIntensity], 0);
        assert_eq!(base::DIMLESS, u);
        assert_eq!(&format!("{}", u), "");
    }

    #[test]
    fn test_meter() {
        let m = Dimension::meter();
        assert_eq!(m[BaseDimension::Length], 1);
        assert_eq!(m[BaseDimension::Time], 0);
        assert_eq!(m[BaseDimension::Mass], 0);
        assert_eq!(m[BaseDimension::PlaneAngle], 0);
        assert_eq!(m[BaseDimension::Temperature], 0);
        assert_eq!(m[BaseDimension::ElectricCharge], 0);
        assert_eq!(m[BaseDimension::LuminousIntensity], 0);
        assert_eq!(base::M, m);
        assert_eq!(&format!("{}", m), "m");
    }

    #[test]
    fn test_second() {
        let s = Dimension::second();
        assert_eq!(s[BaseDimension::Length], 0);
        assert_eq!(s[BaseDimension::Time], 1);
        assert_eq!(s[BaseDimension::Mass], 0);
        assert_eq!(s[BaseDimension::PlaneAngle], 0);
        assert_eq!(s[BaseDimension::Temperature], 0);
        assert_eq!(s[BaseDimension::ElectricCharge], 0);
        assert_eq!(s[BaseDimension::LuminousIntensity], 0);
        assert_eq!(base::S, s);
        assert_eq!(&format!("{}", s), "s");
    }

    #[test]
    fn test_gram() {
        let g = Dimension::gram();
        assert_eq!(g[BaseDimension::Length], 0);
        assert_eq!(g[BaseDimension::Time], 0);
        assert_eq!(g[BaseDimension::Mass], 1);
        assert_eq!(g[BaseDimension::PlaneAngle], 0);
        assert_eq!(g[BaseDimension::Temperature], 0);
        assert_eq!(g[BaseDimension::ElectricCharge], 0);
        assert_eq!(g[BaseDimension::LuminousIntensity], 0);
        assert_eq!(base::G, g);
        assert_eq!(&format!("{}", g), "g");
    }

    #[test]
    fn test_radian() {
        let rad = Dimension::radian();
        assert_eq!(rad[BaseDimension::Length], 0);
        assert_eq!(rad[BaseDimension::Time], 0);
        assert_eq!(rad[BaseDimension::Mass], 0);
        assert_eq!(rad[BaseDimension::PlaneAngle], 1);
        assert_eq!(rad[BaseDimension::Temperature], 0);
        assert_eq!(rad[BaseDimension::ElectricCharge], 0);
        assert_eq!(rad[BaseDimension::LuminousIntensity], 0);
        assert_eq!(base::RAD, rad);
        assert_eq!(&format!("{}", rad), "rad");
    }

    #[test]
    fn test_kelvin() {
        let k = Dimension::kelvin();
        assert_eq!(k[BaseDimension::Length], 0);
        assert_eq!(k[BaseDimension::Time], 0);
        assert_eq!(k[BaseDimension::Mass], 0);
        assert_eq!(k[BaseDimension::PlaneAngle], 0);
        assert_eq!(k[BaseDimension::Temperature], 1);
        assert_eq!(k[BaseDimension::ElectricCharge], 0);
        assert_eq!(k[BaseDimension::LuminousIntensity], 0);
        assert_eq!(base::K, k);
        assert_eq!(&format!("{}", k), "K");
    }

    #[test]
    fn test_coulomb() {
        let c = Dimension::coulomb();
        assert_eq!(c[BaseDimension::Length], 0);
        assert_eq!(c[BaseDimension::Time], 0);
        assert_eq!(c[BaseDimension::Mass], 0);
        assert_eq!(c[BaseDimension::PlaneAngle], 0);
        assert_eq!(c[BaseDimension::Temperature], 0);
        assert_eq!(c[BaseDimension::ElectricCharge], 1);
        assert_eq!(c[BaseDimension::LuminousIntensity], 0);
        assert_eq!(base::C, c);
        assert_eq!(&format!("{}", c), "C");
    }

    #[test]
    fn test_candela() {
        let cd = Dimension::candela();
        assert_eq!(cd[BaseDimension::Length], 0);
        assert_eq!(cd[BaseDimension::Time], 0);
        assert_eq!(cd[BaseDimension::Mass], 0);
        assert_eq!(cd[BaseDimension::PlaneAngle], 0);
        assert_eq!(cd[BaseDimension::Temperature], 0);
        assert_eq!(cd[BaseDimension::ElectricCharge], 0);
        assert_eq!(cd[BaseDimension::LuminousIntensity], 1);
        assert_eq!(base::CD, cd);
        assert_eq!(&format!("{}", cd), "cd");
    }

    #[test]
    fn test_m2() {
        let m2 = M * M;
        assert_eq!(m2[BaseDimension::Length], 2);
        assert_eq!(m2[BaseDimension::Time], 0);
        assert_eq!(m2[BaseDimension::Mass], 0);
        assert_eq!(m2[BaseDimension::PlaneAngle], 0);
        assert_eq!(m2[BaseDimension::Temperature], 0);
        assert_eq!(m2[BaseDimension::ElectricCharge], 0);
        assert_eq!(m2[BaseDimension::LuminousIntensity], 0);
        assert_eq!(&format!("{}", m2), "m²");
    }

    #[test]
    fn test_ms() {
        let ms = M * S;
        assert_eq!(ms[BaseDimension::Length], 1);
        assert_eq!(ms[BaseDimension::Time], 1);
        assert_eq!(ms[BaseDimension::Mass], 0);
        assert_eq!(ms[BaseDimension::PlaneAngle], 0);
        assert_eq!(ms[BaseDimension::Temperature], 0);
        assert_eq!(ms[BaseDimension::ElectricCharge], 0);
        assert_eq!(ms[BaseDimension::LuminousIntensity], 0);
        assert_eq!(&format!("{}", ms), "m.s");
    }

    #[test]
    fn test_mps() {
        let mps = M / S;
        assert_eq!(mps[BaseDimension::Length], 1);
        assert_eq!(mps[BaseDimension::Time], -1);
        assert_eq!(mps[BaseDimension::Mass], 0);
        assert_eq!(mps[BaseDimension::PlaneAngle], 0);
        assert_eq!(mps[BaseDimension::Temperature], 0);
        assert_eq!(mps[BaseDimension::ElectricCharge], 0);
        assert_eq!(mps[BaseDimension::LuminousIntensity], 0);
        assert_eq!(&format!("{}", mps), "m.s⁻¹");
    }

    #[test]
    fn test_mps2() {
        let mps2 = M / (S * S);
        assert_eq!(mps2[BaseDimension::Length], 1);
        assert_eq!(mps2[BaseDimension::Time], -2);
        assert_eq!(mps2[BaseDimension::Mass], 0);
        assert_eq!(mps2[BaseDimension::PlaneAngle], 0);
        assert_eq!(mps2[BaseDimension::Temperature], 0);
        assert_eq!(mps2[BaseDimension::ElectricCharge], 0);
        assert_eq!(mps2[BaseDimension::LuminousIntensity], 0);
        assert_eq!(&format!("{}", mps2), "m.s⁻²");
    }

    #[test]
    fn test_inverted() {
        let mm1 = M.inverted();
        assert_eq!(mm1[BaseDimension::Length], -1);
        assert_eq!(mm1[BaseDimension::Time], 0);
        assert_eq!(mm1[BaseDimension::Mass], 0);
        assert_eq!(mm1[BaseDimension::PlaneAngle], 0);
        assert_eq!(mm1[BaseDimension::Temperature], 0);
        assert_eq!(mm1[BaseDimension::ElectricCharge], 0);
        assert_eq!(mm1[BaseDimension::LuminousIntensity], 0);
        assert_eq!(&format!("{}", mm1), "m⁻¹");

        let d = (M * M / S).inverted();
        assert_eq!(d[BaseDimension::Length], -2);
        assert_eq!(d[BaseDimension::Time], 1);
        assert_eq!(d[BaseDimension::Mass], 0);
        assert_eq!(d[BaseDimension::PlaneAngle], 0);
        assert_eq!(d[BaseDimension::Temperature], 0);
        assert_eq!(d[BaseDimension::ElectricCharge], 0);
        assert_eq!(d[BaseDimension::LuminousIntensity], 0);
        assert_eq!(&format!("{}", d), "m⁻².s");
    }

    #[test]
    fn test_invert() {
        let mut d = M;
        d.invert();
        assert_eq!(d[BaseDimension::Length], -1);
        assert_eq!(d[BaseDimension::Time], 0);
        assert_eq!(d[BaseDimension::Mass], 0);
        assert_eq!(d[BaseDimension::PlaneAngle], 0);
        assert_eq!(d[BaseDimension::Temperature], 0);
        assert_eq!(d[BaseDimension::ElectricCharge], 0);
        assert_eq!(d[BaseDimension::LuminousIntensity], 0);
        assert_eq!(&format!("{}", d), "m⁻¹");

        let mut d = M * M / S;
        d.invert();
        assert_eq!(d[BaseDimension::Length], -2);
        assert_eq!(d[BaseDimension::Time], 1);
        assert_eq!(d[BaseDimension::Mass], 0);
        assert_eq!(d[BaseDimension::PlaneAngle], 0);
        assert_eq!(d[BaseDimension::Temperature], 0);
        assert_eq!(d[BaseDimension::ElectricCharge], 0);
        assert_eq!(d[BaseDimension::LuminousIntensity], 0);
        assert_eq!(&format!("{}", d), "m⁻².s");
    }

    #[test_case([0, 0, 0, 0, 0, 0, 0])]
    #[test_case([1, 0, 0, 0, 0, 0, 0])]
    #[test_case([0, 1, 0, 0, 0, 0, 0])]
    #[test_case([0, 0, 1, 0, 0, 0, 0])]
    #[test_case([0, 0, 0, 1, 0, 0, 0])]
    #[test_case([0, 0, 0, 0, 1, 0, 0])]
    #[test_case([0, 0, 0, 0, 0, 1, 0])]
    #[test_case([0, 0, 0, 0, 0, 0, 1])]
    #[test_case([2, 0, 0, 0, 0, 0, 0])]
    #[test_case([1, -1, 2, -2, 3, -3, 4])]
    fn fmt_ucum(a: [i8; 7]) {
        let system = UnitSystem::<f64>::default();
        let d = Dimension::Standard(a);
        let txt = format!("{:#}", d);
        let q = system.parse(&txt).unwrap();
        assert_eq!(d, q.dimension());
    }

    #[test]
    fn is_dimensionless_and_zero_exponent_arbitrary() {
        assert!(Dimension::less().is_dimensionless());
        assert!(!Dimension::meter().is_dimensionless());
        assert!(!Dimension::arbitrary("[iU]").is_dimensionless());

        let iu = Dimension::arbitrary("[iU]");
        let cancelled = iu / iu;
        assert_eq!(cancelled.arbitrary_unit(), Some("[iU]"));
        assert!(!cancelled.is_dimensionless());
        assert_eq!(cancelled.checked_mul(Dimension::arbitrary("[CFU]")), None);
        assert_eq!(cancelled.checked_raise(2), Some(cancelled));
        let system = UnitSystem::<f64>::default();
        // Equality and hashing distinguish cancelled arbitrary units from `1`
        // and from each other, consistently.
        use std::hash::{BuildHasher, RandomState};
        let hasher = RandomState::new();
        let cfu_ratio = Dimension::arbitrary("[CFU]") / Dimension::arbitrary("[CFU]");
        assert_ne!(cancelled, Dimension::less());
        assert_ne!(cancelled, cfu_ratio);
        assert_eq!(cancelled, iu.raised(3) / iu.raised(3));
        assert_eq!(
            hasher.hash_one(cancelled),
            hasher.hash_one(iu.raised(3) / iu.raised(3))
        );
        assert_eq!(format!("{cancelled}"), "[iU]/[iU]");
        assert_eq!(format!("{}", cancelled / base::S), "[iU]/[iU].s⁻¹");
        // Display output parses back to the same dimension.
        for dimension in [cancelled, cancelled / base::S] {
            let text = format!("{dimension:#}");
            assert_eq!(system.validate_unit(&text).unwrap(), dimension);
        }
    }
}
