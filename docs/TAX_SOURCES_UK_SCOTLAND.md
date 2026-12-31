# Scottish income tax, 2026 to 2027: sources

Read on 2026-12-31 by a fetch sub-agent from the pages below. Used by
`crates/moneycraft-core/src/planner/rules_uk.rs` (`scottish_bands`) when "I live in
Scotland" is ticked on the United Kingdom Income tab, or `"scotland": true` is passed to
`plan salary --country uk`. Not checked by a second reader.

## Pages

| Key | Page | URL |
|---|---|---|
| GOVUK-SCOT | GOV.UK, "Income Tax in Scotland: Current rates" | https://www.gov.uk/scottish-income-tax |
| GOVSCOT-2026 | Scottish Government, "Scottish Income Tax: rates and bands", section 2026 to 2027, last updated 3 December 2026 | https://www.gov.scot/publications/scottish-income-tax-rates-and-bands/pages/2026-to-2027/ |

## Bands for non-savings, non-dividend income, 6 April 2026 to 5 April 2027

Both pages print the same figures. The ranges are total income for a person with the
standard Personal Allowance of 12,570 pounds (GOV.UK: "rates if you have a standard
Personal Allowance of £12,570").

| Band | Range as printed | Rate | Quote (GOVUK-SCOT) |
|---|---|---|---|
| Personal Allowance | Up to 12,570 | 0 % | "Personal Allowance, Up to £12,570, 0%" |
| Starter | 12,571 to 16,537 | 19 % | "Starter rate, £12,571 to £16,537, 19%" |
| Basic | 16,538 to 29,526 | 20 % | "Basic rate, £16,538 to £29,526, 20%" |
| Intermediate | 29,527 to 43,662 | 21 % | "Intermediate rate, £29,527 to £43,662, 21%" |
| Higher | 43,663 to 75,000 | 42 % | "Higher rate, £43,663 to £75,000, 42%" |
| Advanced | 75,001 to 125,140 | 45 % | "Advanced rate, £75,001 to £125,140, 45%" |
| Top | over 125,140 | 48 % | "Top rate, over £125,140, 48%" |

## Other points

| Item | Value | Source | Quote |
|---|---|---|---|
| Who pays | People who live in Scotland | GOVUK-SCOT | "You pay Scottish Income Tax if you live in Scotland." |
| Personal Allowance | 12,570, the UK allowance | GOVSCOT-2026 | "UK Personal Allowance, which is £12,570" |
| Reduction of the allowance | By 1 for every 2 earned over 100,000 | GOVSCOT-2026 | "reduced by £1 for every £2 earned over £100,000" |
| No allowance | Above 125,140 | GOVUK-SCOT | "You do not get a Personal Allowance if you earn over £125,140." |
| Savings and dividends | Taxed as in the rest of the UK | GOVUK-SCOT | "the same tax as the rest of the UK on dividends and savings interest" |

## How the app uses the bands

The bands are held as taxable income (income less the allowance): from 0 at 19 %, from
3,967 at 20 %, from 16,956 at 21 %, from 31,092 at 42 %, from 62,430 at 45 %, from 125,140
at 48 %. Inference: the band limits are taken as fixed amounts of taxable income while the
allowance shrinks above 100,000, the way the rest-of-UK bands are handled; neither page
spells this out.

## Not found or uncertain

- The Scottish Government page still calls the 2026 to 2027 figures "proposed" ("Proposed
  Bands"); GOV.UK presents the same figures as the current rates. No statement that they
  were finalised was found on gov.scot.
- Neither page mentions National Insurance. The app uses the UK figures for it, which is
  an assumption on these two pages; National Insurance is a UK-wide contribution in
  `docs/HOUSING_SOURCES_UK.md` section 11.
- The exact residence test (for people who move during the year or have two homes) was
  not read.
