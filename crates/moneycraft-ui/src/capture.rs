//! `--screenshot PATH`: draw the window, save one PNG, close. For the README
//! and for looking at a change without a person at the screen.

use crate::ActiveWorkspace;

/// Seconds to let data load and layouts settle before the picture is taken.
const SETTLE_SECONDS: f64 = 2.5;

impl ActiveWorkspace {
    /// The workspace for a command-line name such as `terminal` or `wealth`.
    pub fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "planner" => Self::Planner,
            "terminal" => Self::Terminal,
            "sources" => Self::DataSources,
            "wealth" => Self::PersonalWealth,
            "compare" => Self::MultiComparison,
            "derivatives" => Self::CryptoDerivatives,
            "paper" => Self::FantasyTrading,
            "ai" => Self::AiWorkflows,
            "auditor" => Self::HoneypotAuditor,
            "backtest" => Self::Backtester,
            "ledger" => Self::PortfolioLedger,
            "help" => Self::Help,
            _ => return None,
        })
    }

    /// Every name [`ActiveWorkspace::from_key`] accepts.
    pub const KEYS: [&'static str; 12] = [
        "planner",
        "terminal",
        "sources",
        "wealth",
        "compare",
        "derivatives",
        "paper",
        "ai",
        "auditor",
        "backtest",
        "ledger",
        "help",
    ];
}

/// One pending screenshot.
pub struct Capture {
    #[cfg(not(target_arch = "wasm32"))]
    path: std::path::PathBuf,
    #[cfg(not(target_arch = "wasm32"))]
    shot: Option<craft_biz_ui::shell::Shot>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Capture {
    pub fn new(path: std::path::PathBuf) -> Self {
        Self { path, shot: None }
    }

    /// Call once a frame, after everything is drawn.
    pub fn tick(&mut self, ctx: &egui::Context) {
        ctx.request_repaint();
        if self.shot.is_none() && ctx.input(|i| i.time) >= SETTLE_SECONDS {
            self.shot = Some(craft_biz_ui::shell::Shot::new(self.path.clone()));
        }
        if let Some(shot) = &mut self.shot {
            shot.tick(ctx);
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Capture {
    /// The browser build takes no screenshots.
    pub fn tick(&mut self, _ctx: &egui::Context) {
        let _ = SETTLE_SECONDS;
    }
}
