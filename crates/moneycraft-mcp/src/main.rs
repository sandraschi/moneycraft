//! MoneyCraft MCP Server & Universal CLI.
//!
//! Follows the MCP 2026-07-28 standard: stdout is 100% JSON-RPC, diagnostics go to stderr.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]
// The tools/list payload is one big json! literal; keep the macro happy.
#![recursion_limit = "256"]

mod cli;
mod cli_run;
mod mcp_call;
mod mcp_server;
mod mcp_tools;

use clap::Parser;
use cli::Cli;
use databasecraft_store::DatabaseStore;
use tokio::runtime::Runtime;

fn main() {
    let cli = Cli::parse();
    let rt = Runtime::new().unwrap_or_else(|e| {
        eprintln!("Failed to create tokio runtime: {e}");
        std::process::exit(1);
    });

    let store = DatabaseStore::open_in_memory().unwrap_or_else(|e| {
        eprintln!("Failed to open in-memory store: {e}");
        std::process::exit(1);
    });

    if cli.mcp {
        mcp_server::run_mcp_stdio(&rt, &store);
        return;
    }

    cli_run::run_command(cli.command, &rt, &store);
}
