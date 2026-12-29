# MoneyCraft architecture

How the code is laid out, how a request travels through it, what is stored and what goes
over the network. Every statement here can be checked in the files named next to it.
For build and test commands see [DEVELOPMENT.md](DEVELOPMENT.md).

MoneyCraft is paper trading only. No crate in this workspace can send a real order: the
only broker venue compiled in is `paper`, and `PlaceOrder` always refuses.

## Crates

The workspace (`Cargo.toml` at the repo root) has seven members.

| Crate | Kind | What it owns |
|---|---|---|
| `crates/moneycraft-feed` | library | Market data: symbol lists, candles, indicators, the data source list, the four network fetchers, the offline price model. |
| `crates/moneycraft-broker` | library | The paper broker: order checks, limits, simulated fills. Depends on `moneycraft-feed`. |
| `crates/moneycraft-core` | library | The `Command` enum and `dispatch` (the command bus), the planner (`src/planner/`), the holdings ledger (`src/ledger.rs`), historic data (`src/history.rs`), bundled skills (`src/skills.rs`), the Stripe billing mirror (`src/stripe.rs`, native only). |
| `crates/moneycraft-mcp` | binary `moneycraft-cli` | The command-line tool (one subcommand per command) and, with `--mcp`, the MCP server on standard input and output. |
| `crates/moneycraft-ui` | library | Every screen (egui), the bridge to the command bus, translations, skins, the welcome screen, the saved planner state. Shared by the desktop app and the browser build. |
| `crates/moneycraft-app` | binary `moneycraft` | The desktop window: reads the start flags, opens the window, runs `MoneyCraftGui` from `moneycraft-ui`. |
| `apps/moneycraft-web` | binary (wasm) | The browser build: the same `MoneyCraftGui` on eframe's web runner. |

Outside the workspace:

- `../databasecraft` (sibling repo, path dependency): `databasecraft-store` gives the SQLite
  store type `DatabaseStore`; `databasecraft-core` is used by the Stripe mirror.
- `craft-i18n` (git dependency, `storytold/craft-libs`): the translation engine.
- `craft-biz-ui` (git dependency, `sandraschi/craft-biz`): skins and fonts, native builds only.

Both git dependencies are pinned to a commit in the root `Cargo.toml`.

## The command bus

`crates/moneycraft-core/src/lib.rs` defines

- `pub enum Command`: one variant per thing the app can do (`Status`, `GetMarketFeed`,
  `Plan`, `LedgerAdd`, `PaperOpenPosition`, `BrokerPlace`, ...). It serializes as
  `{"command": ..., "params": ...}`.
- `pub async fn dispatch(cmd: Command, store: &DatabaseStore) -> serde_json::Value`: one
  `match` over the enum. Every reply is JSON. A failure is a reply with
  `"success": false`, an `error` and often a `hint`; `dispatch` does not return `Err`.

Three callers use it:

- **CLI**: `crates/moneycraft-mcp/src/main.rs` turns each clap subcommand into a
  `Command`, calls `dispatch` and prints the JSON.
- **MCP**: the same file, `run_mcp_stdio`. A `tools/call` request is mapped by tool name
  (for example `finance_plan`) to a `Command` and sent through `dispatch`.
- **Window**: `crates/moneycraft-ui/src/bridge.rs`. `Bridge::submit(cmd, reply)` calls
  `dispatch` and puts the answer in an inbox; the GUI drains the inbox with
  `Bridge::take_ready` at the start of a frame. The terminal, comparison, derivatives,
  news, paper trading, AI, auditor, backtest and ledger screens work this way.

One exception, on purpose: the Planner screens and the wealth simulator do not go through
the bus. Their calculations are pure functions without file or network access, so the UI
calls them directly on every frame and the numbers follow the input as it is typed. The
bus variant `Command::Plan` runs the same functions for the CLI and MCP.

## Data flow: one planner request

Example: Austrian net salary for a gross monthly pay. The result is an estimate for
planning for the tax year shown, not tax advice.

From the window:

1. The Planner's Income tab (`crates/moneycraft-ui/src/ws_planner.rs`) edits
   `PlannerState.at_salary` (`planner_state.rs`).
2. In the same frame it looks up the rule table with `at_rules(year)` and calls
   `at_net_salary(&input, rules)` from `moneycraft_core::planner`.
3. The report struct is drawn. Amounts are formatted by `i18n::money` for the active language.
4. `MoneyCraftGui::render_planner` (`app.rs`) saves the plan to `planner.json` when it
   changed and no mouse button is down.

From MCP:

1. The client writes one JSON-RPC line to the server's standard input:
   `tools/call` with name `finance_plan` and arguments
   `{"topic": "salary", "country": "at", "input": {"gross_monthly": 3500}}`.
2. `run_mcp_stdio` builds `Command::Plan { topic, country, year, input }` and calls `dispatch`.
3. `dispatch` calls `planner::api::run` (`crates/moneycraft-core/src/planner/api.rs`).
   It checks the topic and country, picks the year (the newest table when none is given;
   an unknown year is an error, never a fallback), parses the input and calls the same
   `at_net_salary`.
4. The reply carries the report, the country, the currency, the tax year, the sources and
   the note "Estimate for planning ... Not tax advice." It goes back as one JSON line on
   standard output.

The CLI path is step 2 to 4 with `moneycraft-cli plan salary --country at --json '{...}'`.

The rule tables are in `planner/rules_at.rs` and `planner/rules_us.rs`, one static table
per tax year, each with its list of sources. The quotes behind the figures are in
[TAX_SOURCES_AT.md](TAX_SOURCES_AT.md) and [TAX_SOURCES_US.md](TAX_SOURCES_US.md).

## Where data is stored

| What | Where | Written by |
|---|---|---|
| Holdings ledger | `moneycraft-ledger.db` (SQLite): the file in the working directory if one exists there, otherwise `%LOCALAPPDATA%\moneycraft\` (`ledger::default_ledger_path`), or the file given with `--db` / `db_path` | `ledger::open_ledger_db` in `moneycraft-core`, on every ledger command |
| Planner inputs, country, open tab | `%LOCALAPPDATA%\moneycraft\planner.json` | `planner_state.rs` |
| Language choice | key `lang` in `%LOCALAPPDATA%\moneycraft\settings.json` | `i18n.rs` (`load_setting`, `save_setting`) |
| Skin choice | `%LOCALAPPDATA%\moneycraft\skin.json` | craft-biz-ui `SkinState`, called from `skin.rs` |
| "Do not show the welcome screen" | `%LOCALAPPDATA%\moneycraft\welcome_hide.flag` (the file exists = hidden) | `welcome.rs` |
| Stripe billing mirror | the SQLite file passed as `db_path`, else in memory | `stripe.rs` |

Notes:

- Because the default ledger path is relative, the window and the CLI see the same ledger
  only when they are started from the same folder or given the same `--db` path.
- When `LOCALAPPDATA` is not set, the planner and language files fall back to
  `./moneycraft/`; the welcome flag falls back to `XDG_CONFIG_HOME`.
- The `DatabaseStore` handed to `dispatch` by the desktop binary and the CLI is opened in
  memory (`DatabaseStore::open_in_memory`). `dispatch` does not read it today (the
  parameter is named `_store`); the ledger opens its own file.
- The paper trading account is not stored. Paper commands answer from the offline model.
- `--skin`, `--lang`, `--country`, `--plan-tab` and `--screenshot` runs do not write settings.
- Translations are compiled into the binary; no translation file is read at runtime.

## Network connections

At runtime the only outgoing connections are made by `moneycraft-feed`
(`fetch_candles_with_source`) and, when used, the Stripe mirror. All use HTTPS through
`reqwest` with rustls.

| Source id | Host | When |
|---|---|---|
| `yahoo` | `query1.finance.yahoo.com` | A feed request with source `yahoo` (15-minute delayed quotes); also ledger valuation, whose default source is `yahoo` |
| `binance` | `api.binance.com` | A feed request with source `binance` |
| `hyperliquid` | `api.hyperliquid.xyz` | A feed request with source `hyperliquid` |
| `ecb` | `www.ecb.europa.eu` | A feed request with source `ecb` (daily reference rates) |

- When a command names no source, `dispatch` uses `synthetic`: prices from the offline
  model, no connection.
- When a fetch fails, the reply holds model data with `is_live: false` and a status note
  that says so.
- The news wire, the derivatives screen, the auditor, the backtester, FX conversion and
  the whole planner make no connection.
- The other ids in the data source list (for example `twelve_data`, `polygon_io`) are
  descriptions only; there is no fetch code for them.
- Stripe commands talk to `https://api.stripe.com` (or `STRIPE_API_BASE`) with
  `STRIPE_SECRET_KEY`, or read fixture files when a fixtures folder is given. Details:
  `crates/moneycraft-core/src/stripe.rs`. Not part of the browser build.
- At build time cargo downloads crates and the two git dependencies.

## Ports

MoneyCraft does not listen on any port.

- The MCP server uses standard input and output only.
- `CONTROL_PORT` (14117, `moneycraft-core/src/lib.rs`) is a constant that appears in the
  `Status` reply (with a note that nothing listens on it) and in the About dialog as a
  reserved port. No code binds it.
- The only `TcpListener` in the source is inside a unit test of `stripe.rs` (a throwaway
  local port).
- `apps/moneycraft-web/Trunk.toml` sets `127.0.0.1:11271` for `trunk serve`. That is the
  development web server of the Trunk tool, not part of the app.

## Translations

- Source: `i18n/en.tsv`. Each row is `@id<TAB>stable id<TAB>English text`. Lines starting
  with `#` are comments. Escapes: `\n`, `\t`, `\\`. Placeholders look like `{name}`.
- Other languages: `i18n/de.tsv`, `fr`, `es`, `ja`, `ko`, `zh` (machine translation, not
  reviewed) and two generated pseudo-locales, `en-XA.tsv` and `ar-XB.tsv`, for testing.
- `crates/moneycraft-ui/build.rs` runs at compile time. It turns the English rows into
  the sorted table `EN_ROWS` and embeds every other file with `include_str!` as
  `CRAFT_I18N`. A duplicate id in `en.tsv` is a build error.
- `crates/moneycraft-ui/src/i18n.rs` builds the craft-i18n engine from `CRAFT_I18N` and
  offers `tl!("id")` and `tlf!("id", name = value)`. A row missing in a language shows the
  English text. An id missing from `en.tsv` shows the id itself.
- Language picker: English, German, French and Spanish always; Japanese, Korean and
  Chinese only when CJK fonts were found at startup; the pseudo-locales only when the
  environment variable `MONEYCRAFT_PSEUDO=1` is set.
- The setting is `auto` (follow the system), `en` or a locale code. Numbers, percentages
  and money are formatted for the active language (`i18n::number`, `percent`, `money`).
- `crates/moneycraft-ui/tests/i18n_catalog.rs` checks that every language has every id,
  that placeholders match the English row, and that migrated source files pass ids, not
  literal text.

## Skins

`crates/moneycraft-ui/src/skin.rs`.

- Screens do not choose RGB values for text. They ask `skin::palette(ctx)` for a role:
  accent, good, bad, warn, info, special. Each role colour is adjusted to a contrast of
  at least 4.5:1 on the canvas and on the card of the active skin (`MIN_ROLE_CONTRAST`).
- Native builds: `SkinHost` wraps `craft_biz_ui::skins::SkinState`. The list in
  View > Skin comes from `craft_biz_ui::skins::SkinId::ALL`; the choice is saved in
  `skin.json`. Fonts, including the CJK check, come from `craft_biz_ui::theme`.
- Browser build: craft-biz-ui is not compiled in. `SkinHost` is a plain dark and light pair.
- `crates/moneycraft-ui/tests/skin_contrast.rs` checks every skin against the contrast rule.

## The browser build

`apps/moneycraft-web` runs the same `MoneyCraftGui`. What differs on wasm32
(`apps/moneycraft-web/src/main.rs`, and `cfg(target_arch = "wasm32")` blocks elsewhere):

- **Commands do not block.** `Bridge::submit` starts the command on the page's event loop
  (`spawn_local`). The reply arrives a frame or more later and triggers a repaint. On the
  desktop the command finishes inside `submit`.
- **Storage.** SQLite runs in memory (sqlite-wasm). `persist.rs` writes a snapshot of the
  whole database to IndexedDB (database `moneycraft`) every 3 seconds when it changed and
  when the page is hidden, and loads it at startup. One tab at a time; the last save wins.
- **No settings files.** The planner state lasts for the session, the welcome choice and
  the language are not saved, and there are only the two plain skins.
- **Feeds** are fetched by the browser. A provider that sends no CORS headers fails and
  the app shows model data for that feed.
- **Left out:** the Stripe mirror (the commands answer with an error that says so), the
  CLI and the MCP server.
- **Build needs clang**, because sqlite-wasm compiles C code. See
  [DEVELOPMENT.md](DEVELOPMENT.md).
