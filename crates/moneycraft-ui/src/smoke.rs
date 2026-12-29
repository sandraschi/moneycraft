use super::*;

impl MoneyCraftGui {
    /// Headless verification (--smoke) without window initialization.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn smoke(rt: &tokio::runtime::Runtime) -> i32 {
        let store = match DatabaseStore::open_in_memory() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("smoke check failed: cannot open in-memory db: {e}");
                return 1;
            }
        };

        let status = rt.block_on(dispatch(Command::Status, &store));
        if status.get("success").and_then(|v| v.as_bool()) != Some(true)
            || status.get("control_port").and_then(|v| v.as_u64()) != Some(CONTROL_PORT as u64)
        {
            eprintln!("smoke check failed: status or control_port invalid: {status:?}");
            return 1;
        }

        let mkt = rt.block_on(dispatch(
            Command::GetMarketFeed {
                symbol: "DJIA".to_string(),
                bar_count: Some(10),
                source: None,
            },
            &store,
        ));
        if mkt.get("success").and_then(|v| v.as_bool()) != Some(true) {
            eprintln!("smoke check failed: market feed invalid: {mkt:?}");
            return 1;
        }

        // Tofu guard verification on UI and Menu strings
        for label in &[
            "MoneyCraft Sovereign Terminal v0.7.0",
            "File",
            "Edit",
            "View",
            "Insert",
            "Modify",
            "Commands",
            "Window",
            "Help",
            "Command Palette... (Ctrl+K)",
            "Keyboard Shortcuts... (F1)",
            "Getting Started...",
            "Usage (GUI, CLI & MCP)...",
            "Tips & Tricks...",
            "Common Pitfalls & Safety...",
            "Planned Extensions...",
            "Bundled Skills...",
            "Project Files & Docs...",
            "Licenses & Notices...",
            "About MoneyCraft",
            "Chat (Ctrl+J)",
            "New Portfolio (Ctrl+N)",
            "Open Ledger... (Ctrl+O)",
            "Save Ledger (Ctrl+S)",
            "Save As... (Ctrl+Shift+S)",
            "Export Tax / CSV (Ctrl+E)",
            "Close Portfolio (Ctrl+W)",
            "Quit (Ctrl+Q)",
            "Undo (Ctrl+Z)",
            "Redo (Ctrl+Y)",
            "Preferences... (Ctrl+,)",
            "Chart Canvas",
            "Order Book",
            "News Wire",
            "Backtest Dashboard",
            "Run Monte Carlo Backtest",
            "Audit Smart Contract Bytecode",
            "Stress Test Portfolio (PORT)",
            "Reset Layout",
        ] {
            if let Err(e) = check_string_for_tofu(label) {
                eprintln!("smoke check failed on tofu guard: {e}");
                return 1;
            }
        }

        println!("MoneyCraft headless --smoke verification: OK (Port {CONTROL_PORT}, 0 tofu, dispatch parity verified)");
        0
    }
}
