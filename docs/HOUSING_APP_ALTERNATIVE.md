# Housing planner as a separate craft app - alternative plan

Written: 2026-12-30 (date read from the system clock)
Last reviewed: 2026-12-30
Status: PLANNED ALTERNATIVE. Not chosen. Nothing here is built.

The chosen path is [HOUSING_PLAN.md](HOUSING_PLAN.md): housing inside MoneyCraft. This
document says what a separate app would be, what it would cost, and how to build the
in-app version so that it can be lifted out later without a rewrite.

Slice numbers H1 to H11 refer to HOUSING_PLAN.md. No figure or legal rule is stated here.

## 1. When a separate app is the better home, and when not

| Question | Inside MoneyCraft | Separate app |
| :--- | :--- | :--- |
| Does it need the user's net pay, debts and savings? | Already there, typed once | Must be typed again, or fetched from MoneyCraft |
| Does it make MoneyCraft more worth installing? | Yes: Sandra's stated reason | No, it takes the feature away |
| Shell work (menu bar, help, skins, welcome, installer, i18n skeleton, gates) | None, it exists | All of it again |
| Rule tables to keep current | One place | Shared crate, or two copies that drift |
| Size of the Planner | Grows: an eleventh tab with many sections | Stays as it is |
| People who want housing but not a markets terminal | Get a terminal they do not need | Get a small, focused app |
| Things that are not money: documents, deadlines, viewings, meter readings, renovation tasks | Do not fit a finance planner | Fit |
| More countries and cities | Each one touches the whole Planner | Could add places without a full tax model |
| Fleet admission | Not needed | Admission gate, name approved by Sandra |
| Second repo to maintain, release, translate | No | Yes |

A separate app becomes the better home when at least one of these is true:

1. The housing part grows beyond money: a move checklist, contract dates, meter readings,
   a renovation log, document storage. That is a household tool, not a planner tab.
2. Housing needs places the Planner will not get soon (many cities, many countries), and
   a housing-only place without net pay is acceptable there.
3. The Housing tab has more screens than the rest of the Planner together, and users of
   the Planner say it is in the way.
4. There is real demand from people who do not want MoneyCraft.

It is not the better home while the main value is the link to pay, budget, debts and net
worth, and while one person maintains both. That is the case today.

The admission gate asks for one sentence on why the topic does not fit as a mode of an
existing craft. Today that sentence cannot be written honestly: the topic does fit as a
Planner tab. This is the strongest argument against the separate app for now.

## 2. What the app would be

### Working names (proposals only)

A new craft repo needs a name approved by Sandra in the session log (consolidation plan,
section 7, point 4). None of these is approved.

| Candidate | For | Against |
| :--- | :--- | :--- |
| WohnCraft | Says what it is in Vienna; short | German word, unclear to English speakers |
| HousingCraft | Plain English | Long |
| NestCraft | Friendly | Vague; `nest-protect-mcp` exists in the fleet (a smoke detector server) |
| DwellCraft | Free, English | Unusual word |
| ImmoCraft | Known term in German-speaking countries | Sounds like an estate agent tool, which it is not |

Not usable: HomeCraft. It is Sandra's installed smart-home app (version 0.5.2 in the
menagerie list, source `D:\Dev\repos\homecraft`).

Checked on 2026-12-30: no repo with "wohn", "immo", "hous", "estate", "dwell" or
"habitat" in its name in `D:\Dev\repos`, in `_upstream`, or in the GitHub lists of
`sandraschi` and `storytold`. The signed launcher catalog on the web was not read.

### Scope paragraph (draft for the admission gate)

First release: a desktop app, a CLI and an MCP server that show what a home costs per
month, what moving out costs, what a loan costs and how much loan an income carries, for
Austria (Vienna) and the USA, with every legal figure sourced. It will not list
properties, value them, give legal or tax advice, fetch tariffs or offers, or decide
eligibility for public housing.

Later, and the reason to be a separate app at all: move checklist, contract and notice
dates, meter readings, renovation log.

### What it shares with MoneyCraft, and how

| Shared thing | Where it lives today | How to share | Note |
| :--- | :--- | :--- | :--- |
| Housing calculations | Planned: `moneycraft-core/src/planner/housing/` | Move into a crate of its own | The reason for the directory in the in-app plan |
| Planner helpers (`Source`, `Bracket`, `bracket_tax`, `clean`, `clean_rate`, `Country`, `Currency`) | `planner/mod.rs`, `planner/rules.rs` | A small crate, working name `moneycraft-planner`, split out of `moneycraft-core` | `moneycraft-core` also holds the ledger, the command bus and the Stripe mirror and depends on the feed, the broker and DatabaseCraft. A housing app must not pull those in |
| Net pay (Austria, USA) | `planner/salary_at.rs`, `planner/tax_us.rs`, rule tables | Option A: crate dependency on `moneycraft-planner`. Option B: call `moneycraft-cli plan salary --country at --json ...` when MoneyCraft is installed. Option C: the user types net income | A gives the same numbers without MoneyCraft installed. B is loose but fails when MoneyCraft is missing. C always works and is the fallback |
| Plan data (income, debts) | `%LOCALAPPDATA%\moneycraft\planner.json` | Read-only import, on the user's click | The file format is not a public contract today; it would need a version field first |
| For agents | MCP tool `finance_plan` | The housing app has its own MCP tool; an agent calls both | No coupling in code |
| Translations engine, skins, fonts | `craft-i18n`, `craft-biz-ui` (git dependencies pinned in the root `Cargo.toml`) | The same pinned dependencies | Standard for craft apps |
| Report exports | Being built in MoneyCraft by the coordinator session (`planner/report.rs`, `planner/export.rs`, uncommitted on 2026-12-30) | Not read; if they call installed craft apps by CLI, the housing app can do the same | Open |

Crate dependencies across repos follow what MoneyCraft already does: a path dependency on
a sibling repo (`../databasecraft`) or a git dependency pinned to a commit. `docs/gaps.md`
records that the fleet layers gate already fails on the shared UI crate; a new shared
crate must be checked against that gate before it is created.

## 3. What the craft fleet rules require of a new app

Read on 2026-12-30: `mcp-central-docs/standards/CRAFT_FLEET_RULES.md` (last updated
2026-12-11) and `projects/CRAFT_CONSOLIDATION_PLAN_2026-11.md`, sections 5 to 7. The
standards those files link to (welcome screen, menu bar, i18n, quality gates,
NEW_REPO_BUILD_COMPLETE) were not opened for this plan and must be read before a scaffold.

Admission (consolidation plan section 7; fleet rules section 1):

| Requirement | What it means here |
| :--- | :--- |
| Does not fit as a mode of an existing craft, with one sentence why not | Open; see section 1 |
| Scope paragraph: what the first release does and does not do | Draft in section 2 |
| Day-one scaffold passes NEW_REPO_BUILD_COMPLETE: git, remote, `.gitattributes`, CI, at least 5 domain tests, README feature matrix | Scaffold slice A1 |
| Name approved by Sandra in the session log | Open |
| `craft-gates.toml` and `just gates` from day one | A1 |
| i18n skeleton from the first commit: `i18n/en.tsv`, `en-XA`, `ar-XB`, the pinned `craft-i18n` build step, the macro; no UI string as a literal; the seven fleet locales | A1 |

Ongoing rules that apply:

| Area | Requirement |
| :--- | :--- |
| Coordination | Claim the repo before touching it; one agent per repo; never verify your own work; dated handover files |
| Git | Single trunk; LF only; checkpoint commit before multi-file changes; at most 10 files per commit; no build output committed |
| Releases | Plain executables as assets; pre-release below the test floor (T1: 20 tests, T2: 50 tests), without green CI, or with a reachable `todo!()`; version below 1.0 until T2 and a week of real use by Sandra |
| Honesty | README feature matrix (Implemented, Partial, Planned); `docs/gaps.md`; "Last reviewed" lines; generated tables not hand-edited; unbuilt paths return `not_implemented`; test counts as measured |
| UI | High contrast in both themes; Ctrl + mouse wheel zoom; fonts for all offered locales; menu bar by default; welcome screen on the 3-3-1 pattern (one line of identity, three one-click starter cards, three readiness pills from real checks, remembered "show on startup") |
| UI tests | Render the thing and a reference built another way, compare, with a negative control; no committed golden images |
| Dependencies | Shared crates from `_upstream/craft-libs` before new code (`craft-mcp-server`, `craft-control-protocol`, `craft-menu`, `craft-keymap`, `craft-theme`, `craft-update`, `craft-i18n`), one at a time, pinned; version only in `[workspace.package]` |
| Paperwork | Session-log entry and plan tick in mcp-central-docs after every work block; no em dash anywhere |

A new app also enters the scorecard at a tier (T0 parked or T1 active). That is Sandra's
call, not this plan's.

## 4. Migration path: build inside MoneyCraft, liftable later

Keep these things separate from day one. Each costs little now and saves a rewrite.

| From day one | Why |
| :--- | :--- |
| All housing calculations in `planner/housing/`, one directory | Moves as a unit |
| Housing code uses only `planner::rules`, `clean`, `clean_rate`, `goal`, `savings`; never the ledger, the feed, the broker or `Command` | Those cannot follow it into a small app |
| Housing rule tables in their own files (`housing/rules_at.rs`, `housing/rules_us.rs`), not inside `AtRules` and `UsRules` | Tax tables and housing tables then move apart cleanly |
| Values from other tabs come in as plain input fields (net income, other debts), filled by the UI before the call | The functions do not know the Planner exists |
| One state struct, `HousingState`, in its own file, as one field of `PlannerState` | The saved housing data is one JSON subtree, easy to export |
| UI in `planner_housing*.rs`, using only `planner_ui.rs` helpers, `skin` and the i18n macros | The files can be copied; the helpers are small |
| Catalog ids under one prefix, `ui.plan.house.*` | The rows can be cut out of the TSV files by prefix |
| Own source documents, `docs/HOUSING_SOURCES_*.md` | Move with the code |
| Topic names that do not depend on MoneyCraft (`mortgage`, `rent_vs_buy`, ...) | The same names work in another CLI |
| Tests next to the code, with no fixture from the rest of the Planner | Move with the code |

Lift-out steps, if the decision changes:

1. Split `moneycraft-planner` out of `moneycraft-core` inside the MoneyCraft workspace
   (pure functions and rule tables, serde only). MoneyCraft keeps working; its tests show
   that.
2. Move `planner/housing/` into a crate of its own that depends on `moneycraft-planner`.
3. Pass the admission gate; scaffold the new repo.
4. The new app depends on the two crates; its UI starts from the copied
   `planner_housing*.rs` files.
5. MoneyCraft either keeps a slim Housing tab on the same crate or links to the new app.
   A feature is not shipped in two places with two rule tables.

Steps 1 and 2 are useful without a new app (smaller crates, and they may help with the
layers gate). They can be done when the housing directory exists.

## 5. Effort compared, in slices

In-app plan: 11 slices (H1 to H11), the first of which ships a usable tab.

Separate app: the same 11 feature slices plus these, most of them before the first
feature can ship:

| No. | Extra slice | Needed before |
| :--- | :--- | :--- |
| A0 | Admission: why-not sentence, scope paragraph, name approval | everything |
| A1 | Scaffold: repo, CI, gates, i18n skeleton with nine locale files, 5 domain tests, README matrix | everything |
| A2 | Split `moneycraft-planner` out of `moneycraft-core`; move the housing crate | H1 |
| A3 | App shell: window, menu bar with its eight menus, the five help dialogs, skins, zoom, font check, headless smoke run | H1 |
| A4 | Welcome screen on the 3-3-1 pattern with real readiness checks | first release |
| A5 | CLI and MCP server with its own tool reference | first release |
| A6 | Income bridge: crate call, MoneyCraft CLI call, or typed net income; import of `planner.json` | H1 (typed), H4 (bridge) |
| A7 | Packaging: install script, installer, Claude Desktop bundle, build log | first release |
| A8 | Docs stack: README, HELP, architecture, development, gaps, changelog, screenshots | first release |

Summary:

| | In MoneyCraft | Separate app |
| :--- | :--- | :--- |
| Slices before the first usable feature | 1 (H1) | 5 (A0, A1, A2, A3, then H1), plus A6 in its typed form |
| Slices in total | 11 | 20 |
| Ongoing | One repo, one release, one set of translations | Two of each, plus a shared crate to version |
| Yearly rule updates | One table set | One table set only if the shared crate is used by both; otherwise two |

If the lift-out happens after the in-app slices exist, the extra cost is A0 to A8 once,
and the feature slices are not paid twice, provided the separations in section 4 were
kept.

## 6. Open points

- The why-not sentence for the admission gate (section 1).
- Name (section 2).
- Whether `moneycraft-planner` as a shared crate passes the fleet layers gate.
- Whether a housing-only place without net pay (for example London before the UK is a
  full country in the Planner) is acceptable. If yes, that is the first real argument for
  the separate app.
- Whether non-money features (checklists, dates, meter readings) are wanted at all. If
  not, the separate app has little reason to exist.
