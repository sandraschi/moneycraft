//! Support in Austria, with the entries of the City of Vienna.
//!
//! Every figure is in `docs/SOCIAL_SOURCES_AT_SUPPORT.md` with its page and
//! quote. Figures read for one year only are used for both years and the
//! entry says which year they are from (`figures_year`).

use super::{Fit, Group, SupportEntry, SupportInput, SupportReport};
use crate::planner::clean;
use crate::planner::rules::Source;

pub const AT_SUPPORT_YEARS: [u16; 2] = [2026, 2027];

/// Figures that change with the year.
struct Yearly {
    /// Ausgleichszulage standard per month: single, couple, per child.
    standard: (f64, f64, f64),
    /// Pension bonus: (income limit, highest bonus).
    bonus_30: (f64, f64),
    bonus_40: (f64, f64),
    bonus_40_couple: (f64, f64),
    /// Care allowance per month, level 1.
    care_from: f64,
    /// Highest refund of social insurance contributions for pensioners.
    refund_pensioner: f64,
    /// The same for employees.
    refund_employee: f64,
}

const Y2026: Yearly = Yearly {
    standard: (1308.39, 2064.12, 201.88),
    bonus_30: (1423.63, 193.69),
    bonus_40: (1700.76, 493.99),
    bonus_40_couple: (2295.69, 493.46),
    care_from: 206.20,
    refund_pensioner: 723.0,
    refund_employee: 496.0,
};

const Y2027: Yearly = Yearly {
    standard: (1351.57, 2132.24, 208.54),
    bonus_30: (1465.63, 199.40),
    bonus_40: (1750.93, 508.56),
    bonus_40_couple: (2363.41, 508.02),
    care_from: 213.20,
    refund_pensioner: 740.0,
    refund_employee: 508.0,
};

// Read for 2026 only.
/// Wiener Mindestsicherung per month: living alone, per adult otherwise,
/// per child.
const VIENNA_MINIMUM: (f64, f64, f64) = (1229.89, 860.92, 332.07);
/// Kulturpass: income limit per month (12 times a year) for one person.
const KULTURPASS_LIMIT: f64 = 1827.0;
/// Lowest yearly cap on prescription fees.
const PRESCRIPTION_CAP_MIN: f64 = 314.01;
/// The ORF exemption limit is the Ausgleichszulage standard plus 12 %.
const ORF_FACTOR: f64 = 1.12;
/// Wiener Linien yearly ticket: full price and price from 65.
const VIENNA_TICKET: (f64, f64) = (467.0, 300.0);
/// KlimaTicket Oe: Classic and Senior.
const KLIMATICKET: (f64, f64) = (1400.0, 1050.0);

const AUSGLEICHSZULAGE: Source = Source {
    label: "oesterreich.gv.at: Ausgleichszulage",
    url: "https://www.oesterreich.gv.at/de/themen/arbeit_beruf_und_pension/pension/Seite.270224",
};
const PV: Source = Source {
    label: "Pensionsversicherung: Ausgleichszulage, Ausgleichszulagenbonus und Pensionsbonus",
    url: "https://www.pv.at/web/pension/in-der-pension/ausgleichszulage-ausgleichszulagenbonus-und-pensionsbonus",
};
const WMS: Source = Source {
    label: "Stadt Wien: Mindestsicherung, Mindeststandards",
    url: "https://www.wien.gv.at/zusammenleben/sozialhilfe-mindestsicherung-mindeststandards",
};
const REZEPT_BEFREIUNG: Source = Source {
    label: "oesterreich.gv.at: Befreiung von der Rezeptgebuehr",
    url: "https://www.oesterreich.gv.at/de/themen/hilfe_und_finanzielle_unterstuetzung_erhalten/3/Seite.1693901",
};
const REZEPT: Source = Source {
    label: "oesterreich.gv.at: Rezeptgebuehren",
    url: "https://www.oesterreich.gv.at/de/themen/hilfe_und_finanzielle_unterstuetzung_erhalten/armut-in-oesterreich/Seite.1693902",
};
const OBS: Source = Source {
    label: "ORF-Beitrags Service: Befreiung, Zuschuss und Deckelung",
    url: "https://orf.beitrag.at/befreiung",
};
const KULTURPASS: Source = Source {
    label: "Hunger auf Kunst und Kultur, Wien: Wer hat Anspruch?",
    url: "https://www.hungeraufkunstundkultur.at/wien/wer_hat_anspruch",
};
const MOBILPASS: Source = Source {
    label: "Stadt Wien: Mobilpass",
    url: "https://www.wien.gv.at/zusammenleben/mobilpass",
};
const PFLEGEGELD: Source = Source {
    label: "oesterreich.gv.at: Hoehe des Pflegegeldes",
    url: "https://www.oesterreich.gv.at/de/themen/pflege/4/Seite.360516",
};
const WIENER_LINIEN: Source = Source {
    label: "Stadt Wien Presse-Service, 01.09.2025: Tarife der Wiener Linien ab 2026",
    url: "https://presse.wien.gv.at/presse/2025/09/01/qualitaetssicherungspaket-sozial-treffsicher-und-fair-fuer-wien",
};
const OEBB: Source = Source {
    label: "OeBB: Vorteilscard",
    url: "https://www.oebb.at/de/tickets-kundenkarten/kundenkarten/vorteilscard",
};
const KLIMATICKET_SOURCE: Source = Source {
    label: "KlimaTicket Oe: Tarifbestimmungen, gueltig ab 01.01.2026",
    url: "https://www.klimaticket.at/de/klimaticket-oe/",
};
const BEHINDERTENPASS: Source = Source {
    label: "Sozialministeriumservice: Behindertenpass",
    url: "https://www.sozialministeriumservice.gv.at/leistungen-fuer/menschen-mit-behinderung/behindertenpass-und-parkausweis/behindertenpass.html",
};
const NEGATIVSTEUER: Source = Source {
    label: "oesterreich.gv.at: Negativsteuer",
    url: "https://www.oesterreich.gv.at/de/lexicon/N/Seite.991530",
};
const MUSEEN: Source = Source {
    label: "BMWKMS: Gratis ins Museum, freier Eintritt bis 19",
    url: "https://www.bmwkms.gv.at/themen/kunst-und-kultur/kulturinstitutionen-des-bundes/bundesmuseen/initiativen.html",
};

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// `Likely` when `met`, otherwise `No`.
fn likely(met: bool) -> Fit {
    if met {
        Fit::Likely
    } else {
        Fit::No
    }
}

/// Support a household in Austria could claim, by the answers in `input`.
/// `None` when there is no table for `year`.
pub fn at_support(input: &SupportInput, year: u16) -> Option<SupportReport> {
    let y = match year {
        2026 => &Y2026,
        2027 => &Y2027,
        _ => return None,
    };
    let income = clean(input.net_income);
    let adults = input.adults.max(1);
    let couple = adults >= 2;
    let children = f64::from(input.children);
    let senior = input.age >= 65;

    // The Ausgleichszulage standard for this household.
    let standard = if couple { y.standard.1 } else { y.standard.0 } + y.standard.2 * children;
    let vienna_minimum = if couple {
        VIENNA_MINIMUM.1 * f64::from(adults)
    } else {
        VIENNA_MINIMUM.0
    } + VIENNA_MINIMUM.2 * children;
    // Further adults count as one more single standard, as the OBS does.
    let orf_limit =
        cents((standard + y.standard.0 * f64::from(adults.saturating_sub(2))) * ORF_FACTOR);
    let kulturpass_limit =
        (KULTURPASS_LIMIT * (1.0 + 0.5 * f64::from(adults - 1) + 0.3 * children)).round();
    let below_standard = income < standard;

    let bonus = if input.contribution_years >= 40 {
        Some(if couple {
            y.bonus_40_couple
        } else {
            y.bonus_40
        })
    } else if input.contribution_years >= 30 && !couple {
        Some(y.bonus_30)
    } else {
        None
    };

    let mut entries = vec![
        SupportEntry {
            key: "ausgleichszulage",
            group: Group::Income,
            fit: likely(input.pensioner && below_standard),
            little_known: false,
            vienna_only: false,
            name: "Ausgleichszulage (top-up to a low pension)",
            gives: "Tops the pension up to the legal minimum, 14 times a year. The amount shown is the top-up per month.",
            how: "For people who draw a pension and whose total income is below the standard. Checked automatically when the pension starts. If your income falls later, apply within one month at the institution that pays your pension.",
            income_limit: Some(standard),
            amount: (input.pensioner && below_standard).then(|| cents(standard - income)),
            figures_year: year,
            source: AUSGLEICHSZULAGE,
        },
        SupportEntry {
            key: "pension_bonus",
            group: Group::Income,
            fit: match bonus {
                Some((limit, _)) => likely(input.pensioner && income < limit),
                None if input.pensioner && input.contribution_years >= 30 => Fit::Check,
                None => Fit::No,
            },
            little_known: true,
            vienna_only: false,
            name: "Pension bonus for long working lives (Ausgleichszulagenbonus, Pensionsbonus)",
            gives: "A bonus on a low pension after 30 or 40 years of contributions. The amount shown is the bonus per month, at most.",
            how: "For pensioners with at least 30 years of contributions from work whose total income is below the limit. Up to 5 years of raising children and 1 year of military or civilian service count. Ask the institution that pays your pension.",
            income_limit: bonus.map(|(limit, _)| limit),
            amount: bonus
                .filter(|(limit, _)| input.pensioner && income < *limit)
                .map(|(limit, most)| cents((limit - income).min(most))),
            figures_year: year,
            source: PV,
        },
        SupportEntry {
            key: "vienna_minimum",
            group: Group::Income,
            fit: if input.vienna && income < vienna_minimum {
                Fit::Check
            } else {
                Fit::No
            },
            little_known: false,
            vienna_only: true,
            name: "Wiener Mindestsicherung (social assistance)",
            gives: "Tops the household's income up to the minimum standard, 12 times a year. The amount shown is the gap per month.",
            how: "For people whose centre of life is Vienna and whose income is below the standard. Savings above an allowance count, and people able to work must be registered with the AMS. Apply online or at the Sozialzentrum of the MA 40; the claim starts on the day you apply.",
            income_limit: Some(cents(vienna_minimum)),
            amount: (input.vienna && income < vienna_minimum)
                .then(|| cents(vienna_minimum - income)),
            figures_year: 2026,
            source: WMS,
        },
        SupportEntry {
            key: "prescription_exempt",
            group: Group::Health,
            fit: likely(income <= standard),
            little_known: false,
            vienna_only: false,
            name: "No prescription fee (Rezeptgebuehrenbefreiung)",
            gives: "No prescription fee and no yearly e-card fee, for you and the relatives insured with you.",
            how: "Automatic with an Ausgleichszulage. Otherwise apply at your health insurance when the household's net income is at or below the limit. With a high need for medicines the limit is higher.",
            income_limit: Some(standard),
            amount: None,
            figures_year: year,
            source: REZEPT_BEFREIUNG,
        },
        SupportEntry {
            key: "prescription_cap",
            group: Group::Health,
            fit: Fit::Likely,
            little_known: true,
            vienna_only: false,
            name: "Yearly cap on prescription fees",
            gives: "Once your prescription fees of the year reach 2 % of your yearly net income, the rest of the year is free. The amount shown is your cap per year.",
            how: "Automatic, for everyone with health insurance: the pharmacy sees it when your e-card is read. If your income fell, ask your health insurance to set the yearly net income again.",
            income_limit: None,
            amount: Some(cents((income * 12.0 * 0.02).max(PRESCRIPTION_CAP_MIN))),
            figures_year: 2026,
            source: REZEPT,
        },
        SupportEntry {
            key: "orf_exempt",
            group: Group::Energy,
            fit: if income > orf_limit {
                Fit::No
            } else if input.pensioner || input.jobless || input.care_need {
                Fit::Likely
            } else {
                Fit::Check
            },
            little_known: true,
            vienna_only: false,
            name: "Exemption from the ORF fee, with the social tariff for electricity",
            gives: "No ORF fee, the social tariff for electricity, about 10 euros a month off the phone bill and no renewable energy levies. One application checks all four.",
            how: "For households at or below the limit where someone draws a pension, care allowance, unemployment benefit, Mindestsicherung, a study grant or apprentice pay. Rent can be deducted from the income. Apply at the OBS (orf.beitrag.at); valid up to five years.",
            income_limit: Some(orf_limit),
            amount: None,
            figures_year: year,
            source: OBS,
        },
        SupportEntry {
            key: "kulturpass",
            group: Group::Culture,
            fit: likely(input.vienna && income < kulturpass_limit),
            little_known: true,
            vienna_only: true,
            name: "Kulturpass (Hunger auf Kunst und Kultur)",
            gives: "Free entry to the partner museums and a quota of free tickets at partner theatres, cinemas and concert halls. The pass itself is free.",
            how: "For people living in Vienna with a household income below the limit, and for everyone on Mindestsicherung or an Ausgleichszulage. Issued by the Nachbarschaftszentren of the Wiener Hilfswerk (book by phone), the Sozialzentren of the MA 40 and the AMS. Valid one year, two years for pensioners.",
            income_limit: Some(kulturpass_limit),
            amount: None,
            figures_year: 2026,
            source: KULTURPASS,
        },
        SupportEntry {
            key: "mobilpass",
            group: Group::Transport,
            fit: if !input.vienna {
                Fit::No
            } else if input.pensioner && income <= standard {
                Fit::Likely
            } else if income < vienna_minimum {
                Fit::Check
            } else {
                Fit::No
            },
            little_known: true,
            vienna_only: true,
            name: "Mobilpass of the City of Vienna",
            gives: "A reduced monthly ticket and half-price single tickets of the Wiener Linien, reduced prices at the city libraries, baths and adult education centres, and half the dog tax.",
            how: "Sent automatically with the Mindestsicherung. Pensioners with an Ausgleichszulage, or with an income up to that standard, apply online or at a Sozialzentrum of the MA 40. Free; valid up to five years.",
            income_limit: Some(standard),
            amount: None,
            figures_year: year,
            source: MOBILPASS,
        },
        SupportEntry {
            key: "care_allowance",
            group: Group::Care,
            fit: if input.care_need { Fit::Check } else { Fit::No },
            little_known: false,
            vienna_only: false,
            name: "Pflegegeld (care allowance)",
            gives: "A monthly amount in seven levels by hours of care needed, with no tax taken off and whatever your income. The amount shown is level 1 per month.",
            how: "For a need for care of more than 65 hours a month that is expected to last at least six months, at any age. Pensioners apply at the institution that pays the pension, everyone else at the Pensionsversicherung. A doctor or nurse assesses the hours at home.",
            income_limit: None,
            amount: input.care_need.then_some(y.care_from),
            figures_year: year,
            source: PFLEGEGELD,
        },
        SupportEntry {
            key: "disability_pass",
            group: Group::Care,
            fit: if input.disability { Fit::Check } else { Fit::No },
            little_known: false,
            vienna_only: false,
            name: "Behindertenpass (disability pass) and parking permit",
            gives: "Proof of disability for tax allowances, discounts and, with the right entry, the parking permit. In Vienna it adds a supplement to the Mindestsicherung.",
            how: "For a degree of disability of at least 50 %. Apply at the Sozialministeriumservice, also online. The application and the pass are free.",
            income_limit: None,
            amount: None,
            figures_year: 2026,
            source: BEHINDERTENPASS,
        },
        SupportEntry {
            key: "tax_refund",
            group: Group::Income,
            fit: Fit::Check,
            little_known: true,
            vienna_only: false,
            name: "Refund of social insurance contributions (Negativsteuer)",
            gives: "People who earn too little to pay income tax get part of their social insurance contributions back. The amount shown is the most per year.",
            how: "Pensioners get it without an application. Employees file the Arbeitnehmerveranlagung at FinanzOnline, or wait for the automatic assessment in the second half of the following year. You can claim five years back.",
            income_limit: None,
            amount: Some(if input.pensioner {
                y.refund_pensioner
            } else {
                y.refund_employee
            }),
            figures_year: year,
            source: NEGATIVSTEUER,
        },
        SupportEntry {
            key: "vienna_senior_ticket",
            group: Group::Transport,
            fit: likely(input.vienna && senior),
            little_known: false,
            vienna_only: true,
            name: "Yearly ticket of the Wiener Linien for seniors",
            gives: "The yearly ticket at the senior price. The amount shown is the saving per year against the full price.",
            how: "From the age of 65. Buy it from the Wiener Linien, in the online shop or at a ticket office.",
            income_limit: None,
            amount: (input.vienna && senior).then_some(VIENNA_TICKET.0 - VIENNA_TICKET.1),
            figures_year: 2026,
            source: WIENER_LINIEN,
        },
        SupportEntry {
            key: "rail_senior",
            group: Group::Transport,
            fit: likely(senior),
            little_known: input.pensioner && below_standard,
            vienna_only: false,
            name: "OeBB Vorteilscard Senior",
            gives: "Half price on every standard single ticket of the OeBB. The card costs 31.90 euros a year and is free with an Ausgleichszulage.",
            how: "From the age of 65. Buy it from the OeBB. For the free card show the proof of your Ausgleichszulage at an OeBB ticket desk.",
            income_limit: None,
            amount: None,
            figures_year: 2026,
            source: OEBB,
        },
        SupportEntry {
            key: "klimaticket_senior",
            group: Group::Transport,
            fit: likely(senior),
            little_known: false,
            vienna_only: false,
            name: "KlimaTicket Oe Senior",
            gives: "All public transport in Austria for a year at the senior price. The amount shown is the saving per year against the Classic ticket.",
            how: "For a ticket that starts on or after your 65th birthday. Buy it at klimaticket.at or at a ticket desk.",
            income_limit: None,
            amount: senior.then_some(KLIMATICKET.0 - KLIMATICKET.1),
            figures_year: 2026,
            source: KLIMATICKET_SOURCE,
        },
        SupportEntry {
            key: "museums_young",
            group: Group::Culture,
            fit: likely(input.children > 0 || input.age < 19),
            little_known: true,
            vienna_only: false,
            name: "Federal museums: free up to the 19th birthday",
            gives: "Free entry to the federal museums and the museum rooms of the Austrian National Library for children and young people.",
            how: "No application. Young people show a photo ID at the ticket desk.",
            income_limit: None,
            amount: None,
            figures_year: 2026,
            source: MUSEEN,
        },
    ];
    // Likely first, then to check, then ruled out; the order inside each
    // stays as written above.
    entries.sort_by_key(|entry| match entry.fit {
        Fit::Likely => 0,
        Fit::Check => 1,
        Fit::No => 2,
    });
    let count = |fit: Fit| entries.iter().filter(|entry| entry.fit == fit).count() as u32;
    Some(SupportReport {
        likely: count(Fit::Likely),
        check: count(Fit::Check),
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fit(report: &SupportReport, key: &str) -> Fit {
        report
            .entries
            .iter()
            .find(|entry| entry.key == key)
            .map_or(Fit::No, |entry| entry.fit)
    }

    fn entry<'a>(report: &'a SupportReport, key: &str) -> Option<&'a SupportEntry> {
        report.entries.iter().find(|entry| entry.key == key)
    }

    fn report(input: &SupportInput, year: u16) -> SupportReport {
        at_support(input, year).unwrap_or(SupportReport {
            likely: 0,
            check: 0,
            entries: Vec::new(),
        })
    }

    #[test]
    fn a_small_pension_in_vienna_finds_the_top_up_and_the_passes() {
        let input = SupportInput {
            age: 70,
            net_income: 1100.0,
            vienna: true,
            pensioner: true,
            ..Default::default()
        };
        let r = report(&input, 2026);
        assert_eq!(fit(&r, "ausgleichszulage"), Fit::Likely);
        // 1,308.39 less 1,100.
        assert_eq!(
            entry(&r, "ausgleichszulage").and_then(|e| e.amount),
            Some(208.39)
        );
        assert_eq!(fit(&r, "kulturpass"), Fit::Likely);
        assert_eq!(fit(&r, "mobilpass"), Fit::Likely);
        assert_eq!(fit(&r, "prescription_exempt"), Fit::Likely);
        assert_eq!(fit(&r, "orf_exempt"), Fit::Likely);
        assert_eq!(fit(&r, "vienna_senior_ticket"), Fit::Likely);
        assert_eq!(
            entry(&r, "vienna_senior_ticket").and_then(|e| e.amount),
            Some(167.0)
        );
        // Under 30 contribution years: no bonus.
        assert_eq!(fit(&r, "pension_bonus"), Fit::No);
        assert_eq!(fit(&r, "care_allowance"), Fit::No);
    }

    #[test]
    fn the_standard_rises_in_2027() {
        let input = SupportInput {
            age: 70,
            net_income: 1330.0,
            pensioner: true,
            ..Default::default()
        };
        // Above the 2026 standard of 1,308.39, below 1,351.57 in 2027.
        assert_eq!(fit(&report(&input, 2026), "ausgleichszulage"), Fit::No);
        let r = report(&input, 2027);
        assert_eq!(fit(&r, "ausgleichszulage"), Fit::Likely);
        assert_eq!(
            entry(&r, "ausgleichszulage").and_then(|e| e.amount),
            Some(21.57)
        );
        assert!(at_support(&input, 2025).is_none());
    }

    #[test]
    fn the_pension_bonus_is_capped_and_needs_the_years() {
        let input = SupportInput {
            age: 67,
            net_income: 1400.0,
            pensioner: true,
            contribution_years: 41,
            ..Default::default()
        };
        let r = report(&input, 2026);
        assert_eq!(fit(&r, "pension_bonus"), Fit::Likely);
        // 1,700.76 less 1,400 is 300.76, below the cap of 493.99.
        assert_eq!(
            entry(&r, "pension_bonus").and_then(|e| e.amount),
            Some(300.76)
        );
        let low = SupportInput {
            net_income: 1000.0,
            ..input.clone()
        };
        assert_eq!(
            entry(&report(&low, 2026), "pension_bonus").and_then(|e| e.amount),
            Some(493.99)
        );
        // 30 years, single: the lower limit of 1,423.63.
        let thirty = SupportInput {
            contribution_years: 32,
            ..input
        };
        assert_eq!(fit(&report(&thirty, 2026), "pension_bonus"), Fit::Likely);
    }

    #[test]
    fn the_kulturpass_limit_grows_with_the_household() {
        let mut input = SupportInput {
            net_income: 2500.0,
            vienna: true,
            ..Default::default()
        };
        assert_eq!(fit(&report(&input, 2026), "kulturpass"), Fit::No);
        input.adults = 2;
        let r = report(&input, 2026);
        // 1,827 times 1.5 is 2,740.5, published as 2,741.
        assert_eq!(
            entry(&r, "kulturpass").and_then(|e| e.income_limit),
            Some(2741.0)
        );
        assert_eq!(fit(&r, "kulturpass"), Fit::Likely);
        input.children = 2;
        // Factor 2.1: 3,836.7, published as 3,837.
        assert_eq!(
            entry(&report(&input, 2026), "kulturpass").and_then(|e| e.income_limit),
            Some(3837.0)
        );
        input.vienna = false;
        assert_eq!(fit(&report(&input, 2026), "kulturpass"), Fit::No);
    }

    #[test]
    fn the_orf_limit_matches_the_published_table_for_2027() {
        let mut input = SupportInput {
            net_income: 1500.0,
            jobless: true,
            ..Default::default()
        };
        let r = report(&input, 2027);
        assert_eq!(
            entry(&r, "orf_exempt").and_then(|e| e.income_limit),
            Some(1513.76)
        );
        assert_eq!(fit(&r, "orf_exempt"), Fit::Likely);
        input.adults = 2;
        input.children = 1;
        // 2,388.11 for the couple plus 233.56 for the child.
        assert_eq!(
            entry(&report(&input, 2027), "orf_exempt").and_then(|e| e.income_limit),
            Some(2621.67)
        );
        // In no entitled group: to check, not likely.
        input.jobless = false;
        assert_eq!(fit(&report(&input, 2027), "orf_exempt"), Fit::Check);
    }

    #[test]
    fn a_good_income_leaves_only_what_everyone_gets() {
        let input = SupportInput {
            net_income: 4000.0,
            vienna: true,
            ..Default::default()
        };
        let r = report(&input, 2026);
        let likely: Vec<&str> = r
            .entries
            .iter()
            .filter(|entry| entry.fit == Fit::Likely)
            .map(|entry| entry.key)
            .collect();
        assert_eq!(likely, ["prescription_cap"]);
        // 2 % of 48,000 a year.
        assert_eq!(
            entry(&r, "prescription_cap").and_then(|e| e.amount),
            Some(960.0)
        );
        assert_eq!(r.likely, 1);
        assert_eq!(r.check, 1);
        // Likely entries come first.
        assert_eq!(
            r.entries.first().map(|entry| entry.key),
            Some("prescription_cap")
        );
    }

    #[test]
    fn every_entry_has_its_texts_and_a_source() {
        let r = report(&SupportInput::default(), 2026);
        assert_eq!(r.entries.len(), 15);
        for entry in &r.entries {
            assert!(!entry.name.is_empty() && !entry.gives.is_empty() && !entry.how.is_empty());
            assert!(entry.source.url.starts_with("https://"), "{}", entry.key);
        }
    }
}
