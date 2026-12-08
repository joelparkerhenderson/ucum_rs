//! This module initializes the tables of all UCUM units.

use super::dimension::base::*;
use super::special::*;
use super::*;
use std::collections::{BTreeMap, HashMap};

const AVOGADRO: &str = "602214076000000000000000";
const BOLTZMANN: &str = "0.00000000000000000001380649";
const NEWTON: &str = "0.0000000000000667430";
const PI: &str = "3.1415926535897932384626433832795028841971693993751058209749445923";
const PLANCK: &str = "0.000000000000000000000000000000662607015";

/// A system of UCUM units and prefixes, used to parse quantities and units.
///
/// Use [`UnitSystem::default`] for the standard case-sensitive system,
/// or [`UnitSystemFactory`] to configure it.
#[derive(Debug)]
pub struct UnitSystem<T> {
    units: HashMap<&'static str, UnitDescription<T>>,
    prefixes: BTreeMap<&'static str, PrefixDescription<T>>,
    case_sensitive: bool,
}

/// A builder for [`UnitSystem`].
#[derive(Debug)]
pub struct UnitSystemFactory<T> {
    // configuration
    // TODO put here fields indicating which tables to include
    // factory inners
    system: UnitSystem<T>,
    // a case-sensitive copy of the system being built,
    // used to interpret UCUM definitions (which use case-sensitive codes)
    defs: UnitSystem<T>,
    one: T,
    kilo: T,
    milli: T,
}

impl<T> Default for UnitSystemFactory<T>
where
    T: Clone + From<i8> + Mul<Output = T> + Div<Output = T> + 'static,
{
    fn default() -> Self {
        let one = T::from(1);
        let ten = T::from(10);
        let kilo = ten.clone() * ten.clone() * ten;
        let milli = one.clone() / kilo.clone();
        UnitSystemFactory {
            system: UnitSystem::new(),
            defs: UnitSystem::new(),
            one,
            kilo,
            milli,
        }
    }
}

impl<T> UnitSystemFactory<T>
where
    T: Add<T, Output = T> + Div<T, Output = T> + Mul<T, Output = T> + Sub<T, Output = T>,
    T: Clone + From<i8> + FromStr + MulAssign + Real + PartialOrd + 'static,
    <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
{
    /// Make a factory configured with default options (case-sensitive).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // configuration

    /// Whether the built system uses the case-sensitive (`c/s`) codes of UCUM
    /// (the default), or the case-insensitive (`c/i`) ones.
    #[must_use]
    pub fn case_sensitive(mut self, case_sensitive: bool) -> Self {
        self.system.case_sensitive = case_sensitive;
        self
    }

    // TODO add options to add a selection of tables to the system
    // (and possibly to remove) some of them

    // other public methods

    /// Build the unit system, containing all the units and prefixes defined by UCUM.
    ///
    /// # Panics
    /// Panics if `T::from_str` fails on any built-in UCUM decimal constant.
    #[must_use]
    pub fn build(mut self) -> UnitSystem<T> {
        self.fill_in_std_prefixes();
        self.fill_in_info_prefixes();
        self.fill_in_base();
        self.fill_in_dimensionless();
        self.fill_in_si();
        self.fill_in_iso1000_et_al();
        self.fill_in_natural_units();
        self.fill_in_cgs();
        self.fill_in_intcust();
        self.fill_in_us_lengths();
        self.fill_in_brit_lengths();
        self.fill_in_us_volumes();
        self.fill_in_brit_volumes();
        self.fill_in_avoirdupois();
        self.fill_in_troy();
        self.fill_in_apothecaries();
        self.fill_in_typesetting();
        self.fill_in_heat();
        self.fill_in_clinical();
        self.fill_in_chemical();
        self.fill_in_levels();
        self.fill_in_misc();
        self.fill_in_infotech();
        self.system
    }

    // private methods

    /// standard prefixes: <http://unitsofmeasure.org/ucum.html#para-30>
    fn fill_in_std_prefixes(&mut self) {
        self.insert_p("yotta", "Y", "Y", "YA", conv("1000000000000000000000000"));
        self.insert_p("zetta", "Z", "Z", "ZA", conv("1000000000000000000000"));
        self.insert_p("exa", "E", "E", "EX", conv("1000000000000000000"));
        self.insert_p("peta", "P", "P", "PT", conv("1000000000000000"));
        self.insert_p("tera", "T", "T", "TR", conv("1000000000000"));
        self.insert_p("giga", "G", "G", "GA", conv("1000000000"));
        self.insert_p("mega", "M", "M", "MA", conv("1000000"));
        self.insert_p("kilo", "k", "k", "K", conv("1000"));
        self.insert_p("hecto", "h", "h", "H", 100.into());
        self.insert_p("deka", "da", "da", "DA", 10.into());
        self.insert_p("deci", "d", "d", "D", self.inv("10"));
        self.insert_p("centi", "c", "c", "C", self.inv("100"));
        self.insert_p("milli", "m", "m", "M", self.inv("1000"));
        self.insert_p("micro", "μ", "u", "U", self.inv("1000000"));
        self.insert_p("nano", "n", "n", "N", self.inv("1000000000"));
        self.insert_p("pico", "p", "p", "P", conv("0.000000000001"));
        self.insert_p("femto", "f", "f", "F", conv("0.000000000000001"));
        self.insert_p("atto", "a", "a", "A", conv("0.000000000000000001"));
        self.insert_p("zepto", "z", "z", "ZO", conv("0.000000000000000000001"));
        self.insert_p("yocto", "y", "y", "YO", conv("0.000000000000000000000001"));
    }

    /// base units: <http://unitsofmeasure.org/ucum.html#para-28>
    fn fill_in_base(&mut self) {
        self.insert_b("meter", "m", "m", "M", M);
        self.insert_b("second", "s", "s", "S", S);
        self.insert_b("gram", "g", "g", "G", G);
        self.insert_b("radian", "rad", "rad", "RAD", RAD);
        self.insert_b("kelvin", "K", "K", "K", K);
        self.insert_b("coulomb", "C", "C", "C", C);
        self.insert_b("candela", "cd", "cd", "CD", CD);
    }

    /// dimensionless units: <http://unitsofmeasure.org/ucum.html#para-29>
    fn fill_in_dimensionless(&mut self) {
        let power_of_ten = "the number ten for arbitrary powers";
        self.insert_l(power_of_ten, "10*", "10*", "10*", 10.into(), false);
        self.insert_l(power_of_ten, "10ⁿ", "10^", "10^", 10.into(), false);
        self.insert_l("the number pi", "π", "[pi]", "[PI]", conv(PI), false);
        self.insert_l("percent", "%", "%", "%", self.inv("100"), false);
        self.insert_l(
            "parts per thousand",
            "ppth",
            "[ppth]",
            "[PPTH]",
            self.inv("1000"),
            false,
        );
        self.insert_l(
            "parts per million",
            "ppm",
            "[ppm]",
            "[PPM]",
            self.inv("1000000"),
            false,
        );
        self.insert_l(
            "parts per billion",
            "ppb",
            "[ppb]",
            "[PPB]",
            self.inv("1000000000"),
            false,
        );
        self.insert_l(
            "parts per trillion",
            "pptr",
            "[pptr]",
            "[PPTR]",
            conv("0.000000000001"),
            false,
        );
    }

    /// SI units: <http://unitsofmeasure.org/ucum.html#para-30>
    fn fill_in_si(&mut self) {
        self.insert_l("mole", "mol", "mol", "MOL", conv(AVOGADRO), true);
        self.insert_b("steradian", "sr", "sr", "SR", RAD * RAD);
        self.insert_b("hertz", "Hz", "Hz", "HZ", S.inverted());
        let newton_dim = G * M / (S * S);
        self.insert_k("newton", "N", "N", "N", newton_dim);
        self.insert_k("pascal", "Pa", "Pa", "PAL", newton_dim / (M * M));
        let joule_dim = newton_dim * M;
        self.insert_k("joule", "J", "J", "J", joule_dim);
        self.insert_k("watt", "W", "W", "W", joule_dim / S);
        let ampere_dim = C / S;
        self.insert_b("ampère", "A", "A", "A", ampere_dim);
        let volt_dim = joule_dim / C;
        self.insert_k("volt", "V", "V", "V", volt_dim);
        self.insert_m("farad", "F", "F", "F", C / volt_dim);
        let ohm_dim = volt_dim / ampere_dim;
        self.insert_k("ohm", "Ω", "Ohm", "OHM", ohm_dim);
        self.insert_m("siemens", "S", "S", "SIE", ohm_dim.inverted());
        let weber_dim = volt_dim * S;
        self.insert_k("weber", "Wb", "Wb", "WB", weber_dim);
        self.insert_f(
            "degree Celsius",
            "°C",
            "Cel",
            "CEL",
            true,
            Function::Cel,
            "1",
            "K",
        );
        self.insert_k("tesla", "T", "T", "T", weber_dim / (M * M));
        self.insert_k("henry", "H", "H", "H", weber_dim / ampere_dim);
        let lumen_dim = CD * RAD * RAD; // cd.sr
        self.insert_b("lumen", "lm", "lm", "LM", lumen_dim);
        self.insert_b("lux", "lx", "lx", "LX", lumen_dim / (M * M));
        self.insert_b("becquerel", "Bq", "Bq", "BQ", S.inverted());
        self.insert_b("gray", "Gy", "Gy", "GY", joule_dim / G);
        self.insert_b("sievert", "Sv", "Sv", "SV", joule_dim / G);
    }

    /// Other units from ISO1000 et al.: <http://unitsofmeasure.org/ucum.html#para-31>
    fn fill_in_iso1000_et_al(&mut self) {
        let pi: T = conv(PI);
        let gon = pi.clone() / conv("200");
        self.insert_r("gon, grade", "ᵍ", "gon", "GON", gon, RAD, false, None);
        let deg = pi.clone() / conv("180");
        self.insert_r("degree", "°", "deg", "DEG", deg, RAD, false, None);
        let min = pi.clone() / conv("10800");
        self.insert_r("minute", "'", "'", "'", min, RAD, false, None);
        let sec = pi / conv("648000");
        self.insert_r("second", "''", "''", "''", sec, RAD, false, None);

        self.insert_m("liter", "l", "l", "L", M * M * M);
        self.insert_m("liter", "L", "L", "L", M * M * M);
        self.insert_c("are", "a", "ar", "AR", 100.into(), M * M);

        self.insert_r("minute", "min", "min", "MIN", 60.into(), S, false, None);
        self.insert_r("hour", "h", "h", "HR", conv("3600"), S, false, None);

        self.insert_r("day", "d", "d", "D", conv("86400"), S, false, None);
        self.insert_r(
            "tropical year",
            "aₜ",
            "a_t",
            "ANN_T",
            conv("31556925.216"),
            S,
            false,
            None,
        );
        let ann_j: T = conv("31557600");
        self.insert_r(
            "mean Julian year",
            "aⱼ",
            "a_j",
            "ANN_J",
            ann_j.clone(),
            S,
            false,
            None,
        );
        self.insert_r(
            "mean Gregorian year",
            "aᵍ",
            "a_g",
            "ANN_G",
            conv("31556952"),
            S,
            false,
            None,
        );
        self.insert_r("year", "a", "a", "ANN", ann_j, S, false, None);
        self.insert_r("week", "wk", "wk", "WK", conv("604800"), S, false, None);
        self.insert_r(
            "synodal month",
            "moₛ",
            "mo_s",
            "MO_S",
            conv("2551442.976"),
            S,
            false,
            None,
        );
        let mo_j: T = conv("2629800");
        self.insert_r(
            "mean Julian month",
            "moⱼ",
            "mo_j",
            "MO_J",
            mo_j.clone(),
            S,
            false,
            None,
        );
        self.insert_r(
            "mean Gregorian month",
            "moᵍ",
            "mo_g",
            "MO_G",
            conv("2629746"),
            S,
            false,
            None,
        );
        self.insert_r("month", "mo", "mo", "MO", mo_j, S, false, None);

        self.insert_c("tonne", "t", "t", "TNE", conv("1000000"), G);
        self.insert_c(
            "bar",
            "bar",
            "bar",
            "BAR",
            conv("100000000"),
            G / (M * S * S),
        );
        self.insert_c(
            "unified atomic mass unit",
            "u",
            "u",
            "AMU",
            conv("0.00000000000000000000000166053906660"),
            G,
        );
        self.insert_c(
            "electronvolt",
            "eV",
            "eV",
            "EV",
            conv("0.0000000000000001602176634"),
            G * M * M / (S * S),
        );
        self.insert_r(
            "astronomic unit",
            "AU",
            "AU",
            "ASU",
            conv("149597870691"),
            M,
            false,
            None,
        );
        self.insert_c("parsec", "pc", "pc", "PRS", conv("30856780000000000"), M);
    }

    /// Natural units: <http://unitsofmeasure.org/ucum.html#para-32>
    fn fill_in_natural_units(&mut self) {
        self.insert_c(
            "velocity of light",
            "c",
            "[c]",
            "[C]",
            conv("299792458"),
            M / S,
        );
        let newton_dim = G * M / (S * S);
        let joule_dim = newton_dim * M;
        self.insert_c(
            "Planck constant",
            "h",
            "[h]",
            "[H]",
            conv(PLANCK),
            joule_dim * S,
        );
        self.insert_c(
            "Boltzmann constant",
            "k",
            "[k]",
            "[K]",
            conv(BOLTZMANN),
            joule_dim / K,
        );
        let volt_dim = joule_dim / C;
        let farad_dim = C / volt_dim;
        self.insert_c(
            "permittivity of vacuum",
            "ε₀",
            "[eps_0]",
            "[EPS_0]",
            conv("0.000000000000008854187817"),
            farad_dim / M,
        );
        let ampere_dim = C / S;
        let mu_0: T = conv::<T>(PI) / conv("2500"); // 4.[pi].10*-7, scaled to the dim of N/A2
        self.insert_c(
            "permeability of vacuum",
            "μ₀",
            "[mu_0]",
            "[MU_0]",
            mu_0,
            newton_dim / (ampere_dim * ampere_dim),
        );
        self.insert_c(
            "elementary charge",
            "e",
            "[e]",
            "[E]",
            conv("0.0000000000000000001602176634"),
            C,
        );
        self.insert_c(
            "electron mass",
            "mₑ",
            "[m_e]",
            "[M_E]",
            conv("0.00000000000000000000000000091093837139"),
            G,
        );
        self.insert_c(
            "proton mass",
            "mₚ",
            "[m_p]",
            "[M_P]",
            conv("0.00000000000000000000000167262192595"),
            G,
        );
        self.insert_c(
            "Newtonian constant of gravitation",
            "G",
            "[G]",
            "[GC]",
            conv(NEWTON),
            M * M * M / (G * S * S),
        );
        let free_fall: T = conv("9.80665");
        self.insert_c(
            "standard acceleration of free fall",
            "gₙ",
            "[g]",
            "[G]",
            free_fall.clone(),
            M / (S * S),
        );
        let pascal_dim = newton_dim / (M * M);
        self.insert_r(
            "standard atmosphere",
            "atm",
            "atm",
            "ATM",
            conv("101325000"),
            pascal_dim,
            false,
            None,
        );
        self.insert_c(
            "light-year",
            "l.y.",
            "[ly]",
            "[LY]",
            conv("9460730472580800"), /* [c].a_j */
            M,
        );
        let accel_dim = M / (S * S);
        self.insert_c("gram-force", "gf", "gf", "GF", free_fall, G * accel_dim);
        self.insert_r(
            "pound force",
            "lbf",
            "[lbf_av]",
            "[LBF_AV]",
            conv("4448.2216152605"),
            G * accel_dim,
            false,
            None,
        );
    }

    /// CGS units: <http://unitsofmeasure.org/ucum.html#para-33>
    fn fill_in_cgs(&mut self) {
        let c = T::from(1) / 100.into();
        let c2 = c.clone() * c.clone();
        self.insert_c("Kayser", "K", "Ky", "KY", 100.into(), M.inverted());
        self.insert_c("Gal", "Gal", "Gal", "GL", c.clone(), M / (S * S));
        self.insert_c("dyne", "dyn", "dyn", "DYN", c.clone(), G * M / (S * S));
        self.insert_c("erg", "erg", "erg", "ERG", c2.clone(), G * M * M / (S * S));
        self.insert_c("Poise", "P", "P", "P", 100.into(), G / (S * M));
        self.insert_c("Biot", "Bi", "Bi", "BI", 10.into(), C / S);
        self.insert_c("Stokes", "St", "St", "ST", c2.clone(), M * M / S);
        self.insert_c(
            "Maxwell",
            "Mx",
            "Mx",
            "MX",
            conv("0.00001"),
            G * M * M / (S * C),
        );
        self.insert_c("Gauss", "Gs", "G", "GS", conv("0.1"), G / (S * C));
        self.insert_c(
            "Oersted",
            "Oe",
            "Oe",
            "OE",
            conv("79.57747154594766788444188169"),
            C / (S * M),
        );
        self.insert_c(
            "Gilbert",
            "Gb",
            "Gb",
            "GB",
            conv("0.7957747154594766788444188169"),
            C / S,
        );
        self.insert_c("stilb", "sb", "sb", "SB", conv("10000"), CD / (M * M));
        self.insert_c(
            "Lambert",
            "L",
            "Lmb",
            "LMB",
            conv("3183.098861837906715377675267"),
            CD / (M * M),
        );
        self.insert_c("phot", "ph", "ph", "PHT", c2, CD * RAD * RAD / (M * M));
        self.insert_c("Curie", "Ci", "Ci", "CI", conv("37000000000"), S.inverted());
        self.insert_c("Roentgen", "R", "R", "ROE", conv("0.000000258"), C / G);
        self.insert_c(
            "radiation absorbed dose",
            "RAD",
            "RAD",
            "[RAD]",
            c.clone(),
            M * M / (S * S),
        );
        self.insert_c(
            "radiation equivalent man",
            "REM",
            "REM",
            "[REM]",
            c,
            M * M / (S * S),
        );
    }

    /// International customary units: <http://unitsofmeasure.org/ucum.html#intcust>
    fn fill_in_intcust(&mut self) {
        self.insert_d("inch", "in", "[in_i]", "[IN_I]", false, "254e-2", "cm");
        self.insert_d("foot", "ft", "[ft_i]", "[FT_I]", false, "12", "[in_i]");
        self.insert_d("yard", "yd", "[yd_i]", "[YD_I]", false, "3", "[ft_i]");
        self.insert_d("mile", "mi", "[mi_i]", "[MI_I]", false, "5280", "[ft_i]");
        self.insert_d("fathom", "fth", "[fth_i]", "[FTH_I]", false, "6", "[ft_i]");
        self.insert_d(
            "nautical mile",
            "n.mi",
            "[nmi_i]",
            "[NMI_I]",
            false,
            "1852",
            "m",
        );
        self.insert_d("knot", "knot", "[kn_i]", "[KN_I]", false, "1", "[nmi_i]/h");
        self.insert_d(
            "square inch",
            "[sin_i]",
            "[sin_i]",
            "[SIN_I]",
            false,
            "1",
            "[in_i]2",
        );
        self.insert_d(
            "square foot",
            "[sft_i]",
            "[sft_i]",
            "[SFT_I]",
            false,
            "1",
            "[ft_i]2",
        );
        self.insert_d(
            "square yard",
            "[syd_i]",
            "[syd_i]",
            "[SYD_I]",
            false,
            "1",
            "[yd_i]2",
        );
        self.insert_d(
            "cubic inch",
            "[cin_i]",
            "[cin_i]",
            "[CIN_I]",
            false,
            "1",
            "[in_i]3",
        );
        self.insert_d(
            "cubic foot",
            "[cft_i]",
            "[cft_i]",
            "[CFT_I]",
            false,
            "1",
            "[ft_i]3",
        );
        self.insert_d(
            "cubic yard",
            "cu.yd",
            "[cyd_i]",
            "[CYD_I]",
            false,
            "1",
            "[yd_i]3",
        );
        self.insert_d(
            "board foot",
            "[bf_i]",
            "[bf_i]",
            "[BF_I]",
            false,
            "144",
            "[in_i]3",
        );
        self.insert_d(
            "cord", "[cr_i]", "[cr_i]", "[CR_I]", false, "128", "[ft_i]3",
        );
        self.insert_d("mil", "mil", "[mil_i]", "[MIL_I]", false, "1e-3", "[in_i]");
        self.insert_d(
            "circular mil",
            "circ.mil",
            "[cml_i]",
            "[CML_I]",
            false,
            "1",
            "[pi]/4.[mil_i]2",
        );
        self.insert_d("hand", "hd", "[hd_i]", "[HD_I]", false, "4", "[in_i]");
    }

    /// Older U.S. "survey" lengths: <http://unitsofmeasure.org/ucum.html#us-lengths>
    fn fill_in_us_lengths(&mut self) {
        self.insert_d(
            "foot", "ftus", "[ft_us]", "[FT_US]", false, "1200", "m/3937",
        );
        self.insert_d(
            "yard", "[yd_us]", "[yd_us]", "[YD_US]", false, "3", "[ft_us]",
        );
        self.insert_d(
            "inch",
            "[in_us]",
            "[in_us]",
            "[IN_US]",
            false,
            "1",
            "[ft_us]/12",
        );
        self.insert_d(
            "rod", "[rd_us]", "[rd_us]", "[RD_US]", false, "16.5", "[ft_us]",
        );
        self.insert_d(
            "Gunter's chain",
            "[ch_us]",
            "[ch_us]",
            "[CH_US]",
            false,
            "4",
            "[rd_us]",
        );
        self.insert_d(
            "link for Gunter's chain",
            "[lk_us]",
            "[lk_us]",
            "[LK_US]",
            false,
            "1",
            "[ch_us]/100",
        );
        self.insert_d(
            "Ramden's chain",
            "[rch_us]",
            "[rch_us]",
            "[RCH_US]",
            false,
            "100",
            "[ft_us]",
        );
        self.insert_d(
            "link for Ramden's chain",
            "[rlk_us]",
            "[rlk_us]",
            "[RLK_US]",
            false,
            "1",
            "[rch_us]/100",
        );
        self.insert_d(
            "fathom", "[fth_us]", "[fth_us]", "[FTH_US]", false, "6", "[ft_us]",
        );
        self.insert_d(
            "furlong", "[fur_us]", "[fur_us]", "[FUR_US]", false, "40", "[rd_us]",
        );
        self.insert_d(
            "mile", "[mi_us]", "[mi_us]", "[MI_US]", false, "8", "[fur_us]",
        );
        self.insert_d(
            "acre", "[acr_us]", "[acr_us]", "[ACR_US]", false, "160", "[rd_us]2",
        );
        self.insert_d(
            "square rod",
            "[srd_us]",
            "[srd_us]",
            "[SRD_US]",
            false,
            "1",
            "[rd_us]2",
        );
        self.insert_d(
            "square mile",
            "[smi_us]",
            "[smi_us]",
            "[SMI_US]",
            false,
            "1",
            "[mi_us]2",
        );
        self.insert_d("section", "[sct]", "[sct]", "[SCT]", false, "1", "[mi_us]2");
        self.insert_d("township", "[twp]", "[twp]", "[TWP]", false, "36", "[sct]");
        self.insert_d(
            "mil", "[mil_us]", "[mil_us]", "[MIL_US]", false, "1e-3", "[in_us]",
        );
    }

    /// British Imperial lengths: <http://unitsofmeasure.org/ucum.html#brit-length>
    fn fill_in_brit_lengths(&mut self) {
        self.insert_d(
            "inch", "[in_br]", "[in_br]", "[IN_BR]", false, "2.539998", "cm",
        );
        self.insert_d(
            "foot", "[ft_br]", "[ft_br]", "[FT_BR]", false, "12", "[in_br]",
        );
        self.insert_d(
            "rod", "[rd_br]", "[rd_br]", "[RD_BR]", false, "16.5", "[ft_br]",
        );
        self.insert_d(
            "Gunter's chain",
            "[ch_br]",
            "[ch_br]",
            "[CH_BR]",
            false,
            "4",
            "[rd_br]",
        );
        self.insert_d(
            "link for Gunter's chain",
            "[lk_br]",
            "[lk_br]",
            "[LK_BR]",
            false,
            "1",
            "[ch_br]/100",
        );
        self.insert_d(
            "fathom", "[fth_br]", "[fth_br]", "[FTH_BR]", false, "6", "[ft_br]",
        );
        self.insert_d(
            "pace", "[pc_br]", "[pc_br]", "[PC_BR]", false, "2.5", "[ft_br]",
        );
        self.insert_d(
            "yard", "[yd_br]", "[yd_br]", "[YD_BR]", false, "3", "[ft_br]",
        );
        self.insert_d(
            "mile", "[mi_br]", "[mi_br]", "[MI_BR]", false, "5280", "[ft_br]",
        );
        self.insert_d(
            "nautical mile",
            "[nmi_br]",
            "[nmi_br]",
            "[NMI_BR]",
            false,
            "6080",
            "[ft_br]",
        );
        self.insert_d(
            "knot",
            "[kn_br]",
            "[kn_br]",
            "[KN_BR]",
            false,
            "1",
            "[nmi_br]/h",
        );
        self.insert_d(
            "acre", "[acr_br]", "[acr_br]", "[ACR_BR]", false, "4840", "[yd_br]2",
        );
    }

    /// U.S. volumes: <http://unitsofmeasure.org/ucum.html#us-volumes>
    fn fill_in_us_volumes(&mut self) {
        self.insert_d(
            "Queen Anne's wine gallon",
            "[gal_us]",
            "[gal_us]",
            "[GAL_US]",
            false,
            "231",
            "[in_i]3",
        );
        self.insert_d(
            "barrel", "[bbl_us]", "[bbl_us]", "[BBL_US]", false, "42", "[gal_us]",
        );
        self.insert_d(
            "quart",
            "[qt_us]",
            "[qt_us]",
            "[QT_US]",
            false,
            "1",
            "[gal_us]/4",
        );
        self.insert_d(
            "pint",
            "[pt_us]",
            "[pt_us]",
            "[PT_US]",
            false,
            "1",
            "[qt_us]/2",
        );
        self.insert_d(
            "gill",
            "[gil_us]",
            "[gil_us]",
            "[GIL_US]",
            false,
            "1",
            "[pt_us]/4",
        );
        self.insert_d(
            "fluid ounce",
            "oz fl",
            "[foz_us]",
            "[FOZ_US]",
            false,
            "1",
            "[gil_us]/4",
        );
        self.insert_d(
            "fluid dram",
            "[fdr_us]",
            "[fdr_us]",
            "[FDR_US]",
            false,
            "1",
            "[foz_us]/8",
        );
        self.insert_d(
            "minim",
            "[min_us]",
            "[min_us]",
            "[MIN_US]",
            false,
            "1",
            "[fdr_us]/60",
        );
        self.insert_d(
            "cord", "[crd_us]", "[crd_us]", "[CRD_US]", false, "128", "[ft_i]3",
        );
        self.insert_d(
            "bushel", "[bu_us]", "[bu_us]", "[BU_US]", false, "2150.42", "[in_i]3",
        );
        self.insert_d(
            "historical winchester gallon",
            "[gal_wi]",
            "[gal_wi]",
            "[GAL_WI]",
            false,
            "1",
            "[bu_us]/8",
        );
        self.insert_d(
            "peck",
            "[pk_us]",
            "[pk_us]",
            "[PK_US]",
            false,
            "1",
            "[bu_us]/4",
        );
        self.insert_d(
            "dry quart",
            "[dqt_us]",
            "[dqt_us]",
            "[DQT_US]",
            false,
            "1",
            "[pk_us]/8",
        );
        self.insert_d(
            "dry pint",
            "[dpt_us]",
            "[dpt_us]",
            "[DPT_US]",
            false,
            "1",
            "[dqt_us]/2",
        );
        self.insert_d(
            "tablespoon",
            "[tbs_us]",
            "[tbs_us]",
            "[TBS_US]",
            false,
            "1",
            "[foz_us]/2",
        );
        self.insert_d(
            "teaspoon",
            "[tsp_us]",
            "[tsp_us]",
            "[TSP_US]",
            false,
            "1",
            "[tbs_us]/3",
        );
        self.insert_d(
            "cup", "[cup_us]", "[cup_us]", "[CUP_US]", false, "16", "[tbs_us]",
        );
        self.insert_d(
            "metric fluid ounce",
            "oz fl",
            "[foz_m]",
            "[FOZ_M]",
            false,
            "30",
            "mL",
        );
        self.insert_d(
            "metric cup",
            "[cup_m]",
            "[cup_m]",
            "[CUP_M]",
            false,
            "240",
            "mL",
        );
        self.insert_d(
            "metric teaspoon",
            "[tsp_m]",
            "[tsp_m]",
            "[TSP_M]",
            false,
            "5",
            "mL",
        );
        self.insert_d(
            "metric tablespoon",
            "[tbs_m]",
            "[tbs_m]",
            "[TBS_M]",
            false,
            "15",
            "mL",
        );
    }

    /// British Imperial volumes: <http://unitsofmeasure.org/ucum.html#brit-volumes>
    fn fill_in_brit_volumes(&mut self) {
        self.insert_d(
            "gallon", "[gal_br]", "[gal_br]", "[GAL_BR]", false, "4.54609", "l",
        );
        self.insert_d(
            "peck", "[pk_br]", "[pk_br]", "[PK_BR]", false, "2", "[gal_br]",
        );
        self.insert_d(
            "bushel", "[bu_br]", "[bu_br]", "[BU_BR]", false, "4", "[pk_br]",
        );
        self.insert_d(
            "quart",
            "[qt_br]",
            "[qt_br]",
            "[QT_BR]",
            false,
            "1",
            "[gal_br]/4",
        );
        self.insert_d(
            "pint",
            "[pt_br]",
            "[pt_br]",
            "[PT_BR]",
            false,
            "1",
            "[qt_br]/2",
        );
        self.insert_d(
            "gill",
            "[gil_br]",
            "[gil_br]",
            "[GIL_BR]",
            false,
            "1",
            "[pt_br]/4",
        );
        self.insert_d(
            "fluid ounce",
            "[foz_br]",
            "[foz_br]",
            "[FOZ_BR]",
            false,
            "1",
            "[gil_br]/5",
        );
        self.insert_d(
            "fluid dram",
            "[fdr_br]",
            "[fdr_br]",
            "[FDR_BR]",
            false,
            "1",
            "[foz_br]/8",
        );
        self.insert_d(
            "minim",
            "[min_br]",
            "[min_br]",
            "[MIN_BR]",
            false,
            "1",
            "[fdr_br]/60",
        );
    }

    /// Avoirdupois weights: <http://unitsofmeasure.org/ucum.html#avoirdupois>
    fn fill_in_avoirdupois(&mut self) {
        self.insert_d("grain", "[gr]", "[gr]", "[GR]", false, "64.79891", "mg");
        self.insert_d("pound", "lb", "[lb_av]", "[LB_AV]", false, "7000", "[gr]");
        self.insert_d(
            "ounce",
            "oz",
            "[oz_av]",
            "[OZ_AV]",
            false,
            "1",
            "[lb_av]/16",
        );
        self.insert_d(
            "dram",
            "[dr_av]",
            "[dr_av]",
            "[DR_AV]",
            false,
            "1",
            "[oz_av]/16",
        );
        self.insert_d(
            "short hundredweight",
            "[scwt_av]",
            "[scwt_av]",
            "[SCWT_AV]",
            false,
            "100",
            "[lb_av]",
        );
        self.insert_d(
            "long hundredweight",
            "[lcwt_av]",
            "[lcwt_av]",
            "[LCWT_AV]",
            false,
            "112",
            "[lb_av]",
        );
        self.insert_d(
            "short ton",
            "[ston_av]",
            "[ston_av]",
            "[STON_AV]",
            false,
            "20",
            "[scwt_av]",
        );
        self.insert_d(
            "long ton",
            "[lton_av]",
            "[lton_av]",
            "[LTON_AV]",
            false,
            "20",
            "[lcwt_av]",
        );
        self.insert_d(
            "stone",
            "[stone_av]",
            "[stone_av]",
            "[STONE_AV]",
            false,
            "14",
            "[lb_av]",
        );
    }

    /// Troy weights: <http://unitsofmeasure.org/ucum.html#troy>
    fn fill_in_troy(&mut self) {
        self.insert_d(
            "pennyweight",
            "[pwt_tr]",
            "[pwt_tr]",
            "[PWT_TR]",
            false,
            "24",
            "[gr]",
        );
        self.insert_d(
            "ounce", "[oz_tr]", "[oz_tr]", "[OZ_TR]", false, "20", "[pwt_tr]",
        );
        self.insert_d(
            "pound", "[lb_tr]", "[lb_tr]", "[LB_TR]", false, "12", "[oz_tr]",
        );
    }

    /// Apothecaries' weights: <http://unitsofmeasure.org/ucum.html#apoth>
    fn fill_in_apothecaries(&mut self) {
        self.insert_d(
            "scruple", "[sc_ap]", "[sc_ap]", "[SC_AP]", false, "20", "[gr]",
        );
        self.insert_d(
            "dram", "[dr_ap]", "[dr_ap]", "[DR_AP]", false, "3", "[sc_ap]",
        );
        self.insert_d(
            "ounce", "[oz_ap]", "[oz_ap]", "[OZ_AP]", false, "8", "[dr_ap]",
        );
        self.insert_d(
            "pound", "[lb_ap]", "[lb_ap]", "[LB_AP]", false, "12", "[oz_ap]",
        );
        self.insert_d(
            "metric ounce",
            "[oz_m]",
            "[oz_m]",
            "[OZ_M]",
            false,
            "28",
            "g",
        );
    }

    /// Units used in typesetting: <http://unitsofmeasure.org/ucum.html#typeset>
    fn fill_in_typesetting(&mut self) {
        self.insert_d("line", "[lne]", "[lne]", "[LNE]", false, "1", "[in_i]/12");
        self.insert_d("point", "[pnt]", "[pnt]", "[PNT]", false, "1", "[lne]/6");
        self.insert_d("pica", "[pca]", "[pca]", "[PCA]", false, "12", "[pnt]");
        self.insert_d(
            "Printer's point",
            "[pnt_pr]",
            "[pnt_pr]",
            "[PNT_PR]",
            false,
            "0.013837",
            "[in_i]",
        );
        self.insert_d(
            "Printer's pica",
            "[pca_pr]",
            "[pca_pr]",
            "[PCA_PR]",
            false,
            "12",
            "[pnt_pr]",
        );
        self.insert_d("pied", "[pied]", "[pied]", "[PIED]", false, "32.48", "cm");
        self.insert_d(
            "pouce",
            "[pouce]",
            "[pouce]",
            "[POUCE]",
            false,
            "1",
            "[pied]/12",
        );
        self.insert_d(
            "ligne",
            "[ligne]",
            "[ligne]",
            "[LIGNE]",
            false,
            "1",
            "[pouce]/12",
        );
        self.insert_d(
            "didot",
            "[didot]",
            "[didot]",
            "[DIDOT]",
            false,
            "1",
            "[ligne]/6",
        );
        self.insert_d(
            "cicero", "[cicero]", "[cicero]", "[CICERO]", false, "12", "[didot]",
        );
    }

    /// Other units for heat and temperature: <http://unitsofmeasure.org/ucum.html#heat>
    fn fill_in_heat(&mut self) {
        self.insert_f(
            "degree Fahrenheit",
            "°F",
            "[degF]",
            "[DEGF]",
            false,
            Function::DegF,
            "5",
            "K/9",
        );
        self.insert_d(
            "degree Rankine",
            "°R",
            "[degR]",
            "[DEGR]",
            false,
            "5",
            "K/9",
        );
        self.insert_f(
            "degree Réaumur",
            "°Ré",
            "[degRe]",
            "[DEGRE]",
            false,
            Function::DegRe,
            "5",
            "K/4",
        );
        self.insert_d(
            "calorie at 15 °C",
            "cal15°C",
            "cal_[15]",
            "CAL_[15]",
            true,
            "4.18580",
            "J",
        );
        self.insert_d(
            "calorie at 20 °C",
            "cal20°C",
            "cal_[20]",
            "CAL_[20]",
            true,
            "4.18190",
            "J",
        );
        self.insert_d(
            "mean calorie",
            "calm",
            "cal_m",
            "CAL_M",
            true,
            "4.19002",
            "J",
        );
        self.insert_d(
            "international table calorie",
            "calIT",
            "cal_IT",
            "CAL_IT",
            true,
            "4.1868",
            "J",
        );
        self.insert_d(
            "thermochemical calorie",
            "calth",
            "cal_th",
            "CAL_TH",
            true,
            "4.184",
            "J",
        );
        self.insert_d("calorie", "cal", "cal", "CAL", true, "1", "cal_th");
        self.insert_d(
            "nutrition label Calories",
            "Cal",
            "[Cal]",
            "[CAL]",
            false,
            "1",
            "kcal_th",
        );
        self.insert_d(
            "British thermal unit at 39 °F",
            "Btu39°F",
            "[Btu_39]",
            "[BTU_39]",
            false,
            "1.05967",
            "kJ",
        );
        self.insert_d(
            "British thermal unit at 59 °F",
            "Btu59°F",
            "[Btu_59]",
            "[BTU_59]",
            false,
            "1.05480",
            "kJ",
        );
        self.insert_d(
            "British thermal unit at 60 °F",
            "Btu60°F",
            "[Btu_60]",
            "[BTU_60]",
            false,
            "1.05468",
            "kJ",
        );
        self.insert_d(
            "mean British thermal unit",
            "Btum",
            "[Btu_m]",
            "[BTU_M]",
            false,
            "1.05587",
            "kJ",
        );
        self.insert_d(
            "international table British thermal unit",
            "BtuIT",
            "[Btu_IT]",
            "[BTU_IT]",
            false,
            "1.05505585262",
            "kJ",
        );
        self.insert_d(
            "thermochemical British thermal unit",
            "Btuth",
            "[Btu_th]",
            "[BTU_TH]",
            false,
            "1.054350",
            "kJ",
        );
        self.insert_d(
            "British thermal unit",
            "btu",
            "[Btu]",
            "[BTU]",
            false,
            "1",
            "[Btu_th]",
        );
        self.insert_d(
            "horsepower",
            "[HP]",
            "[HP]",
            "[HP]",
            false,
            "550",
            "[ft_i].[lbf_av]/s",
        );
        self.insert_d("tex", "tex", "tex", "TEX", true, "1", "g/km");
        self.insert_d("Denier", "den", "[den]", "[DEN]", false, "1", "g/9/km");
    }

    /// Units used predominantly in clinical medicine: <http://unitsofmeasure.org/ucum.html#clinical>
    fn fill_in_clinical(&mut self) {
        self.insert_d(
            "meter of water column",
            "m H 2 O",
            "m[H2O]",
            "M[H2O]",
            true,
            "980665e-5",
            "kPa",
        );
        self.insert_d(
            "meter of mercury column",
            "m Hg",
            "m[Hg]",
            "M[HG]",
            true,
            "133.3220",
            "kPa",
        );
        self.insert_d(
            "inch of water column",
            "in H 2 O",
            "[in_i'H2O]",
            "[IN_I'H2O]",
            false,
            "1",
            "m[H2O].[in_i]/m",
        );
        self.insert_d(
            "inch of mercury column",
            "in Hg",
            "[in_i'Hg]",
            "[IN_I'HG]",
            false,
            "1",
            "m[Hg].[in_i]/m",
        );
        self.insert_d(
            "peripheral vascular resistance unit",
            "P.R.U.",
            "[PRU]",
            "[PRU]",
            false,
            "1",
            "mm[Hg].s/ml",
        );
        self.insert_d(
            "Wood unit",
            "Wood U.",
            "[wood'U]",
            "[WOOD'U]",
            false,
            "1",
            "mm[Hg].min/L",
        );
        self.insert_d("diopter", "dpt", "[diop]", "[DIOP]", false, "1", "/m");
        self.insert_f(
            "prism diopter",
            "PD",
            "[p'diop]",
            "[P'DIOP]",
            false,
            Function::TanTimes100,
            "1",
            "rad",
        );
        self.insert_f(
            "percent of slope",
            "%",
            "%[slope]",
            "%[SLOPE]",
            false,
            Function::HundredTan,
            "1",
            "deg",
        );
        self.insert_d(
            "mesh", "[mesh_i]", "[mesh_i]", "[MESH_I]", false, "1", "/[in_i]",
        );
        self.insert_d("Charrière", "Ch", "[Ch]", "[CH]", false, "1", "mm/3");
        self.insert_d("drop", "drp", "[drp]", "[DRP]", false, "1", "ml/20");
        self.insert_d(
            "Hounsfield unit",
            "HF",
            "[hnsf'U]",
            "[HNSF'U]",
            false,
            "1",
            "1",
        );
        self.insert_d(
            "metabolic equivalent",
            "MET",
            "[MET]",
            "[MET]",
            false,
            "3.5",
            "mL/min/kg",
        );
        self.insert_f(
            "homeopathic potency of decimal series (retired)",
            "X",
            "[hp'_X]",
            "[HP'_X]",
            false,
            Function::HpX,
            "1",
            "1",
        );
        self.insert_f(
            "homeopathic potency of centesimal series (retired)",
            "C",
            "[hp'_C]",
            "[HP'_C]",
            false,
            Function::HpC,
            "1",
            "1",
        );
        self.insert_f(
            "homeopathic potency of millesimal series (retired)",
            "M",
            "[hp'_M]",
            "[HP'_M]",
            false,
            Function::HpM,
            "1",
            "1",
        );
        self.insert_f(
            "homeopathic potency of quintamillesimal series (retired)",
            "Q",
            "[hp'_Q]",
            "[HP'_Q]",
            false,
            Function::HpQ,
            "1",
            "1",
        );
        self.insert_a(
            "homeopathic potency of decimal hahnemannian series",
            "X",
            "[hp_X]",
            "[HP_X]",
            false,
        );
        self.insert_a(
            "homeopathic potency of centesimal hahnemannian series",
            "C",
            "[hp_C]",
            "[HP_C]",
            false,
        );
        self.insert_a(
            "homeopathic potency of millesimal hahnemannian series",
            "M",
            "[hp_M]",
            "[HP_M]",
            false,
        );
        self.insert_a(
            "homeopathic potency of quintamillesimal hahnemannian series",
            "Q",
            "[hp_Q]",
            "[HP_Q]",
            false,
        );
        self.insert_a(
            "homeopathic potency of decimal korsakovian series",
            "X",
            "[kp_X]",
            "[KP_X]",
            false,
        );
        self.insert_a(
            "homeopathic potency of centesimal korsakovian series",
            "C",
            "[kp_C]",
            "[KP_C]",
            false,
        );
        self.insert_a(
            "homeopathic potency of millesimal korsakovian series",
            "M",
            "[kp_M]",
            "[KP_M]",
            false,
        );
        self.insert_a(
            "homeopathic potency of quintamillesimal korsakovian series",
            "Q",
            "[kp_Q]",
            "[KP_Q]",
            false,
        );
    }

    /// Units used in chemical and biomedical laboratories: <http://unitsofmeasure.org/ucum.html#chemical>
    fn fill_in_chemical(&mut self) {
        self.insert_d("equivalents", "eq", "eq", "EQ", true, "1", "mol");
        self.insert_d("osmole", "osm", "osm", "OSM", true, "1", "mol");
        self.insert_f(
            "pH",
            "pH",
            "[pH]",
            "[PH]",
            false,
            Function::PH,
            "1",
            "mol/l",
        );
        self.insert_d("gram percent", "g%", "g%", "G%", true, "1", "g/dl");
        self.insert_d("Svedberg unit", "S", "[S]", "[S]", false, "1", "10*-13.s");
        self.insert_d("high power field", "HPF", "[HPF]", "[HPF]", false, "1", "1");
        self.insert_d(
            "low power field",
            "LPF",
            "[LPF]",
            "[LPF]",
            false,
            "100",
            "1",
        );
        self.insert_d("katal", "kat", "kat", "KAT", true, "1", "mol/s");
        self.insert_d("Unit", "U", "U", "U", true, "1", "umol/min");
        self.insert_a("international unit", "IU", "[iU]", "[IU]", true);
        self.insert_d(
            "international unit",
            "i.U.",
            "[IU]",
            "[IU]",
            true,
            "1",
            "[iU]",
        );
        self.insert_a("arbitrary unit", "arb. U", "[arb'U]", "[ARB'U]", false);
        self.insert_a(
            "United States Pharmacopeia unit",
            "U.S.P.",
            "[USP'U]",
            "[USP'U]",
            false,
        );
        self.insert_a("GPL unit", "[GPL'U]", "[GPL'U]", "[GPL'U]", false);
        self.insert_a("MPL unit", "[MPL'U]", "[MPL'U]", "[MPL'U]", false);
        self.insert_a("APL unit", "[APL'U]", "[APL'U]", "[APL'U]", false);
        self.insert_a("Bethesda unit", "[beth'U]", "[beth'U]", "[BETH'U]", false);
        self.insert_a(
            "anti factor Xa unit",
            "[anti'Xa'U]",
            "[anti'Xa'U]",
            "[ANTI'XA'U]",
            false,
        );
        self.insert_a("Todd unit", "[todd'U]", "[todd'U]", "[TODD'U]", false);
        self.insert_a("Dye unit", "[dye'U]", "[dye'U]", "[DYE'U]", false);
        self.insert_a("Somogyi unit", "[smgy'U]", "[smgy'U]", "[SMGY'U]", false);
        self.insert_a("Bodansky unit", "[bdsk'U]", "[bdsk'U]", "[BDSK'U]", false);
        self.insert_a("King-Armstrong unit", "[ka'U]", "[ka'U]", "[KA'U]", false);
        self.insert_a("Kunkel unit", "[knk'U]", "[knk'U]", "[KNK'U]", false);
        self.insert_a("Mac Lagan unit", "[mclg'U]", "[mclg'U]", "[MCLG'U]", false);
        self.insert_a("tuberculin unit", "[tb'U]", "[tb'U]", "[TB'U]", false);
        self.insert_a(
            "50% cell culture infectious dose",
            "CCID50",
            "[CCID_50]",
            "[CCID_50]",
            false,
        );
        self.insert_a(
            "50% tissue culture infectious dose",
            "TCID50",
            "[TCID_50]",
            "[TCID_50]",
            false,
        );
        self.insert_a(
            "50% embryo infectious dose",
            "EID50",
            "[EID_50]",
            "[EID_50]",
            false,
        );
        self.insert_a("plaque forming units", "PFU", "[PFU]", "[PFU]", false);
        self.insert_a("focus forming units", "FFU", "[FFU]", "[FFU]", false);
        self.insert_a("colony forming units", "CFU", "[CFU]", "[CFU]", false);
        self.insert_a("index of reactivity", "IR", "[IR]", "[IR]", false);
        self.insert_a(
            "bioequivalent allergen unit",
            "BAU",
            "[BAU]",
            "[BAU]",
            false,
        );
        self.insert_a("allergen unit", "AU", "[AU]", "[AU]", false);
        self.insert_a(
            "allergen unit for Ambrosia artemisiifolia",
            "Amb a 1 U",
            "[Amb'a'1'U]",
            "[AMB'A'1'U]",
            false,
        );
        self.insert_a("protein nitrogen unit", "PNU", "[PNU]", "[PNU]", false);
        self.insert_a("Limit of flocculation", "Lf", "[Lf]", "[LF]", false);
        self.insert_a("D-antigen unit", "[D'ag'U]", "[D'ag'U]", "[D'AG'U]", false);
        self.insert_a(
            "fibrinogen equivalent unit",
            "[FEU]",
            "[FEU]",
            "[FEU]",
            false,
        );
        self.insert_a("ELISA unit", "[ELU]", "[ELU]", "[ELU]", false);
        self.insert_a("Ehrlich unit", "[EU]", "[EU]", "[EU]", false);
    }

    /// Levels: <http://unitsofmeasure.org/ucum.html#levels>
    fn fill_in_levels(&mut self) {
        self.insert_f("neper", "Np", "Np", "NEP", true, Function::Ln, "1", "1");
        self.insert_f("bel", "B", "B", "B", true, Function::Lg, "1", "1");
        self.insert_f(
            "bel sound pressure",
            "B(SPL)",
            "B[SPL]",
            "B[SPL]",
            true,
            Function::TwoLg,
            "2",
            "10*-5.Pa",
        );
        self.insert_f(
            "bel volt",
            "B(V)",
            "B[V]",
            "B[V]",
            true,
            Function::TwoLg,
            "1",
            "V",
        );
        self.insert_f(
            "bel millivolt",
            "B(mV)",
            "B[mV]",
            "B[MV]",
            true,
            Function::TwoLg,
            "1",
            "mV",
        );
        self.insert_f(
            "bel microvolt",
            "B(μV)",
            "B[uV]",
            "B[UV]",
            true,
            Function::TwoLg,
            "1",
            "uV",
        );
        self.insert_f(
            "bel 10 nanovolt",
            "B(10 nV)",
            "B[10.nV]",
            "B[10.NV]",
            true,
            Function::TwoLg,
            "10",
            "nV",
        );
        self.insert_f(
            "bel watt",
            "B(W)",
            "B[W]",
            "B[W]",
            true,
            Function::Lg,
            "1",
            "W",
        );
        self.insert_f(
            "bel kilowatt",
            "B(kW)",
            "B[kW]",
            "B[KW]",
            true,
            Function::Lg,
            "1",
            "kW",
        );
    }

    /// Miscellaneous units: <http://unitsofmeasure.org/ucum.html#misc>
    fn fill_in_misc(&mut self) {
        self.insert_d("stere", "st", "st", "STR", true, "1", "m3");
        self.insert_d("Ångström", "Å", "Ao", "AO", false, "0.1", "nm");
        self.insert_d("barn", "b", "b", "BRN", false, "100", "fm2");
        self.insert_d(
            "technical atmosphere",
            "at",
            "att",
            "ATT",
            false,
            "1",
            "kgf/cm2",
        );
        self.insert_d("mho", "mho", "mho", "MHO", true, "1", "S");
        self.insert_d(
            "pound per square inch",
            "psi",
            "[psi]",
            "[PSI]",
            false,
            "1",
            "[lbf_av]/[in_i]2",
        );
        self.insert_d("circle", "circ", "circ", "CIRC", false, "2", "[pi].rad");
        self.insert_d("sphere", "sph", "sph", "SPH", false, "4", "[pi].sr");
        self.insert_d(
            "metric carat",
            "ctm",
            "[car_m]",
            "[CAR_M]",
            false,
            "2e-1",
            "g",
        );
        self.insert_d(
            "carat of gold alloys",
            "ct Au",
            "[car_Au]",
            "[CAR_AU]",
            false,
            "1",
            "/24",
        );
        self.insert_d(
            "Smoot", "[smoot]", "[smoot]", "[SMOOT]", false, "67", "[in_i]",
        );
        self.insert_f(
            "meter per square seconds per square root of hertz",
            "[m/s2/Hz^(1/2)]",
            "[m/s2/Hz^(1/2)]",
            "[M/S2/HZ^(1/2)]",
            false,
            Function::Sqrt,
            "1",
            "m2/s4/Hz",
        );
        self.insert_d(
            "Nephelometric Turbidity Unit",
            "[NTU]",
            "[NTU]",
            "[NTU]",
            false,
            "1",
            "1",
        );
        self.insert_d(
            "Formazin Nephelometric Unit",
            "[FNU]",
            "[FNU]",
            "[FNU]",
            false,
            "1",
            "1",
        );
    }

    /// Units used in information technology: <http://unitsofmeasure.org/ucum.html#infotech>
    fn fill_in_infotech(&mut self) {
        self.insert_f(
            "bit",
            "bits",
            "bit_s",
            "BIT_S",
            false,
            Function::Ld,
            "1",
            "1",
        );
        self.insert_d("bit", "bit", "bit", "BIT", true, "1", "1");
        self.insert_d("byte", "B", "By", "BY", true, "8", "bit");
        self.insert_d("baud", "Bd", "Bd", "BD", true, "1", "/s");
    }

    /// The special prefix symbols for powers of 2: <http://unitsofmeasure.org/ucum.html#infopfx>
    fn fill_in_info_prefixes(&mut self) {
        self.insert_p("kibi", "Ki", "Ki", "KIB", conv("1024"));
        self.insert_p("mebi", "Mi", "Mi", "MIB", conv("1048576"));
        self.insert_p("gibi", "Gi", "Gi", "GIB", conv("1073741824"));
        self.insert_p("tebi", "Ti", "Ti", "TIB", conv("1099511627776"));
    }

    // choose the appropriate key (case sensitive or case insensitive)
    fn get_key<'a>(&self, cs: &'a str, ci: &'a str) -> &'a str {
        if self.system.case_sensitive { cs } else { ci }
    }

    #[inline]
    // insert prefix
    fn insert_p(
        &mut self,
        name: &'static str,
        print: &'static str,
        cs: &'static str,
        ci: &'static str,
        value: T,
    ) {
        debug_assert!(!self.defs.prefixes.contains_key(cs));
        let pd = PrefixDescription {
            name,
            print,
            cs,
            ci,
            value: value.clone(),
        };
        self.defs.prefixes.insert(cs, pd);
        let key = self.get_key(cs, ci);
        debug_assert!(!self.system.prefixes.contains_key(key));
        let pd = PrefixDescription {
            name,
            print,
            cs,
            ci,
            value,
        };
        self.system.prefixes.insert(key, pd);
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    /// insert unit from raw parts
    fn insert_r(
        &mut self,
        name: &'static str,
        print: &'static str,
        cs: &'static str,
        ci: &'static str,
        magnitude: T,
        dimension: Dimension,
        metric: bool,
        converter: Option<Box<dyn Converter<T>>>,
    ) {
        let quantity = Quantity::new(magnitude, dimension);
        // the copy used for definitions never needs converters,
        // since special units are never used in definitions
        debug_assert!(!self.defs.units.contains_key(cs));
        let ud = UnitDescription {
            name,
            print,
            cs,
            ci,
            quantity: quantity.clone(),
            metric,
            converter: None,
        };
        self.defs.units.insert(cs, ud);
        let key = self.get_key(cs, ci);
        if self.system.units.contains_key(key) {
            // several units may share the same case-insensitive code (e.g. l and L);
            // they are then equivalent, and only the first one is kept
            debug_assert!(!self.system.case_sensitive);
            return;
        }
        let ud = UnitDescription {
            name,
            print,
            cs,
            ci,
            quantity,
            metric,
            converter,
        };
        self.system.units.insert(key, ud);
    }

    #[inline]
    /// insert base unit (magnitude = 1)
    fn insert_b(
        &mut self,
        name: &'static str,
        print: &'static str,
        cs: &'static str,
        ci: &'static str,
        dimension: Dimension,
    ) {
        let one = self.one.clone();
        self.insert_r(name, print, cs, ci, one, dimension, true, None)
    }

    #[inline]
    /// insert unit with a magnitude of 1000
    fn insert_k(
        &mut self,
        name: &'static str,
        print: &'static str,
        cs: &'static str,
        ci: &'static str,
        dimension: Dimension,
    ) {
        let kilo = self.kilo.clone();
        self.insert_r(name, print, cs, ci, kilo, dimension, true, None)
    }

    #[inline]
    /// insert unit with a magnitude of 1/1000
    fn insert_m(
        &mut self,
        name: &'static str,
        print: &'static str,
        cs: &'static str,
        ci: &'static str,
        dimension: Dimension,
    ) {
        let milli = self.milli.clone();
        self.insert_r(name, print, cs, ci, milli, dimension, true, None)
    }

    #[inline]
    // insert unit with a custom magnitude
    fn insert_c(
        &mut self,
        name: &'static str,
        print: &'static str,
        cs: &'static str,
        ci: &'static str,
        magnitude: T,
        dimension: Dimension,
    ) {
        self.insert_r(name, print, cs, ci, magnitude, dimension, true, None)
    }

    #[inline]
    // insert dimension-less unit
    fn insert_l(
        &mut self,
        name: &'static str,
        print: &'static str,
        cs: &'static str,
        ci: &'static str,
        magnitude: T,
        metric: bool,
    ) {
        self.insert_r(
            name,
            print,
            cs,
            ci,
            magnitude,
            Dimension::less(),
            metric,
            None,
        )
    }

    /// insert arbitrary unit (see <http://unitsofmeasure.org/ucum.html#section-Arbitrary-Units>)
    fn insert_a(
        &mut self,
        name: &'static str,
        print: &'static str,
        cs: &'static str,
        ci: &'static str,
        metric: bool,
    ) {
        let one = self.one.clone();
        self.insert_r(
            name,
            print,
            cs,
            ci,
            one,
            Dimension::arbitrary(cs),
            metric,
            None,
        )
    }

    /// insert special unit, defined by a function and a base quantity (`value` times `unit`)
    #[allow(clippy::too_many_arguments)]
    fn insert_f(
        &mut self,
        name: &'static str,
        print: &'static str,
        cs: &'static str,
        ci: &'static str,
        metric: bool,
        function: Function,
        value: &str,
        unit: &str,
    ) {
        let base = self.define(value, unit);
        let magnitude = base.magnitude();
        self.insert_r(
            name,
            print,
            cs,
            ci,
            magnitude,
            base.dimension(),
            metric,
            Some(Box::new(function)),
        )
    }

    /// insert unit defined as `value` times `unit`,
    /// where `unit` is a UCUM term using previously defined units
    #[allow(clippy::too_many_arguments)]
    fn insert_d(
        &mut self,
        name: &'static str,
        print: &'static str,
        cs: &'static str,
        ci: &'static str,
        metric: bool,
        value: &str,
        unit: &str,
    ) {
        let quantity = self.define(value, unit);
        let magnitude = quantity.magnitude();
        self.insert_r(
            name,
            print,
            cs,
            ci,
            magnitude,
            quantity.dimension(),
            metric,
            None,
        )
    }

    /// compute the quantity `value` times `unit`,
    /// where `unit` is a UCUM term using previously defined units
    fn define(&self, value: &str, unit: &str) -> Quantity<T> {
        let quantity = self
            .defs
            .parser(unit.as_bytes())
            .parse_unit()
            .unwrap_or_else(|e| panic!("invalid UCUM definition {:?}: {}", unit, e));
        let value: T = conv(value);
        Quantity::new(value * quantity.magnitude(), quantity.dimension())
    }

    #[inline]
    fn inv(&self, s: &str) -> T {
        self.one.clone() / conv(s)
    }
}

impl<T> UnitSystem<T> {
    // public methods

    /// Whether this unit system uses case-sensitive (`c/s`) codes (`true`)
    /// or case-insensitive (`c/i`) codes (`false`).
    #[must_use]
    pub fn is_case_sensitive(&self) -> bool {
        self.case_sensitive
    }

    /// Parse a quantity, i.e. an optional value followed by a unit term, e.g. `"35.5 km/h"`.
    ///
    /// A unit without a value means 1 of that unit; a value without a unit is dimensionless.
    /// For a structured `(value, unit)` pair (especially with special units such as `Cel`),
    /// prefer [`UnitSystem::make_quantity`].
    ///
    /// # Errors
    /// Returns an error if `txt` is not a valid UCUM quantity or unit expression.
    pub fn parse(&self, txt: &str) -> UcumResult<Quantity<T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        self.parse_bytes(txt.as_bytes())
    }

    /// Parse a quantity from bytes; see [`parse`](UnitSystem::parse).
    ///
    /// # Errors
    /// Returns an error if `txt` is not a valid UCUM quantity or unit expression.
    pub fn parse_bytes(&self, txt: &[u8]) -> UcumResult<Quantity<T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        self.parser(txt).parse_value()
    }

    /// Construct a [`Quantity`] from a numeric `value` and a UCUM `unit` string.
    ///
    /// Special units (such as `Cel`, `[degF]`, or `[pH]`) are handled correctly,
    /// unlike `value * system.parse(unit)?`.
    ///
    /// ```
    /// use ucum::prelude::*;
    ///
    /// let system = UnitSystem::<f64>::default();
    /// let q = system.make_quantity(37.0, "Cel")?;
    /// assert!((system.convert(&q, "[degF]")? - 98.6).abs() < 1e-9);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Returns an error if `unit` is not a valid UCUM unit expression
    /// (for example, if it starts with a leading numeric value, is empty,
    /// contains an unrecognized unit, or combines a special unit with another unit),
    /// or if the magnitude is outside the domain of a special unit.
    pub fn make_quantity(&self, value: T, unit: &str) -> UcumResult<Quantity<T>>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        let txt = unit.as_bytes();
        let ast = self.parser(txt).parse_to_ast()?;
        ast.make_quantity_in(value, self, txt)
    }

    /// Validate a UCUM `unit` expression without constructing a [`Quantity`],
    /// returning its [`Dimension`] if valid.
    ///
    /// Special units (such as `Cel` or `[pH]`) are valid when they stand alone,
    /// possibly prefixed, annotated or parenthesized. Combining them with anything else,
    /// even a number (`4.Cel`), or giving them an explicit exponent is invalid.
    ///
    /// ```
    /// use ucum::dimension::Dimension;
    /// use ucum::prelude::*;
    ///
    /// let system = UnitSystem::<f64>::default();
    /// assert_eq!(system.validate_unit("Cel")?, Dimension::kelvin());
    /// assert!(system.validate_unit("Cel/s").is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Returns an error if `unit` is not a valid UCUM unit expression.
    pub fn validate_unit(&self, unit: &str) -> UcumResult<Dimension>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        let txt = unit.as_bytes();
        let ast = self.parser(txt).parse_to_ast()?;
        Ok(ast.resolve(self, txt)?.dimension())
    }

    /// Build a [`Parser`] for `txt` using this system.
    #[must_use]
    pub fn parser<'s, 't>(&'s self, txt: &'t [u8]) -> Parser<'s, 't, T> {
        Parser::new(self, txt)
    }

    /// Express `quantity` in the given `unit`, returning the corresponding magnitude.
    ///
    /// Special units (such as `Cel`) are supported when they stand alone in `unit`,
    /// possibly prefixed, annotated or parenthesized.
    ///
    /// ```
    /// use ucum::prelude::*;
    ///
    /// let system = UnitSystem::<f64>::default();
    /// let q = system.parse("36 km/h")?;
    /// assert_eq!(system.convert(&q, "m/s")?, 10.0);
    /// let t = system.parse("300 K")?;
    /// assert!((system.convert(&t, "Cel")? - 26.85).abs() < 1e-9);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Returns an error if `unit` is not a valid UCUM unit expression,
    /// if its dimension is incompatible with that of `quantity`,
    /// or if the magnitude is outside the domain of the target special unit
    /// (e.g. converting `0 mol/L` to `[pH]`, whose logarithm is undefined).
    pub fn convert(&self, quantity: &Quantity<T>, unit: &str) -> UcumResult<T>
    where
        T: Clone + Div<T, Output = T> + From<i8> + FromStr + Mul<T, Output = T> + MulAssign,
        <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
    {
        let txt = unit.as_bytes();
        let ast = self.parser(txt).parse_to_ast()?;
        let resolved = ast.resolve(self, txt)?;
        if resolved.dimension() != quantity.dimension() {
            // A leading solidus (`/s`) is parsed as `1/s`, with a synthetic factor `1` that
            // does not occur in the input, so point at the solidus itself instead.
            let term = txt.trim_ascii_start();
            let fragment = if term.starts_with(b"/") {
                &term[..1]
            } else {
                ast::ast_fragment(&ast)
            };
            return Err(ast::located_error("incompatible dimensions", fragment, txt));
        }
        match resolved {
            ResolvedUnit::Ratio(q) => Ok(quantity.magnitude() / q.magnitude()),
            ResolvedUnit::Special(special) => special
                .description
                .try_from_standard(quantity.magnitude())
                .map(|value| value / special.scale)
                .map_err(|e| ast::located_error(e.message(), special.label, txt)),
        }
    }

    /// Iterate over all `(code, description)` unit entries registered in this system.
    pub fn units(&self) -> impl Iterator<Item = (&'static str, &UnitDescription<T>)> {
        self.units.iter().map(|(&k, v)| (k, v))
    }

    /// Iterate over all `(code, description)` prefix entries registered in this system.
    pub fn prefixes(&self) -> impl Iterator<Item = (&'static str, &PrefixDescription<T>)> {
        self.prefixes.iter().map(|(&k, v)| (k, v))
    }

    /// Get the description of a unit (without prefix) by its code,
    /// or `None` if no such unit exists in this system.
    #[must_use]
    pub fn get_unit(&self, unit: &str) -> Option<&UnitDescription<T>> {
        if self.case_sensitive {
            self.units.get(unit)
        } else {
            let ci_label = unit.to_ascii_uppercase();
            self.units.get(&ci_label[..])
        }
    }

    /// Get the description of a prefix by its code,
    /// or `None` if no such prefix exists in this system.
    #[must_use]
    pub fn get_prefix(&self, prefix: &str) -> Option<&PrefixDescription<T>> {
        if self.case_sensitive {
            self.prefixes.get(prefix)
        } else {
            let ci_label = prefix.to_ascii_uppercase();
            self.prefixes.get(&ci_label[..])
        }
    }

    /// Look up a possibly prefixed unit symbol (e.g. `km`), and return the descriptions
    /// of its prefix (if any) and of its unit, or `None` if it is not recognized.
    #[must_use]
    pub fn get_descriptions(
        &self,
        prefixed_unit: &str,
    ) -> Option<(Option<&PrefixDescription<T>>, &UnitDescription<T>)> {
        if prefixed_unit.is_empty() {
            return None;
        }
        let buffer;
        let label = if self.case_sensitive {
            prefixed_unit
        } else {
            buffer = prefixed_unit.to_ascii_uppercase();
            &buffer
        };
        if let Some(ud) = self.units.get(label) {
            return Some((None, ud));
        }
        // the first character may span several bytes (e.g. "μ")
        let first_len = label.chars().next().map_or(0, char::len_utf8);
        let bounds = (
            std::ops::Bound::Included(&label[..first_len]),
            std::ops::Bound::Excluded(label),
        );
        for (prefix, pd) in self.prefixes.range::<str, _>(bounds).rev() {
            if let Some(unit) = label.strip_prefix(prefix)
                && let Some(ud) = self.units.get(unit)
                && ud.metric
            {
                return Some((Some(pd), ud));
            }
        }
        None
    }

    // private methods

    fn new() -> Self {
        UnitSystem {
            units: HashMap::with_capacity(312), // the # of UCUM units
            prefixes: BTreeMap::new(),
            case_sensitive: true,
        }
    }
}

impl<T> Default for UnitSystem<T>
where
    T: Add<T, Output = T> + Div<T, Output = T> + Mul<T, Output = T> + Sub<T, Output = T>,
    T: Clone + From<i8> + FromStr + MulAssign + Real + PartialOrd + 'static,
    <T as FromStr>::Err: std::error::Error + Send + Sync + 'static,
{
    fn default() -> Self {
        UnitSystemFactory::default().build()
    }
}

/// Access a unit description by its code
/// (case-sensitive or case-insensitive depending on the system).
///
/// # Panics
/// Panics if no unit has this code.
/// See [`UnitSystem::get_unit`]
/// for a non-panicking alternative.
impl<'a, T> std::ops::Index<&'a str> for UnitSystem<T> {
    type Output = UnitDescription<T>;
    fn index(&self, idx: &'a str) -> &UnitDescription<T> {
        self.get_unit(idx)
            .unwrap_or_else(|| panic!("unknown unit: {:?}", idx))
    }
}

/// The description of a unit in a [`UnitSystem`].
#[derive(Debug)]
pub struct UnitDescription<T> {
    name: &'static str,
    print: &'static str,
    cs: &'static str,
    ci: &'static str,
    quantity: Quantity<T>,
    metric: bool,
    converter: Option<Box<dyn Converter<T>>>,
}

impl<T> UnitDescription<T> {
    /// The full name of this unit, e.g. `"meter"`.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The print symbol of this unit, e.g. `"°C"`.
    #[must_use]
    pub fn print(&self) -> &'static str {
        self.print
    }

    /// The case-sensitive code of this unit, e.g. `"Cel"`.
    #[must_use]
    pub fn cs(&self) -> &'static str {
        self.cs
    }

    /// The case-insensitive code of this unit, e.g. `"CEL"`.
    #[must_use]
    pub fn ci(&self) -> &'static str {
        self.ci
    }

    /// Whether this unit is metric, i.e. accepts prefixes.
    #[must_use]
    pub fn metric(&self) -> bool {
        self.metric
    }

    /// The [`Dimension`] of this unit.
    #[must_use]
    pub fn dimension(&self) -> Dimension {
        self.quantity.dimension()
    }

    /// Whether this is a special unit on a non-ratio scale (e.g. `Cel`),
    /// i.e. a unit whose conversion is not a simple multiplication.
    ///
    /// See <http://unitsofmeasure.org/ucum.html#section-Special-Units-on-non-ratio-Scales>
    #[must_use]
    pub fn is_special(&self) -> bool {
        self.converter.is_some()
    }

    /// Convert a magnitude expressed in standard units
    /// into a magnitude expressed in this unit
    /// (the inverse of [`UnitDescription::make_quantity`]).
    /// Use [`Self::try_from_standard`] to check the domain of a special unit.
    #[must_use]
    pub fn from_standard(&self, standard: T) -> T
    where
        T: Clone + Div<T, Output = T>,
    {
        let value = standard / self.quantity.magnitude();
        match &self.converter {
            Some(converter) => converter.from_standard(value),
            None => value,
        }
    }

    /// Express a standard magnitude in this unit, checking the conversion domain.
    ///
    /// This is the checked version of [`UnitDescription::from_standard`]: for a special
    /// unit, it rejects magnitudes for which the inverse conversion is undefined.
    /// For a unit on a ratio scale, it never fails.
    ///
    /// ```
    /// use ucum::prelude::*;
    ///
    /// let system = UnitSystem::<f64>::default();
    /// // 1 B (bel) is a power ratio of 10 (base: the dimensionless unit 1)
    /// assert!((system["B"].try_from_standard(10.0)? - 1.0).abs() < 1e-12);
    /// // the logarithm of 0 is undefined
    /// assert!(system["B"].try_from_standard(0.0).is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Returns an error for a magnitude outside the special scale’s domain or range.
    pub fn try_from_standard(&self, standard: T) -> UcumResult<T>
    where
        T: Clone + Div<T, Output = T>,
    {
        let value = standard / self.quantity.magnitude();
        match &self.converter {
            Some(converter) => converter
                .checked_from_standard(value)
                .ok_or_else(|| "value outside special unit domain or range".into()),
            None => Ok(value),
        }
    }

    /// Construct a quantity, checking the domain of the special scale.
    ///
    /// This is the checked version of [`UnitDescription::make_quantity`]: for a special
    /// unit, it rejects magnitudes for which the conversion is undefined, or whose result
    /// is not finite. For a unit on a ratio scale, it never fails.
    ///
    /// ```
    /// use ucum::prelude::*;
    ///
    /// let system = UnitSystem::<f64>::default();
    /// let sqrt_unit = &system["[m/s2/Hz^(1/2)]"];
    /// assert!(sqrt_unit.try_make_quantity(2.0).is_ok());
    /// // a square-root scale has no negative values
    /// assert!(sqrt_unit.try_make_quantity(-2.0).is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Returns an error for a magnitude outside the special scale’s domain or range.
    pub fn try_make_quantity(&self, magnitude: T) -> UcumResult<Quantity<T>>
    where
        T: Clone + Mul<T, Output = T>,
    {
        let magnitude = match &self.converter {
            Some(converter) => converter
                .checked_to_standard(magnitude)
                .ok_or("value outside special unit domain or range")?,
            None => magnitude,
        };
        Ok(Quantity::new(
            self.quantity.magnitude() * magnitude,
            self.dimension(),
        ))
    }

    pub(crate) fn quantity(&self) -> Quantity<T>
    where
        T: Clone,
    {
        self.quantity.clone()
    }

    /// The quantity corresponding to `magnitude` expressed in this unit.
    ///
    /// For special units (e.g. `Cel`), the unit's conversion function is applied.
    /// Use [`Self::try_make_quantity`] to check its domain.
    #[must_use]
    pub fn make_quantity(&self, magnitude: T) -> Quantity<T>
    where
        T: Clone + Mul<T, Output = T>,
    {
        let factor = self.quantity.magnitude();
        let magnitude = match &self.converter {
            Some(converter) => converter.to_standard(magnitude),
            None => magnitude,
        };
        Quantity::new(factor * magnitude, self.quantity.dimension())
    }
}

/// The description of a prefix in a [`UnitSystem`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrefixDescription<T> {
    name: &'static str,
    print: &'static str,
    cs: &'static str,
    ci: &'static str,
    value: T,
}

impl<T> PrefixDescription<T> {
    /// The full name of this prefix, e.g. `"kilo"`.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The print symbol of this prefix, e.g. `"μ"`.
    #[must_use]
    pub fn print(&self) -> &'static str {
        self.print
    }

    /// The case-sensitive code of this prefix, e.g. `"u"`.
    #[must_use]
    pub fn cs(&self) -> &'static str {
        self.cs
    }

    /// The case-insensitive code of this prefix, e.g. `"U"`.
    #[must_use]
    pub fn ci(&self) -> &'static str {
        self.ci
    }

    /// The multiplicative value of this prefix, e.g. 1000 for kilo.
    #[must_use]
    pub fn value(&self) -> T
    where
        T: Clone,
    {
        self.value.clone()
    }

    /// A reference to the multiplicative value of this prefix.
    #[must_use]
    pub fn borrow_value(&self) -> &T {
        &self.value
    }
}

#[inline]
/// Utility function to simplify conversions from &str
fn conv<T>(txt: &str) -> T
where
    T: FromStr,
    T::Err: std::fmt::Debug,
{
    txt.parse().unwrap()
}

//

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test_case("[m_e]", "electron mass")]
    #[test_case("[m_p]", "proton mass")]
    #[test_case("[h]", "Planck constant")]
    #[test_case("atm", "standard atmosphere")]
    #[test_case("Lmb", "Lambert")]
    #[test_case("gon", "gon, grade")]
    fn unit_names(unit: &str, name: &str) {
        let system = UnitSystemFactory::<f64>::new().build();
        assert_eq!(system.units[unit].name(), name);
    }

    #[test_case("f", "femto")]
    #[test_case("a", "atto")]
    fn prefix_names(prefix: &str, name: &str) {
        let system = UnitSystemFactory::<f64>::new().build();
        assert_eq!(system.prefixes[prefix].name(), name);
    }

    #[test]
    fn get_unit_and_prefix() {
        let system = UnitSystemFactory::<f64>::new().build();
        assert_eq!(system.get_unit("m").unwrap().name(), "meter");
        assert!(system.get_unit("xyz").is_none());
        assert_eq!(system.get_prefix("k").unwrap().name(), "kilo");
        assert!(system.get_prefix("xyz").is_none());
    }

    #[test]
    #[should_panic]
    fn index_unknown_unit_panics() {
        let system = UnitSystemFactory::<f64>::new().build();
        let _ = &system["xyz"];
    }

    #[test]
    fn test_ten_star() {
        let system = UnitSystemFactory::<f64>::new().build();
        let q = system.units["10*"].make_quantity(1.0);
        assert_eq!(q.magnitude(), 10.0);
        assert_eq!(q.dimension(), Dimension::less());
    }

    #[test]
    fn test_ten_caret() {
        let system = UnitSystemFactory::<f64>::new().build();
        let q = system.units["10^"].make_quantity(1.0);
        assert_eq!(q.magnitude(), 10.0);
        assert_eq!(q.dimension(), Dimension::less());
    }

    #[test]
    fn test_percent() {
        let system = UnitSystemFactory::<f64>::new().build();
        let q = system.units["%"].make_quantity(1.0);
        assert_eq_err!(q.magnitude(), 0.01);
        assert_eq!(q.dimension(), Dimension::less());
    }

    #[test]
    fn test_ppth() {
        let system = UnitSystemFactory::<f64>::new().build();
        let q = system.units["[ppth]"].make_quantity(1.0);
        assert_eq_err!(q.magnitude(), 0.001);
        assert_eq!(q.dimension(), Dimension::less());
    }

    #[test]
    fn test_ppm() {
        let system = UnitSystemFactory::<f64>::new().build();
        let q = system.units["[ppm]"].make_quantity(1.0);
        assert_eq_err!(q.magnitude(), 1e-6);
        assert_eq!(q.dimension(), Dimension::less());
    }

    #[test]
    fn test_ppb() {
        let system = UnitSystemFactory::<f64>::new().build();
        let q = system.units["[ppb]"].make_quantity(1.0);
        assert_eq_err!(q.magnitude(), 1e-9);
        assert_eq!(q.dimension(), Dimension::less());
    }

    #[test]
    fn test_pptr() {
        let system = UnitSystemFactory::<f64>::new().build();
        let q = system.units["[pptr]"].make_quantity(1.0);
        assert_eq_err!(q.magnitude(), 1e-12);
        assert_eq!(q.dimension(), Dimension::less());
    }

    #[test]
    fn test_mole() {
        let system = UnitSystemFactory::<f64>::new().build();
        let q = system.units["mol"].make_quantity(1.0);
        assert_eq_err!(q.magnitude(), 6.02214076e23);
        assert_eq!(q.dimension(), Dimension::less());
    }

    #[allow(clippy::identity_op)]
    #[test]
    fn test_si_raw() {
        let system = UnitSystemFactory::<f64>::new().build();

        let sr = system.units["sr"].make_quantity(1.0);
        assert_eq!(1 * sr, (1 * RAD) * (1 * RAD));
        assert_ne!(2 * sr, (1 * RAD) * (1 * RAD));
        assert_ne!(1 * sr, 1 * RAD);
        assert_ne!(1 * sr, 1 * M);

        let hz = system.units["Hz"].make_quantity(1.0);
        assert_eq!(1 * hz, 1 * S.inverted());
        assert_ne!(2 * hz, 1 * S.inverted());
        assert_ne!(1 * hz, 1 * S);
        assert_ne!(1 * hz, 1 * M);

        let kg = 1000 * G;
        let n = system.units["N"].make_quantity(1.0);
        assert_eq!(1 * n, 1 * kg * M / (S * S));
        assert_ne!(2 * n, 1 * kg * M / (S * S));
        assert_ne!(1 * n, 1 * kg * M / S);

        let pal = system.units["Pa"].make_quantity(1.0);
        assert_eq!(1 * pal, 1 * n / (M * M));
        assert_ne!(2 * pal, 1 * n / (M * M));
        assert_ne!(1 * pal, 1 * n / M);

        let j = system.units["J"].make_quantity(1.0);
        assert_eq!(1 * j, 1 * n * M);
        assert_ne!(2 * j, 1 * n * M);
        assert_ne!(1 * j, 1 * n * M * M);

        let w = system.units["W"].make_quantity(1.0);
        assert_eq!(1 * w, 1 * j / S);
        assert_ne!(2 * w, 1 * j / S);
        assert_ne!(1 * w, 1 * j * S);

        let a = system.units["A"].make_quantity(1.0);
        assert_eq!(1 * a, 1 * C / S);
        assert_ne!(2 * a, 1 * C / S);
        assert_ne!(1 * a, 1 * C * S);

        let v = system.units["V"].make_quantity(1.0);
        assert_eq!(1 * v, 1 * j / C);
        assert_ne!(2 * v, 1 * j / C);
        assert_ne!(1 * v, 1 * j * C);

        let ohm = system.units["Ohm"].make_quantity(1.0);
        assert_eq!(1 * ohm, 1 * v / a);
        assert_ne!(2 * ohm, 1 * v / a);
        assert_ne!(1 * ohm, 1 * v * a);

        let sie = system.units["S"].make_quantity(1.0);
        assert_eq!(1 * sie, 1 * ohm.inverted());
        assert_ne!(2 * sie, 1 * ohm.inverted());
        assert_ne!(1 * sie, 1 * ohm);

        let wb = system.units["Wb"].make_quantity(1.0);
        assert_eq!(1 * wb, 1 * v * S);
        assert_ne!(2 * wb, 1 * v * S);
        assert_ne!(1 * wb, 1 * v * S * CD);

        let zero_cel = system.units["Cel"].make_quantity(0.0);
        assert_eq!(zero_cel.dimension(), K);
        assert_eq_err!(zero_cel.magnitude(), (273.15 * K).magnitude());

        let t = system.units["T"].make_quantity(1.0);
        assert_eq!(1 * t, 1 * wb / (M * M));
        assert_ne!(2 * t, 1 * wb / (M * M));
        assert_ne!(1 * t, 1 * wb / M);

        let h = system.units["H"].make_quantity(1.0);
        assert_eq!(1 * h, 1 * wb / a);
        assert_ne!(2 * h, 1 * wb / a);
        assert_ne!(1 * h, 1 * wb / (a * a));

        let lm = system.units["lm"].make_quantity(1.0);
        assert_eq!(1 * lm, 1 * CD * sr);
        assert_ne!(2 * lm, 1 * CD * sr);
        assert_ne!(1 * lm, 1 * CD / sr);

        let lx = system.units["lx"].make_quantity(1.0);
        assert_eq!(1 * lx, 1 * lm / (M * M));
        assert_ne!(2 * lx, 1 * lm / (M * M));
        assert_ne!(1 * lx, 1 * lm / M);

        let bq = system.units["Bq"].make_quantity(1.0);
        assert_eq!(1 * bq, 1 * S.inverted());
        assert_ne!(2 * bq, 1 * S.inverted());
        assert_ne!(1 * bq, 1 * S);

        let gy = system.units["Gy"].make_quantity(1.0);
        assert_eq!(1 * gy, 1 * j / kg);
        assert_ne!(2 * gy, 1 * j / kg);
        assert_ne!(1 * gy, 1 * j / M);

        let sv = system.units["Sv"].make_quantity(1.0);
        assert_eq!(1 * sv, 1 * j / kg);
        assert_ne!(2 * sv, 1 * j / kg);
        assert_ne!(1 * sv, 1 * j / M);
    }

    // Table 4: SI units
    // http://unitsofmeasure.org/ucum.html#si
    #[test_case("mol", "6.02214076 10*23")]
    #[test_case("sr", "1 rad2")]
    #[test_case("Hz", "1 s-1")]
    #[test_case("N", "1 kg.m/s2")]
    #[test_case("Pa", "1 N/m2")]
    #[test_case("J", "1 N.m")]
    #[test_case("W", "1 J/s")]
    #[test_case("A", "1 C/s")]
    #[test_case("V", "1 J/C")]
    #[test_case("F", "1 C/V")]
    #[test_case("Ohm", "1 V/A")]
    #[test_case("S", "1 Ohm-1")]
    #[test_case("Wb", "1 V.s")]
    #[test_case("0 Cel", "273.15 K")]
    #[test_case("1 Cel", "274.15 K")]
    #[test_case("100 Cel", "373.15 K")]
    #[test_case("T", "1 Wb/m2")]
    #[test_case("H", "1 Wb/A")]
    #[test_case("lm", "1 cd.sr")]
    #[test_case("lx", "1 lm/m2")]
    #[test_case("Bq", "1 s-1")]
    #[test_case("Gy", "1 J/kg")]
    #[test_case("Sv", "1 J/kg")]
    // Table 5: Other units from ISO 1000, ISO 2955, and some from ANSI X3.50
    // http://unitsofmeasure.org/ucum.html#iso1000
    #[test_case("gon", "0.9 deg")]
    #[test_case("deg", "2 [pi].rad/360")]
    #[test_case("'", "1 deg/60")]
    #[test_case("''", "1 '/60")]
    #[test_case("l", "1 dm3")]
    #[test_case("L", "1 l")]
    #[test_case("ar", "100 m2")]
    #[test_case("min", "60 s")]
    #[test_case("h", "60 min")]
    #[test_case("d", "24 h")]
    #[test_case("a_t", "365.24219 d")]
    #[test_case("a_j", "365.25 d")]
    #[test_case("a_g", "365.2425 d")]
    #[test_case("a", "1 a_j")]
    #[test_case("wk", "7 d")]
    #[test_case("mo_s", "29.53059 d")]
    #[test_case("mo_j", "1 a_j/12")]
    #[test_case("mo_g", "1 a_g/12")]
    #[test_case("mo", "1 mo_j")]
    #[test_case("t", "1e3 kg")]
    #[test_case("bar", "1e5 Pa")]
    #[test_case("u", "1.66053906660e-24 g")]
    #[test_case("eV", "1 [e].V")]
    #[test_case("AU", "149597.870691 Mm")]
    #[test_case("pc", "3.085678e16 m")]
    // Table 6: Natural units
    // https://ucum.org/ucum.html#const
    #[test_case("[c]", "299792458 m/s")]
    #[test_case("[h]", "6.62607015 10*-34.J.s")]
    #[test_case("[k]", "1.380649 10*-23.J/K")]
    #[test_case("[eps_0]", "8.854187817 10*-12.F/m")]
    #[test_case("[mu_0]", "4.[pi].10*-7.N/A2")]
    #[test_case("[e]", "1.602176634 10*-19.C")]
    #[test_case("[m_e]", "9.1093837139 10*-28.g")]
    #[test_case("[m_p]", "1.67262192595 10*-24.g")]
    #[test_case("[G]", "6.67430 10*-11.m3.kg-1.s-2")]
    #[test_case("[g]", "9.80665 m/s2")]
    #[test_case("atm", "101325 Pa")]
    #[test_case("[ly]", "1 [c].a_j")]
    #[test_case("gf", "1 g.[g]")]
    #[test_case("[lbf_av]", "453.59237 gf")]
    // Table 7: CGS units
    // https://ucum.org/ucum.html#cgs
    #[test_case("Ky", "1 cm-1")]
    #[test_case("Gal", "1 cm/s2")]
    #[test_case("dyn", "1 g.cm/s2")]
    #[test_case("erg", "1 dyn.cm")]
    #[test_case("P", "1 dyn.s/cm2")]
    #[test_case("Bi", "10 A")]
    #[test_case("St", "1 cm2/s")]
    #[test_case("Mx", "1 10*-8.Wb")]
    #[test_case("G", "1 10*-4.T")]
    #[test_case("Oe", "250 /[pi].A/m")]
    #[test_case("Gb", "1 Oe.cm")]
    #[test_case("sb", "1 cd/cm2")]
    #[test_case("Lmb", "1 cd/cm2/[pi]")]
    #[test_case("ph", "1 10*-4.lx")]
    #[test_case("Ci", "3.7 10*10.Bq")]
    #[test_case("R", "2.58 10*-4.C/kg")]
    #[test_case("RAD", "100 erg/g")]
    #[test_case("REM", "1 RAD")]
    #[test_case("[in_i]", "2.54 cm")]
    #[test_case("[ft_i]", "0.3048 m")]
    #[test_case("[yd_i]", "0.9144 m")]
    #[test_case("[mi_i]", "1609.344 m")]
    #[test_case("[fth_i]", "1.8288 m")]
    #[test_case("[nmi_i]", "1852 m")]
    #[test_case("[kn_i]", "0.514444444 m/s")]
    #[test_case("[sin_i]", "6.4516 cm2")]
    #[test_case("[sft_i]", "0.09290304 m2")]
    #[test_case("[syd_i]", "0.83612736 m2")]
    #[test_case("[cin_i]", "16.387064 cm3")]
    #[test_case("[cft_i]", "28.316846592 L")]
    #[test_case("[cyd_i]", "0.764554857984 m3")]
    #[test_case("[bf_i]", "2.359737216 L")]
    #[test_case("[cr_i]", "3.624556363776 m3")]
    #[test_case("[mil_i]", "25.4 um")]
    #[test_case("[cml_i]", "5.0670748e-10 m2")]
    #[test_case("[hd_i]", "10.16 cm")]
    #[test_case("[ft_us]", "0.3048006096 m")]
    #[test_case("[yd_us]", "0.9144018288 m")]
    #[test_case("[in_us]", "2.54000508 cm")]
    #[test_case("[rd_us]", "5.0292100584 m")]
    #[test_case("[ch_us]", "20.1168402337 m")]
    #[test_case("[lk_us]", "0.201168402337 m")]
    #[test_case("[rch_us]", "30.48006096 m")]
    #[test_case("[rlk_us]", "0.3048006096 m")]
    #[test_case("[fth_us]", "1.8288036576 m")]
    #[test_case("[fur_us]", "201.168402337 m")]
    #[test_case("[mi_us]", "1609.34721869 m")]
    #[test_case("[acr_us]", "4046.87260987 m2")]
    #[test_case("[srd_us]", "25.2929538117 m2")]
    #[test_case("[smi_us]", "2.58999847 km2")]
    #[test_case("[sct]", "2.58999847 km2")]
    #[test_case("[twp]", "93.2399449 km2")]
    #[test_case("[mil_us]", "25.4000508 um")]
    #[test_case("[in_br]", "2.539998 cm")]
    #[test_case("[ft_br]", "30.479976 cm")]
    #[test_case("[rd_br]", "5.02919604 m")]
    #[test_case("[ch_br]", "20.11678416 m")]
    #[test_case("[lk_br]", "0.2011678416 m")]
    #[test_case("[fth_br]", "1.82879856 m")]
    #[test_case("[pc_br]", "0.7619994 m")]
    #[test_case("[yd_br]", "0.91439928 m")]
    #[test_case("[mi_br]", "1609.3427328 m")]
    #[test_case("[nmi_br]", "1853.1825408 m")]
    #[test_case("[kn_br]", "0.514772928 m/s")]
    #[test_case("[acr_br]", "4046.85004940 m2")]
    #[test_case("[gal_us]", "3.785411784 L")]
    #[test_case("[bbl_us]", "158.987294928 L")]
    #[test_case("[qt_us]", "0.946352946 L")]
    #[test_case("[pt_us]", "0.473176473 L")]
    #[test_case("[gil_us]", "0.11829411825 L")]
    #[test_case("[foz_us]", "29.5735295625 mL")]
    #[test_case("[fdr_us]", "3.6966911953125 mL")]
    #[test_case("[min_us]", "0.061611519921875 mL")]
    #[test_case("[crd_us]", "3.624556363776 m3")]
    #[test_case("[bu_us]", "35.23907016688 L")]
    #[test_case("[gal_wi]", "4.40488377086 L")]
    #[test_case("[pk_us]", "8.80976754172 L")]
    #[test_case("[dqt_us]", "1.101220942715 L")]
    #[test_case("[dpt_us]", "0.5506104713575 L")]
    #[test_case("[tbs_us]", "14.78676478125 mL")]
    #[test_case("[tsp_us]", "4.92892159375 mL")]
    #[test_case("[cup_us]", "236.5882365 mL")]
    #[test_case("[foz_m]", "30 mL")]
    #[test_case("[cup_m]", "240 mL")]
    #[test_case("[tsp_m]", "5 mL")]
    #[test_case("[tbs_m]", "15 mL")]
    #[test_case("[gal_br]", "4.54609 L")]
    #[test_case("[pk_br]", "9.09218 L")]
    #[test_case("[bu_br]", "36.36872 L")]
    #[test_case("[qt_br]", "1.1365225 L")]
    #[test_case("[pt_br]", "0.56826125 L")]
    #[test_case("[gil_br]", "0.1420653125 L")]
    #[test_case("[foz_br]", "28.4130625 mL")]
    #[test_case("[fdr_br]", "3.5516328125 mL")]
    #[test_case("[min_br]", "0.0591938802083 mL")]
    #[test_case("[gr]", "64.79891 mg")]
    #[test_case("[lb_av]", "453.59237 g")]
    #[test_case("[oz_av]", "28.349523125 g")]
    #[test_case("[dr_av]", "1.7718451953125 g")]
    #[test_case("[scwt_av]", "45.359237 kg")]
    #[test_case("[lcwt_av]", "50.80234544 kg")]
    #[test_case("[ston_av]", "907.18474 kg")]
    #[test_case("[lton_av]", "1016.0469088 kg")]
    #[test_case("[stone_av]", "6.35029318 kg")]
    #[test_case("[lbf_av]", "1 [lb_av].[g]")]
    #[test_case("[pwt_tr]", "1.55517384 g")]
    #[test_case("[oz_tr]", "31.1034768 g")]
    #[test_case("[lb_tr]", "373.2417216 g")]
    #[test_case("[sc_ap]", "1.2959782 g")]
    #[test_case("[dr_ap]", "3.8879346 g")]
    #[test_case("[oz_ap]", "31.1034768 g")]
    #[test_case("[lb_ap]", "373.2417216 g")]
    #[test_case("[oz_m]", "28 g")]
    #[test_case("[lne]", "2.11666666667 mm")]
    #[test_case("[pnt]", "0.352777777778 mm")]
    #[test_case("[pca]", "4.23333333333 mm")]
    #[test_case("[pnt_pr]", "0.3514598 mm")]
    #[test_case("[pca_pr]", "4.2175176 mm")]
    #[test_case("[pied]", "32.48 cm")]
    #[test_case("[pouce]", "2.70666666667 cm")]
    #[test_case("[ligne]", "2.25555555556 mm")]
    #[test_case("[didot]", "0.375925925926 mm")]
    #[test_case("[cicero]", "4.51111111111 mm")]
    #[test_case("32 [degF]", "273.15 K")]
    #[test_case("212 [degF]", "373.15 K")]
    #[test_case("-40 [degF]", "233.15 K")]
    #[test_case("491.67 [degR]", "273.15 K")]
    #[test_case("80 [degRe]", "373.15 K")]
    #[test_case("0 [degRe]", "273.15 K")]
    #[test_case("cal_[15]", "4.1858 J")]
    #[test_case("cal_[20]", "4.1819 J")]
    #[test_case("cal_m", "4.19002 J")]
    #[test_case("cal_IT", "4.1868 J")]
    #[test_case("cal_th", "4.184 J")]
    #[test_case("cal", "4.184 J")]
    #[test_case("[Cal]", "4184 J")]
    #[test_case("[Btu_39]", "1059.67 J")]
    #[test_case("[Btu_59]", "1054.80 J")]
    #[test_case("[Btu_60]", "1054.68 J")]
    #[test_case("[Btu_m]", "1055.87 J")]
    #[test_case("[Btu_IT]", "1055.05585262 J")]
    #[test_case("[Btu_th]", "1054.35 J")]
    #[test_case("[Btu]", "1054.35 J")]
    #[test_case("[HP]", "745.69987158227 W")]
    #[test_case("tex", "1 mg/m")]
    #[test_case("[den]", "0.111111111 mg/m")]
    #[test_case("m[H2O]", "9.80665 kPa")]
    #[test_case("m[Hg]", "133.322 kPa")]
    #[test_case("mm[Hg]", "133.322 Pa")]
    #[test_case("[in_i'H2O]", "249.08891 Pa")]
    #[test_case("[in_i'Hg]", "3386.3788 Pa")]
    #[test_case("[PRU]", "133.322 Pa.s/mL")]
    #[test_case("[wood'U]", "7999.32 Pa.s/L")]
    #[test_case("[diop]", "1 /m")]
    #[test_case("100 [p'diop]", "0.785398163397 rad")]
    #[test_case("100 %[slope]", "45 deg")]
    #[test_case("[mesh_i]", "39.3700787402 /m")]
    #[test_case("[Ch]", "0.333333333333 mm")]
    #[test_case("[drp]", "0.05 mL")]
    #[test_case("[hnsf'U]", "1 1")]
    #[test_case("[MET]", "0.0583333333333 mL/s/kg")]
    #[test_case("3 [hp'_X]", "0.001 1")]
    #[test_case("2 [hp'_C]", "0.0001 1")]
    #[test_case("2 [hp'_M]", "0.000001 1")]
    #[test_case("1 [hp'_Q]", "0.00002 1")]
    #[test_case("eq", "1 mol")]
    #[test_case("osm", "1 mol")]
    #[test_case("7 [pH]", "1e-7 mol/l")]
    #[test_case("g%", "10 g/L")]
    #[test_case("[S]", "1e-13 s")]
    #[test_case("[HPF]", "1 1")]
    #[test_case("[LPF]", "100 1")]
    #[test_case("kat", "1 mol/s")]
    #[test_case("U", "16.6666666667 nkat")]
    #[test_case("[IU]", "1 [iU]")]
    #[test_case("m[IU]/mL", "1 [iU]/L")]
    #[test_case("1 Np", "2.718281828459 1")]
    #[test_case("2 B", "100 1")]
    #[test_case("20 dB", "100 1")]
    #[test_case("2 B[SPL]", "0.0002 Pa")]
    #[test_case("60 dB[SPL]", "0.02 Pa")]
    #[test_case("6 B[V]", "1000 V")]
    #[test_case("6 B[mV]", "1 V")]
    #[test_case("6 B[uV]", "1 mV")]
    #[test_case("6 B[10.nV]", "10 uV")]
    #[test_case("3 B[W]", "1000 W")]
    #[test_case("3 B[kW]", "1 MW")]
    #[test_case("st", "1 m3")]
    #[test_case("Ao", "1e-10 m")]
    #[test_case("b", "1e-28 m2")]
    #[test_case("att", "98066.5 Pa")]
    #[test_case("mho", "1 S")]
    #[test_case("[psi]", "6894.75729317 Pa")]
    #[test_case("circ", "6.28318530718 rad")]
    #[test_case("sph", "12.5663706144 sr")]
    #[test_case("[car_m]", "0.2 g")]
    #[test_case("[car_Au]", "0.0416666666667 1")]
    #[test_case("[smoot]", "1.7018 m")]
    #[test_case("2 [m/s2/Hz^(1/2)]", "4 m2/s3")]
    #[test_case("[NTU]", "1 1")]
    #[test_case("[FNU]", "1 1")]
    #[test_case("8 bit_s", "256 1")]
    #[test_case("bit", "1 1")]
    #[test_case("By", "8 bit")]
    #[test_case("Bd", "1 /s")]
    #[test_case("kBy", "8000 bit")]
    #[test_case("KiBy", "1024 By")]
    #[test_case("MiBy", "1048576 By")]
    #[test_case("Gibit", "1073741824 bit")]
    #[test_case("TiBy", "1099511627776 By")]
    fn correct_tables(txt1: &str, txt2: &str) {
        let system = UnitSystemFactory::<f64>::new().build();
        let unit = system.parse(txt1).unwrap();
        let exp = system.parse(txt2).unwrap();
        assert_eq_q!(unit, exp);
    }
}
