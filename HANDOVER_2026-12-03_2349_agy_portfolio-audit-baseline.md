---
created: 2026-12-03T23:49:00+01:00
agent: agy
model: gemini-4
status: done
tags: [moneycraft, rust, handover, craft-biz, portfolio-audit]
pinned_head: 9219f96
pinned_dirty: 2
---

## What's happening right now
MoneyCraft is at workspace v0.7.0 (branch `master`, GitHub release tag `v0.1.0`) as an offline-first, pure-Rust quantitative finance terminal, personal wealth/inflation simulator, paper-trading sandbox, and local FIFO/LIFO tax ledger (control port 14117, egui 0.37, embeddable `moneycraft-ui` for SMBCraft, NSIS + `.mcpb` packaging). `docs/PRD.md` has been updated to note the current v0.7.0 workspace version.

## Last concrete action
- Audited `Cargo.toml` (v0.7.0), `README.md`, `docs/PRD.md`, `installer/`, and `mcpb/`.
- Updated `docs/PRD.md` in commit `9219f96` to clarify workspace version v0.7.0 vs the earlier v0.3.0 canonical spec pointer. Left pre-existing dirty files (`crates/moneycraft-ui/src/lib.rs` and untracked `moneycraft-ledger.db`) untouched (`pinned_dirty: 2`).

## Next step
Review and commit or clean the pending `crates/moneycraft-ui/src/lib.rs` edit, and cut a GitHub release matching workspace v0.7.0 when ready.

## Blockers
None.

## Open items from earlier handovers
None (first dated handover in this repository).

## Context the next agent needs
- **Replaces:** Bloomberg-style personal terminal / YNAB-style wealth & inflation erosion modeling / paper-trading sandbox / local FIFO/LIFO capital-gains ledger (including Austrian KESt modeling).
- **Deliberate boundaries (not missing features):** **Cannot move real money.** No broker connection, no exchange account, no live order routing (`PlaceOrder` refuses rather than faking a fill; `PaperOpen`/`PaperClose` are fantasy/paper sandbox only; all live feeds are read-only delayed/public endpoints). See `LIVE_TRADING_PLAN.md` for the explicit opt-in fork architecture.
- **Known honest gaps:** GitHub release tag is still `v0.1.0` while workspace is `v0.7.0`; `docs/TOOLS.md` is not generated yet (MCP tool surface lives in `crates/moneycraft-mcp` and `mcpb/manifest.json`); untracked `moneycraft-ledger.db` is present in the working directory.
- **Cross-app embedding:** Exposes `moneycraft-ui` (11 workspaces) embedded in-process inside `smbcraft`.
