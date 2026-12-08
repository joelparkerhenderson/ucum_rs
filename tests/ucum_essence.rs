//! Conformance tests generated from ucum-essence.xml (version 2.2, 2024-06-17),
//! available at <https://github.com/ucum-org/ucum>.

use test_case::test_case;
use ucum::prelude::*;

/// Every UCUM unit: (case-sensitive code, case-insensitive code, isMetric)
const ALL_UNITS: &[(&str, &str, bool)] = &[
    ("m", "M", true),
    ("s", "S", true),
    ("g", "G", true),
    ("rad", "RAD", true),
    ("K", "K", true),
    ("C", "C", true),
    ("cd", "CD", true),
    ("10*", "10*", false),
    ("10^", "10^", false),
    ("[pi]", "[PI]", false),
    ("%", "%", false),
    ("[ppth]", "[PPTH]", false),
    ("[ppm]", "[PPM]", false),
    ("[ppb]", "[PPB]", false),
    ("[pptr]", "[PPTR]", false),
    ("mol", "MOL", true),
    ("sr", "SR", true),
    ("Hz", "HZ", true),
    ("N", "N", true),
    ("Pa", "PAL", true),
    ("J", "J", true),
    ("W", "W", true),
    ("A", "A", true),
    ("V", "V", true),
    ("F", "F", true),
    ("Ohm", "OHM", true),
    ("S", "SIE", true),
    ("Wb", "WB", true),
    ("Cel", "CEL", true),
    ("T", "T", true),
    ("H", "H", true),
    ("lm", "LM", true),
    ("lx", "LX", true),
    ("Bq", "BQ", true),
    ("Gy", "GY", true),
    ("Sv", "SV", true),
    ("gon", "GON", false),
    ("deg", "DEG", false),
    ("'", "'", false),
    ("''", "''", false),
    ("l", "L", true),
    ("L", "L", true),
    ("ar", "AR", true),
    ("min", "MIN", false),
    ("h", "HR", false),
    ("d", "D", false),
    ("a_t", "ANN_T", false),
    ("a_j", "ANN_J", false),
    ("a_g", "ANN_G", false),
    ("a", "ANN", false),
    ("wk", "WK", false),
    ("mo_s", "MO_S", false),
    ("mo_j", "MO_J", false),
    ("mo_g", "MO_G", false),
    ("mo", "MO", false),
    ("t", "TNE", true),
    ("bar", "BAR", true),
    ("u", "AMU", true),
    ("eV", "EV", true),
    ("AU", "ASU", false),
    ("pc", "PRS", true),
    ("[c]", "[C]", true),
    ("[h]", "[H]", true),
    ("[k]", "[K]", true),
    ("[eps_0]", "[EPS_0]", true),
    ("[mu_0]", "[MU_0]", true),
    ("[e]", "[E]", true),
    ("[m_e]", "[M_E]", true),
    ("[m_p]", "[M_P]", true),
    ("[G]", "[GC]", true),
    ("[g]", "[G]", true),
    ("atm", "ATM", false),
    ("[ly]", "[LY]", true),
    ("gf", "GF", true),
    ("[lbf_av]", "[LBF_AV]", false),
    ("Ky", "KY", true),
    ("Gal", "GL", true),
    ("dyn", "DYN", true),
    ("erg", "ERG", true),
    ("P", "P", true),
    ("Bi", "BI", true),
    ("St", "ST", true),
    ("Mx", "MX", true),
    ("G", "GS", true),
    ("Oe", "OE", true),
    ("Gb", "GB", true),
    ("sb", "SB", true),
    ("Lmb", "LMB", true),
    ("ph", "PHT", true),
    ("Ci", "CI", true),
    ("R", "ROE", true),
    ("RAD", "[RAD]", true),
    ("REM", "[REM]", true),
    ("[in_i]", "[IN_I]", false),
    ("[ft_i]", "[FT_I]", false),
    ("[yd_i]", "[YD_I]", false),
    ("[mi_i]", "[MI_I]", false),
    ("[fth_i]", "[FTH_I]", false),
    ("[nmi_i]", "[NMI_I]", false),
    ("[kn_i]", "[KN_I]", false),
    ("[sin_i]", "[SIN_I]", false),
    ("[sft_i]", "[SFT_I]", false),
    ("[syd_i]", "[SYD_I]", false),
    ("[cin_i]", "[CIN_I]", false),
    ("[cft_i]", "[CFT_I]", false),
    ("[cyd_i]", "[CYD_I]", false),
    ("[bf_i]", "[BF_I]", false),
    ("[cr_i]", "[CR_I]", false),
    ("[mil_i]", "[MIL_I]", false),
    ("[cml_i]", "[CML_I]", false),
    ("[hd_i]", "[HD_I]", false),
    ("[ft_us]", "[FT_US]", false),
    ("[yd_us]", "[YD_US]", false),
    ("[in_us]", "[IN_US]", false),
    ("[rd_us]", "[RD_US]", false),
    ("[ch_us]", "[CH_US]", false),
    ("[lk_us]", "[LK_US]", false),
    ("[rch_us]", "[RCH_US]", false),
    ("[rlk_us]", "[RLK_US]", false),
    ("[fth_us]", "[FTH_US]", false),
    ("[fur_us]", "[FUR_US]", false),
    ("[mi_us]", "[MI_US]", false),
    ("[acr_us]", "[ACR_US]", false),
    ("[srd_us]", "[SRD_US]", false),
    ("[smi_us]", "[SMI_US]", false),
    ("[sct]", "[SCT]", false),
    ("[twp]", "[TWP]", false),
    ("[mil_us]", "[MIL_US]", false),
    ("[in_br]", "[IN_BR]", false),
    ("[ft_br]", "[FT_BR]", false),
    ("[rd_br]", "[RD_BR]", false),
    ("[ch_br]", "[CH_BR]", false),
    ("[lk_br]", "[LK_BR]", false),
    ("[fth_br]", "[FTH_BR]", false),
    ("[pc_br]", "[PC_BR]", false),
    ("[yd_br]", "[YD_BR]", false),
    ("[mi_br]", "[MI_BR]", false),
    ("[nmi_br]", "[NMI_BR]", false),
    ("[kn_br]", "[KN_BR]", false),
    ("[acr_br]", "[ACR_BR]", false),
    ("[gal_us]", "[GAL_US]", false),
    ("[bbl_us]", "[BBL_US]", false),
    ("[qt_us]", "[QT_US]", false),
    ("[pt_us]", "[PT_US]", false),
    ("[gil_us]", "[GIL_US]", false),
    ("[foz_us]", "[FOZ_US]", false),
    ("[fdr_us]", "[FDR_US]", false),
    ("[min_us]", "[MIN_US]", false),
    ("[crd_us]", "[CRD_US]", false),
    ("[bu_us]", "[BU_US]", false),
    ("[gal_wi]", "[GAL_WI]", false),
    ("[pk_us]", "[PK_US]", false),
    ("[dqt_us]", "[DQT_US]", false),
    ("[dpt_us]", "[DPT_US]", false),
    ("[tbs_us]", "[TBS_US]", false),
    ("[tsp_us]", "[TSP_US]", false),
    ("[cup_us]", "[CUP_US]", false),
    ("[foz_m]", "[FOZ_M]", false),
    ("[cup_m]", "[CUP_M]", false),
    ("[tsp_m]", "[TSP_M]", false),
    ("[tbs_m]", "[TBS_M]", false),
    ("[gal_br]", "[GAL_BR]", false),
    ("[pk_br]", "[PK_BR]", false),
    ("[bu_br]", "[BU_BR]", false),
    ("[qt_br]", "[QT_BR]", false),
    ("[pt_br]", "[PT_BR]", false),
    ("[gil_br]", "[GIL_BR]", false),
    ("[foz_br]", "[FOZ_BR]", false),
    ("[fdr_br]", "[FDR_BR]", false),
    ("[min_br]", "[MIN_BR]", false),
    ("[gr]", "[GR]", false),
    ("[lb_av]", "[LB_AV]", false),
    ("[oz_av]", "[OZ_AV]", false),
    ("[dr_av]", "[DR_AV]", false),
    ("[scwt_av]", "[SCWT_AV]", false),
    ("[lcwt_av]", "[LCWT_AV]", false),
    ("[ston_av]", "[STON_AV]", false),
    ("[lton_av]", "[LTON_AV]", false),
    ("[stone_av]", "[STONE_AV]", false),
    ("[pwt_tr]", "[PWT_TR]", false),
    ("[oz_tr]", "[OZ_TR]", false),
    ("[lb_tr]", "[LB_TR]", false),
    ("[sc_ap]", "[SC_AP]", false),
    ("[dr_ap]", "[DR_AP]", false),
    ("[oz_ap]", "[OZ_AP]", false),
    ("[lb_ap]", "[LB_AP]", false),
    ("[oz_m]", "[OZ_M]", false),
    ("[lne]", "[LNE]", false),
    ("[pnt]", "[PNT]", false),
    ("[pca]", "[PCA]", false),
    ("[pnt_pr]", "[PNT_PR]", false),
    ("[pca_pr]", "[PCA_PR]", false),
    ("[pied]", "[PIED]", false),
    ("[pouce]", "[POUCE]", false),
    ("[ligne]", "[LIGNE]", false),
    ("[didot]", "[DIDOT]", false),
    ("[cicero]", "[CICERO]", false),
    ("[degF]", "[DEGF]", false),
    ("[degR]", "[DEGR]", false),
    ("[degRe]", "[DEGRE]", false),
    ("cal_[15]", "CAL_[15]", true),
    ("cal_[20]", "CAL_[20]", true),
    ("cal_m", "CAL_M", true),
    ("cal_IT", "CAL_IT", true),
    ("cal_th", "CAL_TH", true),
    ("cal", "CAL", true),
    ("[Cal]", "[CAL]", false),
    ("[Btu_39]", "[BTU_39]", false),
    ("[Btu_59]", "[BTU_59]", false),
    ("[Btu_60]", "[BTU_60]", false),
    ("[Btu_m]", "[BTU_M]", false),
    ("[Btu_IT]", "[BTU_IT]", false),
    ("[Btu_th]", "[BTU_TH]", false),
    ("[Btu]", "[BTU]", false),
    ("[HP]", "[HP]", false),
    ("tex", "TEX", true),
    ("[den]", "[DEN]", false),
    ("m[H2O]", "M[H2O]", true),
    ("m[Hg]", "M[HG]", true),
    ("[in_i'H2O]", "[IN_I'H2O]", false),
    ("[in_i'Hg]", "[IN_I'HG]", false),
    ("[PRU]", "[PRU]", false),
    ("[wood'U]", "[WOOD'U]", false),
    ("[diop]", "[DIOP]", false),
    ("[p'diop]", "[P'DIOP]", false),
    ("%[slope]", "%[SLOPE]", false),
    ("[mesh_i]", "[MESH_I]", false),
    ("[Ch]", "[CH]", false),
    ("[drp]", "[DRP]", false),
    ("[hnsf'U]", "[HNSF'U]", false),
    ("[MET]", "[MET]", false),
    ("[hp'_X]", "[HP'_X]", false),
    ("[hp'_C]", "[HP'_C]", false),
    ("[hp'_M]", "[HP'_M]", false),
    ("[hp'_Q]", "[HP'_Q]", false),
    ("[hp_X]", "[HP_X]", false),
    ("[hp_C]", "[HP_C]", false),
    ("[hp_M]", "[HP_M]", false),
    ("[hp_Q]", "[HP_Q]", false),
    ("[kp_X]", "[KP_X]", false),
    ("[kp_C]", "[KP_C]", false),
    ("[kp_M]", "[KP_M]", false),
    ("[kp_Q]", "[KP_Q]", false),
    ("eq", "EQ", true),
    ("osm", "OSM", true),
    ("[pH]", "[PH]", false),
    ("g%", "G%", true),
    ("[S]", "[S]", false),
    ("[HPF]", "[HPF]", false),
    ("[LPF]", "[LPF]", false),
    ("kat", "KAT", true),
    ("U", "U", true),
    ("[iU]", "[IU]", true),
    ("[IU]", "[IU]", true),
    ("[arb'U]", "[ARB'U]", false),
    ("[USP'U]", "[USP'U]", false),
    ("[GPL'U]", "[GPL'U]", false),
    ("[MPL'U]", "[MPL'U]", false),
    ("[APL'U]", "[APL'U]", false),
    ("[beth'U]", "[BETH'U]", false),
    ("[anti'Xa'U]", "[ANTI'XA'U]", false),
    ("[todd'U]", "[TODD'U]", false),
    ("[dye'U]", "[DYE'U]", false),
    ("[smgy'U]", "[SMGY'U]", false),
    ("[bdsk'U]", "[BDSK'U]", false),
    ("[ka'U]", "[KA'U]", false),
    ("[knk'U]", "[KNK'U]", false),
    ("[mclg'U]", "[MCLG'U]", false),
    ("[tb'U]", "[TB'U]", false),
    ("[CCID_50]", "[CCID_50]", false),
    ("[TCID_50]", "[TCID_50]", false),
    ("[EID_50]", "[EID_50]", false),
    ("[PFU]", "[PFU]", false),
    ("[FFU]", "[FFU]", false),
    ("[CFU]", "[CFU]", false),
    ("[IR]", "[IR]", false),
    ("[BAU]", "[BAU]", false),
    ("[AU]", "[AU]", false),
    ("[Amb'a'1'U]", "[AMB'A'1'U]", false),
    ("[PNU]", "[PNU]", false),
    ("[Lf]", "[LF]", false),
    ("[D'ag'U]", "[D'AG'U]", false),
    ("[FEU]", "[FEU]", false),
    ("[ELU]", "[ELU]", false),
    ("[EU]", "[EU]", false),
    ("Np", "NEP", true),
    ("B", "B", true),
    ("B[SPL]", "B[SPL]", true),
    ("B[V]", "B[V]", true),
    ("B[mV]", "B[MV]", true),
    ("B[uV]", "B[UV]", true),
    ("B[10.nV]", "B[10.NV]", true),
    ("B[W]", "B[W]", true),
    ("B[kW]", "B[KW]", true),
    ("st", "STR", true),
    ("Ao", "AO", false),
    ("b", "BRN", false),
    ("att", "ATT", false),
    ("mho", "MHO", true),
    ("[psi]", "[PSI]", false),
    ("circ", "CIRC", false),
    ("sph", "SPH", false),
    ("[car_m]", "[CAR_M]", false),
    ("[car_Au]", "[CAR_AU]", false),
    ("[smoot]", "[SMOOT]", false),
    ("[m/s2/Hz^(1/2)]", "[M/S2/HZ^(1/2)]", false),
    ("[NTU]", "[NTU]", false),
    ("[FNU]", "[FNU]", false),
    ("bit_s", "BIT_S", false),
    ("bit", "BIT", true),
    ("By", "BY", true),
    ("Bd", "BD", true),
];

/// Every UCUM prefix: (case-sensitive code, case-insensitive code)
const ALL_PREFIXES: &[(&str, &str)] = &[
    ("Y", "YA"),
    ("Z", "ZA"),
    ("E", "EX"),
    ("P", "PT"),
    ("T", "TR"),
    ("G", "GA"),
    ("M", "MA"),
    ("k", "K"),
    ("h", "H"),
    ("da", "DA"),
    ("d", "D"),
    ("c", "C"),
    ("m", "M"),
    ("u", "U"),
    ("n", "N"),
    ("p", "P"),
    ("f", "F"),
    ("a", "A"),
    ("z", "ZO"),
    ("y", "YO"),
    ("Ki", "KIB"),
    ("Mi", "MIB"),
    ("Gi", "GIB"),
    ("Ti", "TIB"),
];

/// Every non-special, non-arbitrary UCUM unit: (code, value, unit)
const DEFINITIONS: &[(&str, &str, &str)] = &[
    ("10*", "10", "1"),
    ("10^", "10", "1"),
    (
        "[pi]",
        "3.1415926535897932384626433832795028841971693993751058209749445923",
        "1",
    ),
    ("%", "1", "10*-2"),
    ("[ppth]", "1", "10*-3"),
    ("[ppm]", "1", "10*-6"),
    ("[ppb]", "1", "10*-9"),
    ("[pptr]", "1", "10*-12"),
    ("mol", "6.02214076", "10*23"),
    ("sr", "1", "rad2"),
    ("Hz", "1", "s-1"),
    ("N", "1", "kg.m/s2"),
    ("Pa", "1", "N/m2"),
    ("J", "1", "N.m"),
    ("W", "1", "J/s"),
    ("A", "1", "C/s"),
    ("V", "1", "J/C"),
    ("F", "1", "C/V"),
    ("Ohm", "1", "V/A"),
    ("S", "1", "Ohm-1"),
    ("Wb", "1", "V.s"),
    ("T", "1", "Wb/m2"),
    ("H", "1", "Wb/A"),
    ("lm", "1", "cd.sr"),
    ("lx", "1", "lm/m2"),
    ("Bq", "1", "s-1"),
    ("Gy", "1", "J/kg"),
    ("Sv", "1", "J/kg"),
    ("gon", "0.9", "deg"),
    ("deg", "2", "[pi].rad/360"),
    ("'", "1", "deg/60"),
    ("''", "1", "'/60"),
    ("l", "1", "dm3"),
    ("L", "1", "l"),
    ("ar", "100", "m2"),
    ("min", "60", "s"),
    ("h", "60", "min"),
    ("d", "24", "h"),
    ("a_t", "365.24219", "d"),
    ("a_j", "365.25", "d"),
    ("a_g", "365.2425", "d"),
    ("a", "1", "a_j"),
    ("wk", "7", "d"),
    ("mo_s", "29.53059", "d"),
    ("mo_j", "1", "a_j/12"),
    ("mo_g", "1", "a_g/12"),
    ("mo", "1", "mo_j"),
    ("t", "1e3", "kg"),
    ("bar", "1e5", "Pa"),
    ("u", "1.66053906660e-24", "g"),
    ("eV", "1", "[e].V"),
    ("AU", "149597.870691", "Mm"),
    ("pc", "3.085678e16", "m"),
    ("[c]", "299792458", "m/s"),
    ("[h]", "6.62607015e-34", "J.s"),
    ("[k]", "1.380649e-23", "J/K"),
    ("[eps_0]", "8.854187817e-12", "F/m"),
    ("[mu_0]", "1", "4.[pi].10*-7.N/A2"),
    ("[e]", "1.602176634e-19", "C"),
    ("[m_e]", "9.1093837139e-31", "kg"),
    ("[m_p]", "1.67262192595e-27", "kg"),
    ("[G]", "6.67430e-11", "m3.kg-1.s-2"),
    ("[g]", "980665e-5", "m/s2"),
    ("atm", "101325", "Pa"),
    ("[ly]", "1", "[c].a_j"),
    ("gf", "1", "g.[g]"),
    ("[lbf_av]", "1", "[lb_av].[g]"),
    ("Ky", "1", "cm-1"),
    ("Gal", "1", "cm/s2"),
    ("dyn", "1", "g.cm/s2"),
    ("erg", "1", "dyn.cm"),
    ("P", "1", "dyn.s/cm2"),
    ("Bi", "10", "A"),
    ("St", "1", "cm2/s"),
    ("Mx", "1e-8", "Wb"),
    ("G", "1e-4", "T"),
    ("Oe", "250", "/[pi].A/m"),
    ("Gb", "1", "Oe.cm"),
    ("sb", "1", "cd/cm2"),
    ("Lmb", "1", "cd/cm2/[pi]"),
    ("ph", "1e-4", "lx"),
    ("Ci", "37e9", "Bq"),
    ("R", "2.58e-4", "C/kg"),
    ("RAD", "100", "erg/g"),
    ("REM", "1", "RAD"),
    ("[in_i]", "254e-2", "cm"),
    ("[ft_i]", "12", "[in_i]"),
    ("[yd_i]", "3", "[ft_i]"),
    ("[mi_i]", "5280", "[ft_i]"),
    ("[fth_i]", "6", "[ft_i]"),
    ("[nmi_i]", "1852", "m"),
    ("[kn_i]", "1", "[nmi_i]/h"),
    ("[sin_i]", "1", "[in_i]2"),
    ("[sft_i]", "1", "[ft_i]2"),
    ("[syd_i]", "1", "[yd_i]2"),
    ("[cin_i]", "1", "[in_i]3"),
    ("[cft_i]", "1", "[ft_i]3"),
    ("[cyd_i]", "1", "[yd_i]3"),
    ("[bf_i]", "144", "[in_i]3"),
    ("[cr_i]", "128", "[ft_i]3"),
    ("[mil_i]", "1e-3", "[in_i]"),
    ("[cml_i]", "1", "[pi]/4.[mil_i]2"),
    ("[hd_i]", "4", "[in_i]"),
    ("[ft_us]", "1200", "m/3937"),
    ("[yd_us]", "3", "[ft_us]"),
    ("[in_us]", "1", "[ft_us]/12"),
    ("[rd_us]", "16.5", "[ft_us]"),
    ("[ch_us]", "4", "[rd_us]"),
    ("[lk_us]", "1", "[ch_us]/100"),
    ("[rch_us]", "100", "[ft_us]"),
    ("[rlk_us]", "1", "[rch_us]/100"),
    ("[fth_us]", "6", "[ft_us]"),
    ("[fur_us]", "40", "[rd_us]"),
    ("[mi_us]", "8", "[fur_us]"),
    ("[acr_us]", "160", "[rd_us]2"),
    ("[srd_us]", "1", "[rd_us]2"),
    ("[smi_us]", "1", "[mi_us]2"),
    ("[sct]", "1", "[mi_us]2"),
    ("[twp]", "36", "[sct]"),
    ("[mil_us]", "1e-3", "[in_us]"),
    ("[in_br]", "2.539998", "cm"),
    ("[ft_br]", "12", "[in_br]"),
    ("[rd_br]", "16.5", "[ft_br]"),
    ("[ch_br]", "4", "[rd_br]"),
    ("[lk_br]", "1", "[ch_br]/100"),
    ("[fth_br]", "6", "[ft_br]"),
    ("[pc_br]", "2.5", "[ft_br]"),
    ("[yd_br]", "3", "[ft_br]"),
    ("[mi_br]", "5280", "[ft_br]"),
    ("[nmi_br]", "6080", "[ft_br]"),
    ("[kn_br]", "1", "[nmi_br]/h"),
    ("[acr_br]", "4840", "[yd_br]2"),
    ("[gal_us]", "231", "[in_i]3"),
    ("[bbl_us]", "42", "[gal_us]"),
    ("[qt_us]", "1", "[gal_us]/4"),
    ("[pt_us]", "1", "[qt_us]/2"),
    ("[gil_us]", "1", "[pt_us]/4"),
    ("[foz_us]", "1", "[gil_us]/4"),
    ("[fdr_us]", "1", "[foz_us]/8"),
    ("[min_us]", "1", "[fdr_us]/60"),
    ("[crd_us]", "128", "[ft_i]3"),
    ("[bu_us]", "2150.42", "[in_i]3"),
    ("[gal_wi]", "1", "[bu_us]/8"),
    ("[pk_us]", "1", "[bu_us]/4"),
    ("[dqt_us]", "1", "[pk_us]/8"),
    ("[dpt_us]", "1", "[dqt_us]/2"),
    ("[tbs_us]", "1", "[foz_us]/2"),
    ("[tsp_us]", "1", "[tbs_us]/3"),
    ("[cup_us]", "16", "[tbs_us]"),
    ("[foz_m]", "30", "mL"),
    ("[cup_m]", "240", "mL"),
    ("[tsp_m]", "5", "mL"),
    ("[tbs_m]", "15", "mL"),
    ("[gal_br]", "4.54609", "l"),
    ("[pk_br]", "2", "[gal_br]"),
    ("[bu_br]", "4", "[pk_br]"),
    ("[qt_br]", "1", "[gal_br]/4"),
    ("[pt_br]", "1", "[qt_br]/2"),
    ("[gil_br]", "1", "[pt_br]/4"),
    ("[foz_br]", "1", "[gil_br]/5"),
    ("[fdr_br]", "1", "[foz_br]/8"),
    ("[min_br]", "1", "[fdr_br]/60"),
    ("[gr]", "64.79891", "mg"),
    ("[lb_av]", "7000", "[gr]"),
    ("[oz_av]", "1", "[lb_av]/16"),
    ("[dr_av]", "1", "[oz_av]/16"),
    ("[scwt_av]", "100", "[lb_av]"),
    ("[lcwt_av]", "112", "[lb_av]"),
    ("[ston_av]", "20", "[scwt_av]"),
    ("[lton_av]", "20", "[lcwt_av]"),
    ("[stone_av]", "14", "[lb_av]"),
    ("[pwt_tr]", "24", "[gr]"),
    ("[oz_tr]", "20", "[pwt_tr]"),
    ("[lb_tr]", "12", "[oz_tr]"),
    ("[sc_ap]", "20", "[gr]"),
    ("[dr_ap]", "3", "[sc_ap]"),
    ("[oz_ap]", "8", "[dr_ap]"),
    ("[lb_ap]", "12", "[oz_ap]"),
    ("[oz_m]", "28", "g"),
    ("[lne]", "1", "[in_i]/12"),
    ("[pnt]", "1", "[lne]/6"),
    ("[pca]", "12", "[pnt]"),
    ("[pnt_pr]", "0.013837", "[in_i]"),
    ("[pca_pr]", "12", "[pnt_pr]"),
    ("[pied]", "32.48", "cm"),
    ("[pouce]", "1", "[pied]/12"),
    ("[ligne]", "1", "[pouce]/12"),
    ("[didot]", "1", "[ligne]/6"),
    ("[cicero]", "12", "[didot]"),
    ("[degR]", "5", "K/9"),
    ("cal_[15]", "4.18580", "J"),
    ("cal_[20]", "4.18190", "J"),
    ("cal_m", "4.19002", "J"),
    ("cal_IT", "4.1868", "J"),
    ("cal_th", "4.184", "J"),
    ("cal", "1", "cal_th"),
    ("[Cal]", "1", "kcal_th"),
    ("[Btu_39]", "1.05967", "kJ"),
    ("[Btu_59]", "1.05480", "kJ"),
    ("[Btu_60]", "1.05468", "kJ"),
    ("[Btu_m]", "1.05587", "kJ"),
    ("[Btu_IT]", "1.05505585262", "kJ"),
    ("[Btu_th]", "1.054350", "kJ"),
    ("[Btu]", "1", "[Btu_th]"),
    ("[HP]", "550", "[ft_i].[lbf_av]/s"),
    ("tex", "1", "g/km"),
    ("[den]", "1", "g/9/km"),
    ("m[H2O]", "980665e-5", "kPa"),
    ("m[Hg]", "133.3220", "kPa"),
    ("[in_i'H2O]", "1", "m[H2O].[in_i]/m"),
    ("[in_i'Hg]", "1", "m[Hg].[in_i]/m"),
    ("[PRU]", "1", "mm[Hg].s/ml"),
    ("[wood'U]", "1", "mm[Hg].min/L"),
    ("[diop]", "1", "/m"),
    ("[mesh_i]", "1", "/[in_i]"),
    ("[Ch]", "1", "mm/3"),
    ("[drp]", "1", "ml/20"),
    ("[hnsf'U]", "1", "1"),
    ("[MET]", "3.5", "mL/min/kg"),
    ("eq", "1", "mol"),
    ("osm", "1", "mol"),
    ("g%", "1", "g/dl"),
    ("[S]", "1", "10*-13.s"),
    ("[HPF]", "1", "1"),
    ("[LPF]", "100", "1"),
    ("kat", "1", "mol/s"),
    ("U", "1", "umol/min"),
    ("st", "1", "m3"),
    ("Ao", "0.1", "nm"),
    ("b", "100", "fm2"),
    ("att", "1", "kgf/cm2"),
    ("mho", "1", "S"),
    ("[psi]", "1", "[lbf_av]/[in_i]2"),
    ("circ", "2", "[pi].rad"),
    ("sph", "4", "[pi].sr"),
    ("[car_m]", "2e-1", "g"),
    ("[car_Au]", "1", "/24"),
    ("[smoot]", "67", "[in_i]"),
    ("[NTU]", "1", "1"),
    ("[FNU]", "1", "1"),
    ("bit", "1", "1"),
    ("By", "8", "bit"),
    ("Bd", "1", "/s"),
];

#[test]
fn all_units_recognized() {
    let system = UnitSystem::<f64>::default();
    let missing: Vec<_> = ALL_UNITS
        .iter()
        .filter(|(cs, _, _)| system.parse(cs).is_err() || system.validate_unit(cs).is_err())
        .map(|(cs, _, _)| cs)
        .collect();
    assert!(missing.is_empty(), "unrecognized units: {:?}", missing);
}

#[test]
fn all_units_recognized_case_insensitive() {
    let system = UnitSystemFactory::<f64>::new()
        .case_sensitive(false)
        .build();
    let missing: Vec<_> = ALL_UNITS
        .iter()
        .filter(|(_, ci, _)| system.parse(ci).is_err() || system.validate_unit(ci).is_err())
        .map(|(_, ci, _)| ci)
        .collect();
    assert!(missing.is_empty(), "unrecognized units: {:?}", missing);
}

#[test]
fn metric_flag_respected() {
    let cs_system = UnitSystem::<f64>::default();
    let ci_system = UnitSystemFactory::<f64>::new()
        .case_sensitive(false)
        .build();
    for &(cs, ci, is_metric) in ALL_UNITS {
        assert_eq!(
            cs_system.get_unit(cs).unwrap().metric(),
            is_metric,
            "metric flag mismatch for {}",
            cs
        );
        assert_eq!(
            cs_system.validate_unit(&format!("k{}", cs)).is_ok(),
            is_metric,
            "prefixability mismatch (c/s) for {}",
            cs
        );
        assert_eq!(
            ci_system.validate_unit(&format!("K{}", ci)).is_ok(),
            is_metric,
            "prefixability mismatch (c/i) for {}",
            ci
        );
    }
}

#[test_case(false; "case sensitive")]
#[test_case(true; "case insensitive")]
fn all_prefixes_recognized(case_insensitive: bool) {
    let system = UnitSystemFactory::<f64>::new()
        .case_sensitive(!case_insensitive)
        .build();
    let missing: Vec<_> = ALL_PREFIXES
        .iter()
        .map(|(cs, ci)| {
            if case_insensitive {
                format!("{}M", ci)
            } else {
                format!("{}m", cs)
            }
        })
        .filter(|txt| system.parse(txt).is_err())
        .collect();
    assert!(missing.is_empty(), "unrecognized prefixes: {:?}", missing);
}

#[test]
fn all_definitions_respected() {
    let system = UnitSystem::<f64>::default();
    let mut errors = vec![];
    for (code, value, unit) in DEFINITIONS {
        let actual = system.parse(code).unwrap();
        let expected = system.parse(&format!("{} {}", value, unit)).unwrap();
        let rel_err = (1.0 - actual.magnitude() / expected.magnitude()).abs();
        if actual.dimension() != expected.dimension() || rel_err.is_nan() || rel_err > 1e-9 {
            errors.push(format!(
                "{}: {} != {} {} ({})",
                code, actual, value, unit, expected
            ));
        }
    }
    assert!(errors.is_empty(), "{:#?}", errors);
}

fn assert_rel_close(actual: f64, expected: f64, label: &str) {
    let rel_err = (1.0 - actual / expected).abs();
    assert!(
        !rel_err.is_nan() && rel_err <= 1e-9,
        "round-trip mismatch for {}: actual={}, expected={}, rel_err={}",
        label,
        actual,
        expected,
        rel_err
    );
}

#[test]
fn all_units_round_trip_and_metadata() {
    let cs_system = UnitSystem::<f64>::default();
    let ci_system = UnitSystemFactory::<f64>::new()
        .case_sensitive(false)
        .build();
    for &(cs, ci, is_metric) in ALL_UNITS {
        for (system, code) in [(&cs_system, cs), (&ci_system, ci)] {
            let desc = system.get_unit(code).unwrap();
            assert!(!desc.name().is_empty(), "empty name for {}", code);
            assert!(!desc.print().is_empty(), "empty print for {}", code);
            assert!(!desc.cs().is_empty(), "empty cs for {}", code);
            assert_eq!(desc.ci(), desc.ci().to_ascii_uppercase());

            let q_direct = desc.make_quantity(2.5);
            assert_rel_close(desc.from_standard(q_direct.magnitude()), 2.5, code);

            let q_sys = system.make_quantity(2.5, code).unwrap();
            let round_trip = system.convert(&q_sys, code).unwrap();
            assert_rel_close(round_trip, 2.5, code);

            if is_metric {
                let (pfx_m, pfx_k) = if system.is_case_sensitive() {
                    ("m", "k")
                } else {
                    ("M", "K")
                };
                for pfx in [pfx_m, pfx_k] {
                    let prefixed = format!("{}{}", pfx, code);
                    // Logarithmic metric special units (Np, B*) overflow f64 at 2.5 * 1000.
                    let val = if desc.is_special() && pfx == pfx_k {
                        0.0025
                    } else {
                        2.5
                    };
                    let q_pfx = system.make_quantity(val, &prefixed).unwrap();
                    let rt_pfx = system.convert(&q_pfx, &prefixed).unwrap();
                    assert_rel_close(rt_pfx, val, &prefixed);
                }
            }
        }
    }
}

#[test]
fn all_prefix_values_exact() {
    let expected: [(&str, &str, f64); 24] = [
        ("Y", "YA", 1e24),
        ("Z", "ZA", 1e21),
        ("E", "EX", 1e18),
        ("P", "PT", 1e15),
        ("T", "TR", 1e12),
        ("G", "GA", 1e9),
        ("M", "MA", 1e6),
        ("k", "K", 1e3),
        ("h", "H", 1e2),
        ("da", "DA", 1e1),
        ("d", "D", 1e-1),
        ("c", "C", 1e-2),
        ("m", "M", 1e-3),
        ("u", "U", 1e-6),
        ("n", "N", 1e-9),
        ("p", "P", 1e-12),
        ("f", "F", 1e-15),
        ("a", "A", 1e-18),
        ("z", "ZO", 1e-21),
        ("y", "YO", 1e-24),
        ("Ki", "KIB", 1024.0),
        ("Mi", "MIB", 1_048_576.0),
        ("Gi", "GIB", 1_073_741_824.0),
        ("Ti", "TIB", 1_099_511_627_776.0),
    ];

    let cs_system = UnitSystem::<f64>::default();
    let ci_system = UnitSystemFactory::<f64>::new()
        .case_sensitive(false)
        .build();
    assert_eq!(cs_system.prefixes().count(), expected.len());
    assert_eq!(ci_system.prefixes().count(), expected.len());

    for (cs, ci, val) in expected {
        let cs_pd = cs_system.get_prefix(cs).unwrap();
        let ci_pd = ci_system.get_prefix(ci).unwrap();
        assert_eq!(cs_pd.cs(), cs);
        assert_eq!(ci_pd.ci(), ci);
        assert_rel_close(cs_pd.value(), val, cs);
        assert_rel_close(*ci_pd.borrow_value(), val, ci);
    }
}
