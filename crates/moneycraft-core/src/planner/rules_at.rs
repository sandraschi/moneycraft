//! Austrian figures for 2026 and 2027, for employees (Angestellte).
//!
//! Read on 2026-12-29 from the Finance Ministry, the legal information system
//! (RIS) and the social insurance umbrella body; `docs/TAX_SOURCES_AT.md`
//! holds the URL and a quote for every value, and lists what is uncertain.

use super::rules::{Bracket, Source};
use serde::Serialize;

/// One calendar year.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AtRules {
    pub year: u16,
    /// Income tax tariff on yearly income (sec. 33 EStG).
    pub brackets: [Bracket; 7],
    /// Verkehrsabsetzbetrag: taken off the yearly tax of every employee.
    pub verkehrsabsetzbetrag: f64,
    /// Werbungskostenpauschale: taken off the yearly tax base.
    pub werbungskostenpauschale: f64,
    /// 13th and 14th salary: tax-free amount per year.
    pub sonderzahlung_free: f64,
    /// 13th and 14th salary above the free amount: (width of the band, rate).
    /// Anything above the last band is taxed like regular pay.
    pub sonderzahlung_bands: [(f64, f64); 3],
    /// No fixed-rate tax at all when a sixth of the yearly regular pay is at
    /// most this.
    pub sonderzahlung_freigrenze: f64,
    /// Employee health insurance rate.
    pub kv: f64,
    /// Employee pension insurance rate.
    pub pv: f64,
    /// Employee unemployment insurance rate, standard.
    pub av: f64,
    /// Lower unemployment insurance rates for low pay: (monthly pay up to,
    /// rate), for a job that already existed on 2026-12-31.
    pub av_reduced_existing: &'static [(f64, f64)],
    /// The same for a job that started later. Equal to the list above until
    /// 2026.
    pub av_reduced_new: &'static [(f64, f64)],
    /// Arbeiterkammerumlage; on regular pay only.
    pub ak: f64,
    /// Employee Wohnbaufoerderungsbeitrag; on regular pay only.
    pub wf: f64,
    /// The same in Vienna.
    pub wf_vienna: f64,
    /// Monthly ceiling of the contribution base.
    pub hoechstbeitragsgrundlage: f64,
    /// Yearly ceiling for the 13th and 14th salary together.
    pub hoechstbeitragsgrundlage_sonderzahlung: f64,
    /// Monthly pay up to which no employee contributions are due.
    pub geringfuegigkeitsgrenze: f64,
    /// Tax on bank interest.
    pub kest_bank: f64,
    /// Tax on dividends, fund income and realised gains.
    pub kest_other: f64,
    /// Employer contribution to the severance fund (Abfertigung neu).
    pub bv_rate: f64,
    /// Wage tax on a lump-sum payout from the severance fund.
    pub bv_payout_tax: f64,
    /// Share of the yearly contribution base credited to the pension account.
    pub kontoprozentsatz: f64,
    pub regelpensionsalter: u32,
    pub pension_payments_per_year: u32,
    /// Yearly revaluation of earlier pension account credits.
    pub aufwertungszahl: f64,
    /// Yearly loss per year of early retirement and gain per year of late
    /// retirement (late: at most three years).
    pub pension_per_year_early_or_late: f64,
    /// Bausparen: state premium rate and the yearly deposit it is paid on.
    pub bauspar_premium: f64,
    pub bauspar_max_deposit: f64,
    /// Zukunftsvorsorge: (premium rate, highest eligible yearly contribution).
    /// `None` when the year's figures were not published on the read date.
    pub zukunftsvorsorge: Option<(f64, f64)>,
    pub sources: &'static [Source],
}

impl AtRules {
    /// Employee unemployment insurance rate for a monthly pay.
    pub fn av_rate(&self, monthly_pay: f64, job_existed_2026: bool) -> f64 {
        let bands = if job_existed_2026 {
            self.av_reduced_existing
        } else {
            self.av_reduced_new
        };
        bands
            .iter()
            .find(|(up_to, _)| monthly_pay <= *up_to)
            .map_or(self.av, |(_, rate)| *rate)
    }
}

const fn b(over: f64, rate: f64) -> Bracket {
    Bracket { over, rate }
}

const SONDERZAHLUNG_BANDS: [(f64, f64); 3] =
    [(24_380.0, 0.06), (25_000.0, 0.27), (33_333.0, 0.3575)];

const SOURCES_2026: &[Source] = &[
    Source {
        label: "BMF: Steuertarif und Steuerabsetzbetraege (2026)",
        url: "https://www.bmf.gv.at/themen/steuern/arbeitnehmerveranlagung/steuertarif-steuerabsetzbetraege/steuertarif-steuerabsetzbetraege.html",
    },
    Source {
        label: "RIS: EStG 1988, sec. 16, 27a, 33, 67, 108, 108g",
        url: "https://www.ris.bka.gv.at/GeltendeFassung.wxe?Abfrage=Bundesnormen&Gesetzesnummer=10004570",
    },
    Source {
        label: "Dachverband der Sozialversicherungstraeger: Beitragsrechtliche Werte 2026",
        url: "https://www.sozialversicherung.at/cdscontent/load?contentid=10008.806858&version=1779189469",
    },
    Source {
        label: "OeGK: Arbeitslosenversicherungsbeitrag bei geringem Einkommen",
        url: "https://www.gesundheitskasse.at/cdscontent/?contentid=10007.904620&portal=oegkdgportal",
    },
    Source {
        label: "Pensionsversicherung: Pensionshoehe (Pensionskonto)",
        url: "https://www.pv.at/web/pension/pensionshoehe",
    },
    Source {
        label: "BMF: Das Steuerbuch 2026 (Zukunftsvorsorge, provisional figures)",
        url: "https://www.bmf.gv.at/dam/jcr:436f8c01-38e0-41bf-b904-c0e62a862bf1/251117_Steuerbuch2026_DE_BF.pdf",
    },
];

const SOURCES_2027: &[Source] = &[
    Source {
        label: "Inflationsanpassungsverordnung 2027, BGBl. II Nr. 260/2026",
        url: "https://www.ris.bka.gv.at/Dokumente/BgblAuth/BGBLA_2026_II_260/BGBLA_2026_II_260.html",
    },
    Source {
        label: "RIS: EStG 1988, sec. 16, 27a, 33, 67, 108, 108g",
        url: "https://www.ris.bka.gv.at/GeltendeFassung.wxe?Abfrage=Bundesnormen&Gesetzesnummer=10004570",
    },
    Source {
        label: "Dachverband der Sozialversicherungstraeger: Beitragsrechtliche Werte 2027",
        url: "https://www.sozialversicherung.at/cdscontent/load?contentid=10008.812675&version=1798449753",
    },
    Source {
        label: "Pensionsversicherung: Pensionshoehe (Pensionskonto)",
        url: "https://www.pv.at/web/pension/pensionshoehe",
    },
    Source {
        label: "BMF-AV Nr. 193/2026: Bausparpraemie 2027",
        url: "https://findok.bmf.gv.at/findok/iwg/84/84736/84736.1.pdf",
    },
];

pub static AT_2026: AtRules = AtRules {
    year: 2026,
    brackets: [
        b(0.0, 0.0),
        b(13_539.0, 0.20),
        b(21_992.0, 0.30),
        b(36_458.0, 0.40),
        b(70_365.0, 0.48),
        b(104_859.0, 0.50),
        b(1_000_000.0, 0.55),
    ],
    verkehrsabsetzbetrag: 496.0,
    werbungskostenpauschale: 132.0,
    sonderzahlung_free: 620.0,
    sonderzahlung_bands: SONDERZAHLUNG_BANDS,
    sonderzahlung_freigrenze: 2_615.0,
    kv: 0.0387,
    pv: 0.1025,
    av: 0.0295,
    av_reduced_existing: &[(2_225.0, 0.0), (2_427.0, 0.01), (2_630.0, 0.02)],
    av_reduced_new: &[(2_225.0, 0.0), (2_427.0, 0.01), (2_630.0, 0.02)],
    ak: 0.005,
    wf: 0.005,
    wf_vienna: 0.0075,
    hoechstbeitragsgrundlage: 6_930.0,
    hoechstbeitragsgrundlage_sonderzahlung: 13_860.0,
    geringfuegigkeitsgrenze: 551.10,
    kest_bank: 0.25,
    kest_other: 0.275,
    bv_rate: 0.0153,
    bv_payout_tax: 0.06,
    kontoprozentsatz: 0.0178,
    regelpensionsalter: 65,
    pension_payments_per_year: 14,
    aufwertungszahl: 1.073,
    pension_per_year_early_or_late: 0.051,
    bauspar_premium: 0.015,
    bauspar_max_deposit: 1_200.0,
    zukunftsvorsorge: Some((0.0425, 3_817.04)),
    sources: SOURCES_2026,
};

pub static AT_2027: AtRules = AtRules {
    year: 2027,
    brackets: [
        b(0.0, 0.0),
        b(13_846.0, 0.20),
        b(22_491.0, 0.30),
        b(37_285.0, 0.40),
        b(71_960.0, 0.48),
        b(107_236.0, 0.50),
        b(1_000_000.0, 0.55),
    ],
    verkehrsabsetzbetrag: 508.0,
    werbungskostenpauschale: 132.0,
    sonderzahlung_free: 620.0,
    sonderzahlung_bands: SONDERZAHLUNG_BANDS,
    sonderzahlung_freigrenze: 2_675.0,
    kv: 0.0387,
    pv: 0.1025,
    av: 0.0295,
    av_reduced_existing: &[(2_327.0, 0.005), (2_539.0, 0.015), (2_751.0, 0.025)],
    av_reduced_new: &[(2_327.0, 0.01), (2_539.0, 0.02)],
    ak: 0.005,
    wf: 0.005,
    wf_vienna: 0.0075,
    hoechstbeitragsgrundlage: 7_410.0,
    hoechstbeitragsgrundlage_sonderzahlung: 14_820.0,
    geringfuegigkeitsgrenze: 551.10,
    kest_bank: 0.25,
    kest_other: 0.275,
    bv_rate: 0.0153,
    bv_payout_tax: 0.06,
    kontoprozentsatz: 0.0178,
    regelpensionsalter: 65,
    pension_payments_per_year: 14,
    aufwertungszahl: 1.046,
    pension_per_year_early_or_late: 0.051,
    bauspar_premium: 0.015,
    bauspar_max_deposit: 1_200.0,
    zukunftsvorsorge: None,
    sources: SOURCES_2027,
};

/// Years with a rule table, oldest first.
pub const AT_YEARS: [u16; 2] = [2026, 2027];

/// The rule table of a year, or `None` when no official figures for that year
/// are built in. Callers must say so to the user; they never fall back
/// silently to another year.
pub fn at_rules(year: u16) -> Option<&'static AtRules> {
    match year {
        2026 => Some(&AT_2026),
        2027 => Some(&AT_2027),
        _ => None,
    }
}
