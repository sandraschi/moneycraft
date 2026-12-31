//! MoneyCraft desktop app: the terminal from `moneycraft-ui` in a native window.
//! The browser build is `apps/moneycraft-web`; both run the same `MoneyCraftGui`.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]

use databasecraft_store::DatabaseStore;
use eframe::egui;
use moneycraft_ui::{Bridge, MoneyCraftGui};
use std::sync::Arc;

const USAGE: &str = "\
MoneyCraft

Usage: moneycraft [options]

  --smoke              check the commands without a window, exit 0 when all pass
  --screenshot PATH    draw the window maximised, save one PNG to PATH, exit
  --workspace NAME     start on a workspace: planner, terminal, sources, wealth,
                       compare, derivatives, paper, ai, auditor, backtest,
                       ledger, help
  --country CODE       start the planner for a country: at, us, uk
  --plan-tab NAME      start on a planner tab: overview, income, budget, safety,
                       health (USA), loans (USA), networth, goals, savings,
                       retirement, housing; housing:PART opens a part of it
                       (home, moving, buying, rent_or_buy, local, building,
                       inherited)
  --export-plan PATH   write the saved plan as a report to PATH and exit; the ending
                       picks the kind: .html (no other app needed), .pdf and
                       .docx (through WordCraft), .xlsx (through GridCraft),
                       .designcraft (through DesignCraft)
  --designed           with --export-plan and a .pdf: the DesignCraft layout
  --example            with --export-plan: the worked example, not your plan
  --welcome            open the welcome screen, also when it was turned off
  --skin NAME         start with a skin for this run (names as in View > Skin)
  --lang CODE          start in a language for this run (en, de, fr, es, ja, ko, zh)
  -h, --help           show this text

--skin, --lang, --country and --plan-tab change this run only; nothing is saved.
With --screenshot the planner shows its worked example, not your saved plan.";

/// What the command line asked for.
#[derive(Debug, Default, PartialEq)]
struct Args {
    help: bool,
    screenshot: Option<std::path::PathBuf>,
    workspace: Option<moneycraft_ui::ActiveWorkspace>,
    skin: Option<String>,
    language: Option<String>,
    country: Option<String>,
    plan_tab: Option<String>,
    welcome: bool,
    export_plan: Option<std::path::PathBuf>,
    designed: bool,
    example: bool,
}

impl Args {
    fn parse(mut argv: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut args = Self::default();
        while let Some(flag) = argv.next() {
            let mut value = |name: &str| {
                argv.next()
                    .ok_or_else(|| format!("{name} needs a value after it."))
            };
            match flag.as_str() {
                "-h" | "--help" => args.help = true,
                "--smoke" => {}
                "--welcome" => args.welcome = true,
                "--designed" => args.designed = true,
                "--example" => args.example = true,
                "--export-plan" => args.export_plan = Some(value("--export-plan")?.into()),
                "--screenshot" => args.screenshot = Some(value("--screenshot")?.into()),
                "--workspace" => {
                    let name = value("--workspace")?;
                    let found = moneycraft_ui::ActiveWorkspace::from_key(&name);
                    args.workspace = Some(found.ok_or_else(|| {
                        format!(
                            "Unknown workspace '{name}'. Use one of: {}.",
                            moneycraft_ui::ActiveWorkspace::KEYS.join(", ")
                        )
                    })?);
                }
                "--skin" => args.skin = Some(value("--skin")?),
                "--lang" => args.language = Some(value("--lang")?),
                "--country" => args.country = Some(value("--country")?),
                "--plan-tab" => args.plan_tab = Some(value("--plan-tab")?),
                other => return Err(format!("Unknown option '{other}'.")),
            }
        }
        Ok(args)
    }

    /// Applies the options to a freshly built window.
    fn apply(&self, gui: &mut MoneyCraftGui) {
        if let Some(workspace) = self.workspace {
            gui.active_workspace = workspace;
        }
        if self.skin.is_some() || self.screenshot.is_some() {
            // A one-off run must not overwrite the saved skin.
            let saved = gui.skin.key();
            gui.skin = moneycraft_ui::skin::SkinHost::unsaved();
            let wanted = self.skin.clone().unwrap_or(saved);
            if !gui.skin.select(&wanted) {
                let names: Vec<String> = gui.skin.choices().into_iter().map(|c| c.0).collect();
                eprintln!("Unknown skin '{wanted}'. Use one of: {}.", names.join(", "));
                std::process::exit(2);
            }
        }
        if let Err(message) = gui.start_planner(
            self.country.as_deref(),
            self.plan_tab.as_deref(),
            self.screenshot.is_some(),
        ) {
            eprintln!("{message}");
            std::process::exit(2);
        }
        // The welcome screen opens on a plain start, not when a screen was named.
        let named = self.workspace.is_some() || self.plan_tab.is_some() || self.country.is_some();
        if self.welcome {
            gui.welcome.open = true;
        } else if !named && self.screenshot.is_none() {
            gui.welcome.open_on_startup();
        }
        if let Some(path) = &self.screenshot {
            gui.capture = Some(moneycraft_ui::capture::Capture::new(path.clone()));
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    let rt = tokio::runtime::Runtime::new().unwrap_or_else(|e| {
        eprintln!("Failed to create Tokio runtime: {e}");
        std::process::exit(1);
    });

    if std::env::args().any(|a| a == "--smoke") {
        let code = MoneyCraftGui::smoke(&rt);
        std::process::exit(code);
    }

    let args = Args::parse(std::env::args().skip(1)).unwrap_or_else(|message| {
        eprintln!("{message}\n\n{USAGE}");
        std::process::exit(2);
    });
    if args.help {
        println!("{USAGE}");
        return Ok(());
    }
    if let Some(out) = &args.export_plan {
        // No window: the report is written in the chosen language and the
        // program ends.
        let language = args
            .language
            .clone()
            .unwrap_or_else(moneycraft_ui::i18n::load_setting);
        moneycraft_ui::i18n::set_active(&language);
        let result = moneycraft_ui::planner_export::export_to(
            out,
            args.designed,
            args.country.as_deref(),
            args.example,
        );
        match result {
            Ok(()) => {
                println!("wrote {}", out.display());
                return Ok(());
            }
            Err(message) => {
                eprintln!("{message}");
                std::process::exit(1);
            }
        }
    }

    let store = DatabaseStore::open_in_memory().unwrap_or_else(|e| {
        eprintln!("Failed to initialize local SQLite store: {e}");
        std::process::exit(1);
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 880.0])
            .with_min_inner_size([960.0, 600.0])
            // A screenshot shows the whole screen's worth of the app.
            .with_maximized(args.screenshot.is_some())
            .with_title("MoneyCraft"),
        ..Default::default()
    };

    let bridge = Bridge::native(Arc::new(store), Arc::new(rt));
    eframe::run_native(
        "MoneyCraft",
        options,
        Box::new(move |cc| {
            // Fonts and language before the window is built, so its first
            // frame already has the right glyphs and texts.
            let cjk_font = moneycraft_ui::skin::install_fonts(&cc.egui_ctx);
            let language = args
                .language
                .clone()
                .unwrap_or_else(moneycraft_ui::i18n::load_setting);
            moneycraft_ui::i18n::set_active(&language);
            let mut gui = MoneyCraftGui::new(bridge);
            gui.cjk_font = cjk_font;
            args.apply(&mut gui);
            Ok(Box::new(gui))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::Args;

    fn parse(line: &str) -> Result<Args, String> {
        Args::parse(line.split_whitespace().map(str::to_string))
    }

    #[test]
    fn no_options_is_a_normal_start() {
        assert_eq!(parse(""), Ok(Args::default()));
    }

    #[test]
    fn reads_every_option() {
        let args = parse("--screenshot a.png --workspace wealth --skin BaroqueGold --lang de");
        let args = args.unwrap_or_default();
        assert_eq!(args.screenshot, Some("a.png".into()));
        assert_eq!(
            args.workspace,
            Some(moneycraft_ui::ActiveWorkspace::PersonalWealth)
        );
        assert_eq!(args.skin.as_deref(), Some("BaroqueGold"));
        assert_eq!(args.language.as_deref(), Some("de"));
    }

    #[test]
    fn says_what_is_wrong() {
        assert!(parse("--bogus").is_err_and(|m| m.contains("--bogus")));
        assert!(parse("--workspace nowhere").is_err_and(|m| m.contains("terminal")));
        assert!(parse("--screenshot").is_err_and(|m| m.contains("needs a value")));
    }
}
