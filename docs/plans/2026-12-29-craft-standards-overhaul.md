# MoneyCraft Craft-Standards Overhaul Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bring MoneyCraft to the craft app standards (catalog i18n in seven locales, shared skins, welcome screen, help, README stack) and add a personal finance Planner with separate Austria and USA modes.

**Architecture:** The 4,868-line `moneycraft-ui/src/lib.rs` is split into one module per workspace first. Strings move to `i18n/*.tsv` on the pinned `craft-i18n`; colours move to a small `skin` facade over `craft-biz-ui` skins (desktop) with a plain fallback for the browser build. The Planner is pure functions in `moneycraft-core::planner` driven by per-country, per-tax-year rule tables, exposed through the existing `Command` bus to the UI, CLI and MCP.

**Tech Stack:** Rust 2021, egui/eframe 0.37, `craft-i18n` + `craft-i18n-build` at rev `249a41bd9306a1b34330ac94e596a1a8b881378a`, `craft-biz-ui` from `https://github.com/sandraschi/craft-biz` at the rev devcraft pins (`77987aa97cf5a4dc7d3ab3f161d831f000d252b4`; move to a newer rev only if a needed symbol is missing, and record it).

**Spec:** `docs/specs/2026-12-29-craft-standards-overhaul-design.md`

## Global Constraints

- Work on `master`. Max 10 files per commit. Before a change that touches 3 or more existing files, copy each to `<file>.<yyyyMMdd_HHmmss>.bak` (gitignored).
- `git add <path>` by name only; never `-A`, never `--no-verify`. Commit trailer: `Co-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>`.
- LF, UTF-8 without BOM, no em dash, en dash or curly quote in any file. UI source is ASCII; non-ASCII text lives only in `i18n/*.tsv`.
- No `.rs` file above 800 lines when a task ends, unless listed in `craft-gates.toml` `[size.allow]` with reason, owner, date.
- Every crate keeps `deny(clippy::unwrap_used, expect_used, panic, todo, unimplemented)`.
- A new user-visible string is an `@id` row in `i18n/en.tsv` before it is used. No inline English fallback.
- No tax rate, bracket or limit typed from memory: each comes from an official page read during Task 5, recorded with URL and read date in the rules table and in `docs/TAX_SOURCES.md`.
- Dates in files come from `Get-Date`, never from memory.
- `moneycraft-ui` must still pass `cargo check -p moneycraft-web --target wasm32-unknown-unknown` after every task that touches it.
- After every task: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --exclude moneycraft-web` all pass.
- Docs are restructured by moving; nothing that exists today is deleted.

## Review Focus

1. Zero or negative inputs (income 0, costs above income): every Planner result is a finite number or an explicit "not reachable" state, never NaN, infinity or a panic. Test in Task 5 (`planner_zero_and_negative_inputs_are_finite`).
2. A debt whose minimum payment does not cover its interest: payoff reports `never` with the monthly shortfall, and the loop ends. Test in Task 5 (`debt_minimum_below_interest_reports_never`).
3. Retirement age at or below current age, or a goal date in the past: result is the present value, with `already_due = true`, not a division by zero. Tests in Task 5 (`retirement_at_or_past_age_is_present_value`, `goal_in_the_past_is_already_due`).
4. Income above the top bracket and above the social-insurance ceiling (AT Hoechstbeitragsgrundlage, US Social Security wage base): contributions stop at the ceiling. Tests in Task 5 (`at_net_salary_caps_social_insurance`, `us_fica_caps_at_wage_base`).
5. A locale with a missing row, and the two pseudo-locales: lookup returns the English text, the window lays out without overlap in `en-XA`, and mirrors in `ar-XB`. Tests in Task 2 (`missing_row_falls_back_to_english`, `every_offered_locale_renders_every_id`).

---

### Task 1: Split the UI file into modules (no behaviour change)

**Files:**
- Modify: `crates/moneycraft-ui/src/lib.rs` (keeps: module list, `default_db`, the enums, re-exports; target under 300 lines)
- Create in `crates/moneycraft-ui/src/`: `app.rs` (struct `MoneyCraftGui`, `new`, `open_embedded*`, `send`, `drain_replies`, `apply_reply`, `smoke`), `actions.rs` (every `fetch_*`, `run_*`, paper-account calls), `shell.rs` (`eframe::App::ui`: menu bar, nav, status bar; split into `shell_menu.rs` if above 800), `dialogs.rs` (+ `dialogs_b.rs` if above 800), `colors.rs` (the six `theme_*` functions, until Task 3), `ws_terminal.rs` (+ `ws_terminal_chart.rs`), `ws_compare.rs`, `ws_derivatives.rs`, `ws_fantasy.rs`, `ws_ai.rs`, `ws_auditor.rs`, `ws_backtest.rs`, `ws_ledger.rs`, `ws_wealth.rs`, `ws_sources.rs`, `help.rs`.
- Test: existing tests, plus `crates/moneycraft-ui/tests/workspaces_render.rs`.

**Interfaces:**
- Produces: each `ws_*.rs` holds one `impl MoneyCraftGui { pub(crate) fn render_<name>(&mut self, ui: &mut egui::Ui) }` with the name it has today. Field visibility on `MoneyCraftGui` becomes `pub(crate)` where a module needs it.

- [ ] **Step 1: Write the pinning test** `workspaces_render.rs`: for every `ActiveWorkspace` variant, build `MoneyCraftGui::open_embedded_at(Some(temp_db))`, `set_workspace(v)`, run 3 frames in `egui_kittest` (add `egui_kittest = { version = "0.37", features = ["wgpu"] }` as dev-dependency), assert no panic and that the frame produced at least one shape. Name: `every_workspace_renders_three_frames`.
- [ ] **Step 2: Run it on the unsplit file.** `cargo test -p moneycraft-ui --test workspaces_render`. Expected: PASS. Record the workspace test count from `cargo test --workspace --exclude moneycraft-web` as the baseline in the commit message.
- [ ] **Step 3: Move code, four modules per commit.** Cut each `impl` block or function group verbatim into its file with the `use` lines it needs; no edits inside function bodies. After each group: `cargo check -p moneycraft-ui`, run Step 1's test, commit `refactor(moneycraft-ui): move <names> into modules`.
- [ ] **Step 4: Verify.** `rg -c "" crates/moneycraft-ui/src/*.rs` shows no file above 800 lines; the three gate commands and the wasm check pass; test count equals baseline plus one.

### Task 2: Catalog i18n on craft-i18n

**Files:**
- Create: `i18n/en.tsv`, `i18n/de.tsv`, `fr.tsv`, `es.tsv`, `ja.tsv`, `ko.tsv`, `zh.tsv`, `en-XA.tsv`, `ar-XB.tsv`; `crates/moneycraft-ui/build.rs` (the recipe from `craft-i18n-build`'s README, as in `smbcraft/crates/smbcraft-app/build.rs`); `crates/moneycraft-ui/src/i18n.rs`; `crates/moneycraft-ui/tests/i18n_catalog.rs`; `docs/i18n.md`
- Modify: root `Cargo.toml` (workspace deps), `crates/moneycraft-ui/Cargo.toml`, every `ws_*.rs`, `shell*.rs`, `dialogs*.rs`, `help.rs`, `chat_dock.rs`, `tofu_guard.rs`
- Delete after migration: `crates/moneycraft-core/src/i18n.rs` (the enum engine) and its `pub mod` line, once `rg "moneycraft_core::i18n|I18nKey"` returns nothing.

**Interfaces:**
- Produces, in `moneycraft_ui::i18n`:
  - `pub enum Lang { Auto, En, De, Fr, Es, Ja, Ko, Zh, EnXa, ArXb }` with `code()`, `from_code(&str)`, `display_name()` (from the `language.name` row of that locale).
  - `pub fn set_active(lang: Lang)`, `pub fn active() -> Lang`, `pub fn offered() -> Vec<Lang>`, `pub fn system_lang() -> Lang`, `pub fn problems() -> Vec<String>`.
  - `tl!("ui.area.thing") -> String`, `tlf!("id", name = value, ...) -> String`, `tln!("id", count) -> String`.
  - `pub fn money(amount: f64, currency: Currency) -> String` and `pub fn percent(value: f64, decimals: u8) -> String`, using `craft-i18n` number formatting for the active locale. `Currency` is `moneycraft_core::planner::Currency` after Task 5; until then a local `enum Currency { Eur, Usd }` in `i18n.rs` that Task 5 replaces.
- Id namespaces: `product.*`, `menu.*`, `ui.nav.*`, `ui.<workspace>.*`, `dialog.*`, `help.*`, `welcome.*`, `planner.*`, `language.name`.
- Offered locales: `en, de, fr, es` always; `ja, ko, zh` only when `craft_biz_ui::theme` finds a CJK face (same rule as devcraft); `en-XA`, `ar-XB` only when env `MONEYCRAFT_PSEUDO=1`. The active language is saved in `%LOCALAPPDATA%\moneycraft\settings.json` key `lang`; first start is `Auto`.

- [ ] **Step 1: Resolve the dependency.** Add both crates to `[workspace.dependencies]`; run `cargo check -p moneycraft-ui`. If it fails with `failed to select a version for icu_locale_core`, run `cargo update -p icu_normalizer@2.4.0 --precise 2.3.0` (twice if needed). Commit the lock.
- [ ] **Step 2: Write failing tests** in `i18n_catalog.rs`:
  - `catalog_has_no_engine_problems`: `i18n::problems()` is empty.
  - `missing_row_falls_back_to_english`: with `Lang::De` active, an id present only in `en.tsv` (test-only row `test.fallback_only`) returns its English text.
  - `every_offered_locale_renders_every_id`: for each of the nine locales and each id in `en.tsv`, `tl!` returns non-empty text with no U+FFFD, and for `de/fr/es` each character passes `has_glyph` on the installed font.
  - `placeholders_are_symmetric`: every row in every locale carries exactly the `{name}` set of the English row.
  - `no_short_literals_in_ui_calls`: scan `crates/moneycraft-ui/src/*.rs` for `label|button|heading|checkbox|selectable_label|selectable_value|menu_button|small` called with a string literal of 4 to 48 characters; expect zero. (Same net as `craft-gates i18n`.)
- [ ] **Step 3: Engine and seed catalog.** Write `build.rs`, `i18n.rs`, and `en.tsv` with the rows the existing enum engine had (ids approved here: `ui.nav.terminal`, `ui.nav.sources`, `ui.nav.wealth`, `ui.nav.compare`, `ui.nav.derivatives`, `ui.nav.fantasy`, `ui.nav.ai`, `ui.nav.auditor`, `ui.nav.backtest`, `ui.nav.ledger`, `ui.nav.help`, and `ui.wealth.*`, `ui.chart.*` for the rest), carrying the existing translations into the six locale files with their emoji prefixes removed. Tests 1, 2, 4 pass.
- [ ] **Step 4: Extract literals, one module group per commit** (at most 9 source files plus `en.tsv`). For each user-visible literal: add the `@id` row, replace the literal with `tl!`/`tlf!`. Sentences built with `format!` around words become one row with placeholders. Log lines, command results, error codes and ticker symbols stay English literals. After each group the three gates and Step 2's test 5 (scoped to finished files) pass.
- [ ] **Step 5: Translate.** Fill `de, fr, es, ja, ko, zh` for every id (one locale file per commit). Generate `en-XA` and `ar-XB` with `craft-i18n-build`'s pseudo generator if it has one, otherwise with a 30-line script in `scripts/pseudo-locales.ps1` (accented expansion by 30 percent; RTL marks around each row, placeholders untouched).
- [ ] **Step 6: Language picker** in the View menu (`menu.view.language`): "Auto (system)" then each offered locale by its own name. Replace `set_lang_de(bool)` with `set_lang(Lang)`; keep `set_lang_de` as a thin wrapper if `moneycraft-web` calls it.
- [ ] **Step 7: `docs/i18n.md`**: table of locales with `machine, unreviewed`, the read date, row counts taken from the test output. Remove the old engine. All five tests pass.

### Task 3: Skins, light/dark, zoom

**Files:**
- Create: `crates/moneycraft-ui/src/skin.rs`; `crates/moneycraft-ui/tests/skin_contrast.rs`
- Modify: `crates/moneycraft-ui/Cargo.toml` (`craft-biz-ui` under `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`, `default-features = false`), `crates/moneycraft-app/src/main.rs`, every module that calls `theme_*`; delete `colors.rs`.

**Interfaces:**
- Produces, in `moneycraft_ui::skin`:
  - `pub struct Palette { pub canvas, pub panel, pub card, pub border, pub text, pub text_dim, pub accent, pub good, pub bad, pub warn, pub info, pub special: Color32 }`
  - `pub fn palette(ctx: &egui::Context) -> Palette` (desktop: mapped from the active `craft_biz_ui::skins::SkinPalette`; wasm: two fixed sets chosen by `ctx.style().visuals.dark_mode`).
  - `pub struct SkinHost` wrapping `skins::SkinState::load("moneycraft")` on desktop: `apply(&self, ctx)`, `toolbar(&mut self, ui)`, `settings_card(&mut self, ui)`, `toggle_daylight(&mut self)`.
- Mapping of the old helpers: `theme_amber -> accent`, `theme_green -> good`, `theme_red -> bad`, `theme_cyan -> info`, `theme_gold -> warn`, `theme_purple -> special`.

- [ ] **Step 1: Failing test** `every_skin_meets_contrast`: for each `SkinId::ALL` and each of `text, text_dim, accent, good, bad, warn, info, special` against `canvas`, `panel` and `card`, WCAG contrast ratio is at least 4.5 (3.0 for `text_dim`). Negative control in the same test: white on `#F5F5F5` must fail the same function.
- [ ] **Step 2: Implement `skin.rs`;** where a skin's own colour fails the ratio, `palette()` darkens or lightens it in steps of 5 percent until it passes (the adjusted colour, not the raw one, is what the test reads).
- [ ] **Step 3: Replace every `theme_*` call and every `Color32::from_rgb` / named colour constant in UI modules** with a `Palette` field. Test `no_hardcoded_colors`: `rg "Color32::(from_rgb|from_gray|RED|GREEN|YELLOW|WHITE|BLACK|LIGHT_|DARK_)" crates/moneycraft-ui/src` matches only `skin.rs` and chart series palettes listed in an allow list inside the test.
- [ ] **Step 4: App shell.** In `moneycraft-app/src/main.rs`: `craft_biz_ui::theme::install_fonts(&cc.egui_ctx)` in the creation closure; `clear_color` returns `visuals.panel_fill.to_normalized_gamma_f32()`; call `SkinHost::apply` each frame; skin controls in the View menu (`menu.view.skin`) and the top bar; Ctrl + mouse wheel zoom through the `craft-biz-ui` wheel-zoom helper, Ctrl+0 resets.
- [ ] **Step 5: Verify by eye.** Run `cargo run -p moneycraft-app -- --screenshot <dir>` (add the flag: renders each workspace headless in the default dark skin and its light partner and writes PNGs). Look at every PNG; fix unreadable text. Gates and wasm check pass.

### Task 4: Welcome screen

**Files:**
- Create: `crates/moneycraft-ui/src/welcome.rs` (about 300 lines), `crates/moneycraft-ui/tests/welcome.rs`
- Modify: `app.rs`, `shell.rs` (Help menu entry `menu.help.welcome` = "Welcome Screen..."), `crates/moneycraft-app/src/main.rs` (`--welcome` flag), `i18n/*.tsv`

**Interfaces:**
- Produces: `pub enum WelcomeAction { None, PlanFinances, TrackHoldings, ExploreMarkets, OpenHelp, Enter }`; `pub struct Readiness { pub ledger_open: Option<usize> /* holdings count, None if the ledger failed to open */, pub feed_last_ok: Option<std::time::Duration> /* age of the last good feed reply */, pub chat_model: String }` with `pub fn pills(&self) -> [(String, bool); 3]`; `pub struct WelcomeState { pub open: bool, pub show_on_startup: bool }` with `draw(&mut self, ctx, &Palette, &Readiness) -> WelcomeAction`.
- Actions map to: `PlanFinances -> ActiveWorkspace::Planner` (until Task 6: `PersonalWealth`), `TrackHoldings -> PortfolioLedger`, `ExploreMarkets -> Terminal`, `OpenHelp -> Help`.
- Preference file: `%LOCALAPPDATA%\moneycraft\welcome_hide.flag` (present means hidden). Not opened under `--smoke`, `--screenshot` or when the UI is embedded (`render_embedded`); `--welcome` forces it open.

- [ ] **Step 1: Failing tests:** `pills_report_missing_things` (default `Readiness` gives three `false` pills whose text says what is missing), `escape_closes`, `card_click_returns_action_and_closes`, `fits_800x600` (kittest at 800x600: all three card buttons are inside the screen rect), `hide_flag_round_trips` (in a temp dir via an injectable base path).
- [ ] **Step 2: Implement** per CRAFT_WELCOME_SCREEN_STANDARD: one identity line with a vector emblem (a coin with a rising line, drawn with `Painter`), three cards, three pills, footer checkbox, Help button, enter button; app dimmed behind; all text through `tl!`, all colours from `Palette`.
- [ ] **Step 3: Wire readiness from real state** each frame the screen is open: ledger from the last `ledger holdings` reply or its error, feed age from the timestamp of the last successful feed reply (store it in `apply_reply`), chat model from the chat dock's setting.
- [ ] **Step 4: Verify.** Tests pass; `--welcome --screenshot` PNGs in dark and light are readable.

### Task 5: Planner core

**Files:**
- Create under `crates/moneycraft-core/src/planner/`: `mod.rs`, `rules.rs`, `rules_at.rs`, `rules_us.rs`, `budget.rs`, `emergency.rs`, `networth.rs`, `goals.rs`, `debt.rs`, `retirement.rs`, `salary_at.rs`, `tax_us.rs`, `savings.rs` (the existing `compute_personal_wealth_projection` moved here unchanged, plus its US twin)
- Create: `crates/moneycraft-core/tests/planner_tests.rs`, `docs/TAX_SOURCES.md`
- Modify: `crates/moneycraft-core/src/lib.rs` (`pub mod planner;`, new `Command` variants and dispatch arms), `crates/moneycraft-mcp/src/main.rs` (tools), `mcpb/manifest.json`

**Interfaces (all in `moneycraft_core::planner`, all types `Serialize + Deserialize + Clone + Debug`):**
- `pub enum Country { At, Us }`, `pub enum Currency { Eur, Usd }`, `Country::currency()`.
- `pub struct Source { pub label: String, pub url: String, pub read_on: String }`
- `pub struct Bracket { pub up_to: Option<f64>, pub rate: f64 }`
- `pub struct AtRules { pub tax_year: u16, pub income_tax: Vec<Bracket>, pub sv_employee_rate: f64, pub sv_ceiling_monthly: f64, pub sv_ceiling_special_yearly: f64, pub special_pay_free: f64, pub special_pay_rates: Vec<Bracket>, pub kest_rate: f64, pub kest_bank_interest_rate: f64, pub abfertigung_rate: f64, pub pension_credit_rate: f64, pub verkehrsabsetzbetrag: f64, pub bauspar_premium_rate: f64, pub bauspar_max_base: f64, pub sources: Vec<Source> }`
- `pub enum FilingStatus { Single, MarriedJoint, HeadOfHousehold }`
- `pub struct UsRules { pub tax_year: u16, pub brackets: BTreeMap<FilingStatus, Vec<Bracket>>, pub standard_deduction: BTreeMap<FilingStatus, f64>, pub ltcg: BTreeMap<FilingStatus, Vec<Bracket>>, pub ss_rate: f64, pub ss_wage_base: f64, pub medicare_rate: f64, pub addl_medicare_rate: f64, pub addl_medicare_threshold: BTreeMap<FilingStatus, f64>, pub k401_limit: f64, pub k401_catchup_50: f64, pub ira_limit: f64, pub ira_catchup_50: f64, pub ss_bend_points: [f64; 2], pub sources: Vec<Source> }`
- `pub fn at_rules(tax_year: u16) -> Option<&'static AtRules>`, `pub fn us_rules(tax_year: u16) -> Option<&'static UsRules>`, `pub fn tax_years(country: Country) -> Vec<u16>`.
- `pub fn budget(input: &BudgetInput) -> BudgetReport`: input `net_income, needs, wants, saving` (monthly); report `savings_rate, leftover, split: [f64; 3], reference_50_30_20: [f64; 3]`.
- `pub fn emergency_fund(input: &EmergencyInput) -> EmergencyReport`: input `monthly_costs, months_wanted, cash_now, monthly_saving`; report `target, gap, months_to_target: Option<u32>`.
- `pub fn net_worth(input: &NetWorthInput) -> NetWorthReport`: input `assets: Vec<Item>, debts: Vec<Item>, previous_total: Option<f64>`; `Item { kind: String, amount: f64 }`; report `total, assets_total, debts_total, by_kind: Vec<(String, f64)>, change: Option<f64>`.
- `pub fn goal(input: &GoalInput) -> GoalReport`: input `target_today, months, start_amount, annual_return, annual_inflation`; report `monthly_needed, target_nominal, already_due: bool`.
- `pub fn debt_payoff(input: &DebtInput) -> DebtReport`: input `debts: Vec<Debt { name, balance, apr, minimum }>, extra_monthly, strategy: Strategy { Avalanche, Snowball }`; report `months: Option<u32>, total_interest, order: Vec<String>, never: Option<f64> /* monthly shortfall */`. Hard stop at 1,200 months.
- `pub fn at_net_salary(gross_monthly: f64, rules: &AtRules) -> AtSalaryReport`: report `net_monthly, net_13th, net_14th, net_yearly, sv_yearly, income_tax_yearly, employer_abfertigung_yearly`.
- `pub fn us_take_home(input: &UsIncomeInput, rules: &UsRules) -> UsTaxReport`: input `gross_yearly, filing, k401_traditional, state_rate`; report `federal_tax, fica, state_tax, net_yearly, marginal_rate, effective_rate`.
- `pub fn retirement(input: &RetirementInput) -> RetirementReport`: input `country, tax_year, age, retire_age, gross_yearly, pot_now, monthly_contribution, employer_match_rate, annual_return, annual_inflation, filing: Option<FilingStatus>, roth: bool`; report `pot_nominal, pot_today, public_pension_yearly_today, yearly_income_today_after_tax, already_due: bool, assumptions: Vec<String>`.
- Commands (serde tag names): `plan.budget`, `plan.emergency`, `plan.networth`, `plan.goal`, `plan.debt`, `plan.salary_at`, `plan.take_home_us`, `plan.retirement`, `plan.rules` (returns the rule table and sources for a country and year). MCP tool names: `finance_plan_budget`, `finance_plan_emergency`, `finance_plan_networth`, `finance_plan_goal`, `finance_plan_debt`, `finance_plan_salary_at`, `finance_plan_take_home_us`, `finance_plan_retirement`, `finance_plan_rules`.

- [ ] **Step 1: Research the rule tables.** For tax years 2026 and 2027 (2027 only where the official page already publishes it), read and record in `docs/TAX_SOURCES.md` (value, URL, read date): AT from bmf.gv.at (Einkommensteuertarif, Absetzbetraege, sonstige Bezuege), sozialversicherung.at or gesundheitskasse.at (Beitragssaetze, Hoechstbeitragsgrundlage), oesterreich.gv.at (KESt, Abfertigung neu 1.53 percent to be confirmed there, Bausparpraemie), pv.at (Pensionskonto Kontoprozentsatz). US from irs.gov (brackets, standard deduction, capital gains thresholds, 401(k)/IRA limits) and ssa.gov (wage base, bend points). A value that cannot be confirmed on an official page is left out and its feature returns `not_implemented` with the reason.
- [ ] **Step 2: Failing tests with closed-form values:**
  - `budget_savings_rate`: income 4000, needs 2000, wants 1200, saving 800 gives `savings_rate == 0.20`, `leftover == 0.0`, `reference_50_30_20 == [2000.0, 1200.0, 800.0]`.
  - `emergency_gap_and_months`: costs 2000, 6 months, cash 3000, saving 500 gives `target 12000`, `gap 9000`, `months_to_target Some(18)`; saving 0 gives `None`.
  - `goal_zero_return_is_straight_division`: target 12000, 24 months, start 0, return 0, inflation 0 gives `monthly_needed == 500.0`.
  - `goal_with_return_matches_annuity_formula`: target 10000, 12 months, return 0.06, inflation 0: `monthly_needed` within 0.01 of `10000 * r / ((1 + r)^12 - 1)` with `r = 0.06 / 12`.
  - `debt_single_loan_matches_amortisation`: balance 1000, APR 0.12, minimum 100, extra 0: months `Some(11)`, total interest within 0.01 of the month-by-month sum computed in the test.
  - `debt_avalanche_pays_highest_rate_first` and `debt_snowball_pays_smallest_balance_first`: `order` asserted for two debts.
  - `networth_totals_and_change`.
  - The four Review Focus tests 1 to 4 named above.
  - `at_net_salary_matches_official_calculator`: three gross values (2,500, 4,000, 8,000 per month) against the net amounts the BMF Brutto-Netto-Rechner gives for the same year and no extras, read during Step 1 and recorded in `docs/TAX_SOURCES.md`; tolerance 1.00 EUR per month.
  - `us_federal_tax_matches_bracket_arithmetic`: three incomes per filing status, expected values computed by hand from the recorded table and written in `docs/TAX_SOURCES.md` beside the working.
  - `every_rule_table_has_sources`: each table has at least one `Source` with an `https://` URL on an official domain (`gv.at`, `sozialversicherung.at`, `gesundheitskasse.at`, `pv.at`, `irs.gov`, `ssa.gov`) and a `read_on` date.
  - `unknown_tax_year_is_an_error_not_a_guess`: `plan.retirement` with year 2019 returns an error naming the available years.
- [ ] **Step 3: Implement** the modules to make them pass. Retirement: pot grows monthly at `annual_return / 12`; `pot_today = pot_nominal / (1 + inflation)^years`; drawdown income is 4 percent of the pot per year (stated in `assumptions`); AT public pension = years to retirement x `pension_credit_rate` x capped contribution base plus nothing for past years unless `pot_now`-independent field `pension_account_now` is given (add it to the input as `Option<f64>`); US Social Security = the bend-point formula on current earnings held flat in today's money (stated in `assumptions`). Withdrawals are taxed: AT private pot at `kest_rate` on gains only; US traditional at ordinary brackets, Roth at zero.
- [ ] **Step 4: Bus, CLI, MCP.** Add the commands and tools; extend `dispatch_tests.rs` with one round trip per command; run the MCP stdio probe (`initialize`, `tools/list`, one `tools/call` of `finance_plan_budget`) and check stdout is pure JSON-RPC.
- [ ] **Step 5: Gates pass; commit per group of at most 10 files.**

### Task 6: Planner workspace UI

**Files:**
- Create in `crates/moneycraft-ui/src/`: `ws_planner.rs` (tab strip, country and tax-year switch, the note line), `planner_budget.rs`, `planner_safety.rs` (emergency fund and debt), `planner_networth.rs`, `planner_goals.rs`, `planner_retirement.rs`, `planner_income.rs` (AT gross-to-net / US take-home), `planner_state.rs`; `crates/moneycraft-ui/tests/planner_ui.rs`
- Modify: `lib.rs` (`ActiveWorkspace::Planner`, first in the nav), `shell.rs`, `ws_wealth.rs` (becomes the Planner's "Savings and inflation" tab; the old nav entry points to it), `welcome.rs`, `i18n/*.tsv`

**Interfaces:**
- Consumes: Task 5 commands through `self.send(Command::Plan..., Reply::Plan...)`; `i18n::money`, `skin::palette`.
- Produces: `pub struct PlannerState { pub country: Country, pub tax_year: u16, pub tab: PlannerTab, inputs and last reports per tool }`, saved on change to `%LOCALAPPDATA%\moneycraft\planner.json` on desktop; not saved in the browser build (recorded in `docs/gaps.md`).
- `pub enum PlannerTab { Overview, Budget, Income, Safety, NetWorth, Goals, Retirement, Savings }`.

- [ ] **Step 1: Failing tests:** `country_switch_changes_currency_and_labels` (switch to `Us`: the rendered tree contains "401(k)" and "$", not "Pensionskonto"; switch to `At`: the reverse), `every_planner_tab_renders_in_every_offered_locale`, `result_shows_tax_year_and_source` (the Income tab's tree contains the tax year and the first source label), `estimate_note_is_always_visible`, `planner_state_round_trips`.
- [ ] **Step 2: Implement.** Layout per tab: inputs on the left in a card, results on the right as KPI tiles plus one chart drawn with the painter (budget: stacked bar against 50/30/20; debt: balance over time; retirement: pot nominal against today's money; net worth: split bar). Overview tab: four tiles (savings rate, emergency months covered, net worth, retirement income) with a "not filled in yet" state each, never a made-up number. Every result recomputes on input change through the bus.
- [ ] **Step 3: Verify by eye** with `--screenshot` in both countries, dark and light, English and German; fix what is unreadable or clipped. Gates and wasm check pass.

### Task 7: Help and the README stack

**Files:**
- Modify: `HELP.md` (seven sections spelled exactly as CRAFT_MENU_BAR_STANDARD 2B.1; read that section first), `README.md` (section order of CRAFT_README_STACK_STANDARD part 3, with the feature matrix), `AGENTS.md`, `CHANGELOG_LATEST.md`, `docs/PRD.md` (merge root `PRD.md` in, leave a one-line pointer at the root), `docs/TIERED_PLAN.md`, `help.rs`
- Create: `CHANGELOG.md` (from git tags and `CHANGELOG_LATEST.md` history), `llms.txt`, `docs/gaps.md`, `docs/TOOLS.md` (generated by a test from the MCP tool list), `docs/ARCHITECTURE.md`, `docs/DEVELOPMENT.md` (pins and revs), `docs/MONEY_BASICS_AT.md`, `docs/MONEY_BASICS_US.md`, `docs/screenshots/*.png` (from `--screenshot`), `craft-gates.toml`, `justfile`
- Move: root `SPEC.md`, `PORTFOLIO_SPEC.md`, `LIVE_TRADING_PLAN.md` into `docs/specs/` with pointers left in README's documentation table. `HANDOVER*.md` files are not touched.

- [ ] **Step 1:** Read CRAFT_MENU_BAR_STANDARD section 2B and SANDRASCHI_TRADE_DRESS before writing.
- [ ] **Step 2:** Write the docs. Money basics pages explain, in plain language with the year and source for each number: AT (Brutto/Netto, 13th and 14th salary, Pensionskonto, Abfertigung neu, KESt, Bausparer, Festgeld), US (take-home pay, 401(k) and match, traditional against Roth, IRA, Social Security, capital gains). Both are shown in the Help Center as extra tabs and are catalog-keyed by section title only; the bodies are English and say so.
- [ ] **Step 3:** Tests: `help_has_seven_sections`, `tools_doc_matches_tool_list`, `readme_feature_matrix_lists_every_workspace`.
- [ ] **Step 4:** `.githooks/commit-msg` must pass without `Docs-Removal-Approved`; if it blocks, content was dropped: restore it.

### Task 8: Gates and paperwork

- [ ] **Step 1:** `just gates` (`uv run python D:/Dev/repos/mcp-central-docs/scripts/craft-gates.py all --app-root . --keep-going`). Fix every failure; a skipped check gets a reason in `craft-gates.toml`.
- [ ] **Step 2:** Run the built exe (`cargo run -p moneycraft-app --release`), open each workspace, switch language and skin once, confirm the welcome screen and its checkbox survive a restart.
- [ ] **Step 3:** Tick `docs/TIERED_PLAN.md`; write `HANDOVER_<date>_<time>_claude_craft-standards-overhaul.md`; session-log entry in `mcp-central-docs/operations/session-log/` with test counts before and after and what is left; plan tick in `CRAFT_CONSOLIDATION_PLAN_2026-11.md`; commit both repos; push; `stig release`.
- [ ] **Step 4:** Ask for verification by a different agent (fleet rule: never verify your own work).
