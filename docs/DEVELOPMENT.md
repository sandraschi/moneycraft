# Developing MoneyCraft

How to build, run, test and change MoneyCraft. For how the parts fit together see
[ARCHITECTURE.md](ARCHITECTURE.md). All commands run from the repo root.

## What you need

- **Rust** with cargo (edition 2021). The repo pins no toolchain file. The commands below
  were checked with rustc 1.100.1 on Windows.
- **The sibling repo `databasecraft`**, checked out next to this one, so that
  `../databasecraft/crates/databasecraft-store` and `../databasecraft/crates/databasecraft-core`
  exist. They are path dependencies in the root `Cargo.toml`; without them nothing builds.
- **Network access on the first build**: cargo downloads the crates and two git
  dependencies (`craft-i18n`, `craft-biz-ui`), both pinned to a commit.
- **Optional: `just`** to use the short recipes in the `justfile`.
- **Optional, for the browser build**: the Rust target `wasm32-unknown-unknown`
  (`rustup target add wasm32-unknown-unknown`) and LLVM's clang.
- **PowerShell 7 (`pwsh`)** for the scripts in `scripts/` and for `just` on Windows.

## Build, run, test, lint

| Task | just | cargo |
|---|---|---|
| Build | `just build` | `cargo build --workspace --exclude moneycraft-web` |
| Start the window | `just run` | `cargo run -p moneycraft-app` |
| Tests | `just test` | `cargo test --workspace --exclude moneycraft-web` |
| Lint | `just lint` | `cargo clippy --workspace --all-targets --exclude moneycraft-web -- -D warnings` |
| Format | `just fmt` | `cargo fmt --all` |
| Format check, lint, tests | `just check` | the three above, with `cargo fmt --all -- --check` |
| Commands without a window | `just smoke` | `cargo run -q -p moneycraft-app -- --smoke` |
| Command-line tool | `just cli <args>` | `cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- <args>` |
| Browser build type check | `just wasm-check` | see below |

Notes:

- The lint and test commands leave out `moneycraft-web`; the browser crate is checked
  with the wasm command.
- Clippy runs with `-D warnings`, so a warning fails the lint. The crates also deny
  `unwrap`, `expect`, `panic!`, `todo!` and `unimplemented!` in their own code.
- The smoke run sends a few commands through the command bus with the offline price
  model and prints one line with `verification: OK`; exit code 0 means all passed.
- The MCP server is the same binary: `moneycraft-cli --mcp` (JSON-RPC on standard input
  and output).

Try the CLI (figures are estimates for the tax year in the reply, not tax advice):

```
cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- plan rules --country at
cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- plan salary --country at --json '{"gross_monthly":3500}'
cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- --help
```

The single quotes around the JSON work in bash. In PowerShell, quoting JSON for a native
program differs between versions; if the reply says the input does not fit, check the quoting.

Orders: MoneyCraft is paper trading only. `place-order` always refuses, and
`broker-place` knows only the `paper` venue. Use `--dry-run` with `broker-place` when you
only want the checks.

## The browser build (wasm check)

```
cargo check -p moneycraft-web --target wasm32-unknown-unknown
```

The SQLite build for wasm compiles C code and needs clang. Point cargo at LLVM's tools
with two environment variables before running the command:

```
$env:CC_wasm32_unknown_unknown = 'C:\Program Files\LLVM\bin\clang.exe'
$env:AR_wasm32_unknown_unknown = 'C:\Program Files\LLVM\bin\llvm-ar.exe'
```

`just wasm-check` sets both to these paths when they are not already set. If LLVM is
installed elsewhere, set the variables yourself first.

The full site is built with Trunk from `apps/moneycraft-web` (`trunk serve` or
`trunk build --release`, settings in `Trunk.toml`). Not verified for this document; there
is no `just` recipe for it.

## Start flags of the desktop binary

From `USAGE` in `crates/moneycraft-app/src/main.rs` (`moneycraft --help` prints it):

| Flag | Effect |
|---|---|
| `--smoke` | Check the commands without a window, exit 0 when all pass |
| `--screenshot PATH` | Draw the window, save one PNG to PATH, exit |
| `--workspace NAME` | Start on a workspace: `planner`, `terminal`, `sources`, `wealth`, `compare`, `derivatives`, `paper`, `ai`, `auditor`, `backtest`, `ledger`, `help` |
| `--country CODE` | Start the planner for a country: `at`, `us` |
| `--plan-tab NAME` | Start on a planner tab: `overview`, `income`, `budget`, `safety`, `networth`, `goals`, `savings`, `retirement` |
| `--export-plan PATH` | Write the saved plan as a report to PATH and exit; kinds and needs in [EXPORTS.md](EXPORTS.md) |
| `--designed` | With `--export-plan` and a `.pdf`: the DesignCraft layout |
| `--example` | With `--export-plan`: the worked example, not the saved plan |
| `--welcome` | Open the welcome screen, also when it was turned off |
| `--skin NAME` | Start with a skin for this run (names as in View > Skin) |
| `--lang CODE` | Start in a language for this run: `en`, `de`, `fr`, `es`, `ja`, `ko`, `zh` |
| `-h`, `--help` | Show the usage text |

`--skin`, `--lang`, `--country` and `--plan-tab` change this run only; nothing is saved.
An unknown flag, workspace or skin prints what is allowed and exits with code 2.

## Screenshots

```
cargo run -q -p moneycraft-app -- --screenshot shot.png --workspace planner --country at --plan-tab income --lang de
just shot shot.png terminal
```

- A window opens, the app waits about 2.5 seconds for data and layout to settle
  (`SETTLE_SECONDS` in `crates/moneycraft-ui/src/capture.rs`), saves one PNG and closes.
- With `--screenshot` the planner shows its worked example, not your saved plan, and the
  saved skin is not overwritten.
- `just shot PATH WORKSPACE` takes the workspace as second argument (default `planner`).
  For the other flags use the cargo command.
- The browser build takes no screenshots.

## Adding or changing a UI text

Screens pass ids, not text: `tl!("ui.plan.title")` or `tlf!("ui.welcome.version", version = v)`.

1. **English row.** Add `@id<TAB>your.id<TAB>English text` to `i18n/en.tsv`, or put
   `id<TAB>text` rows in a small file (examples in `i18n/rows/`) and apply it:
   `pwsh -NoProfile -File scripts/set-catalog-rows.ps1 -Code en -RowsFile <file> -Execute`.
   The script replaces an existing id in place, appends a new one, writes a timestamped
   `.bak` of the catalog first, and only reports when `-Execute` is left out.
2. **Other languages.** Do the same with `-Code de`, `fr`, `es`, `ja`, `ko`, `zh` and a
   rows file per language. Keep `{name}` placeholders and `\n` escapes as in the English row.
3. **Pseudo-locales.** After every change to `en.tsv`:
   `pwsh -NoProfile -File scripts/pseudo-locales.ps1 -Execute`. It regenerates
   `i18n/en-XA.tsv` (accented, about 30 percent longer, to show cut-off layouts and text
   that bypasses the catalog) and `i18n/ar-XB.tsv` (a right-to-left marker).
4. **Check a language.** `pwsh -NoProfile -File scripts/check-locale.ps1 -Code de`.
   Read-only. It reports malformed rows, ids missing from or unknown to English,
   duplicates, placeholders or escapes that differ, and rows identical to English (to
   review, not an error). Exit code 1 when it finds a problem.
5. **Use the id** in the screen with `tl!` or `tlf!`.
6. **Run the catalog test.** `cargo test -p moneycraft-ui --test i18n_catalog`. It fails
   when a language lacks an id, when placeholders differ from English, or when a migrated
   source file passes a short literal to a text widget.

The catalogs are compiled into the binary by `crates/moneycraft-ui/build.rs`, so a catalog
change needs a rebuild. To see the pseudo-locales in the language picker, start the app
with the environment variable `MONEYCRAFT_PSEUDO=1`. `scripts/merge-i18n-parts.ps1`
merges row files from `i18n/parts` into `en.tsv`; it was used while screens were moved to
the catalog.

## Adding a tax year

Tax figures are never typed from memory. Each one is read from the issuing authority and
quoted in the sources document first.

1. **Sources.** Add the year to `docs/TAX_SOURCES_AT.md` or `docs/TAX_SOURCES_US.md`:
   the read date, the page, and the quote for every figure. List what was not found.
2. **Rule table.** In `crates/moneycraft-core/src/planner/rules_at.rs` or `rules_us.rs`
   add a `SOURCES_<year>` list and a table for the year (like `AT_2027` / `US_2027`),
   add the year to `AT_YEARS` / `US_YEARS`, and add the arm in `at_rules` / `us_rules`.
   A figure that was not published for the year is not carried over from another year.
3. **Tests.** Add cases with known results to
   `crates/moneycraft-core/tests/planner_at_tests.rs` or `planner_us_tests.rs` (and the
   retirement tests when pension figures changed).
4. **Texts that name the years.** The `finance_plan` tool description in
   `crates/moneycraft-mcp/src/main.rs` names the available years; update it, and the
   user documents that list them.
5. **Check.** `cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- plan rules --country at --year <year>`
   prints the new table with its sources. An unknown year is an error, never a fallback.

The planner screens take their year list from `AT_YEARS` and `US_YEARS`, so the new year
appears in the window without a UI change. Results stay estimates, not tax advice.

## Repo rules

Full text: [AGENTS.md](../AGENTS.md).

- LF line ends and UTF-8 without BOM in every text file; no em dash anywhere.
- One trunk: work on the default branch, leave no agent or WIP branches or stashes; name
  the paths you commit (`git add <path>`, never `git add -A`).
- Documentation is restructured, never deleted, and gets no unverified claims; the
  `.githooks/commit-msg` hook blocks large Markdown removals (never use `--no-verify`).
