# MoneyCraft Build Log

## 2026-12-22 -- v0.7.0 (pre-release)

- **Gates** (`scripts/release.ps1`, clean clone, separate `CARGO_TARGET_DIR`): fmt, clippy `-D warnings`, 15 tests passed, 0 failed.
- **Checks on the shipped files**: checksums, MCP `initialize` and `tools/list`, window started and looked at. Silent install, start and uninstall; nothing left behind.
- **Failed first run**: the clone needs `databasecraft` beside it (path dependency).
- **Result**: GitHub release v0.7.0; asset digests on GitHub match the local files.
