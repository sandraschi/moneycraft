# MoneyCraft recipes. Run `just --list` to see them.
# The browser crate (apps/moneycraft-web) is left out of the native recipes;
# `wasm-check` covers it. Details: docs/DEVELOPMENT.md.

set windows-shell := ["pwsh.exe", "-NoLogo", "-NoProfile", "-Command"]

# List the recipes
default:
    @just --list

# Build the native crates (debug)
build:
    cargo build --workspace --exclude moneycraft-web

# Start the desktop app
run:
    cargo run -p moneycraft-app

# Run the tests of the native crates
test:
    cargo test --workspace --exclude moneycraft-web

# Clippy on the native crates, warnings are errors
lint:
    cargo clippy --workspace --all-targets --exclude moneycraft-web -- -D warnings

# Format the source
fmt:
    cargo fmt --all

# Format check, lint and tests: run before a commit
check:
    cargo fmt --all -- --check
    just lint
    just test

# Type-check the browser build (Windows; needs LLVM clang, see docs/DEVELOPMENT.md)
wasm-check:
    if (-not $env:CC_wasm32_unknown_unknown) { $env:CC_wasm32_unknown_unknown = 'C:\Program Files\LLVM\bin\clang.exe' }; if (-not $env:AR_wasm32_unknown_unknown) { $env:AR_wasm32_unknown_unknown = 'C:\Program Files\LLVM\bin\llvm-ar.exe' }; cargo check -p moneycraft-web --target wasm32-unknown-unknown

# Check the commands without a window (exit code 0 when all pass)
smoke:
    cargo run -q -p moneycraft-app -- --smoke

# Run the command-line tool, for example: just cli plan rules --country at
cli *ARGS:
    cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- {{ARGS}}

# Save one PNG of a workspace, for example: just shot shot.png terminal
shot PATH WORKSPACE='planner':
    cargo run -q -p moneycraft-app -- --screenshot "{{PATH}}" --workspace {{WORKSPACE}}
