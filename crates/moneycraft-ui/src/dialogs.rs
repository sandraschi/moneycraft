use super::*;
use crate::{tl, tlf};

// Crate names with versions: proper names, not translated.
const CRATE_TOKIO: &str = "tokio 1.x";
const CRATE_CHRONO: &str = "chrono 0.4";

impl MoneyCraftGui {
    /// Storytold Craft Standard: Render modal/popup dialogs (Help suite & Preferences)
    pub(crate) fn render_dialogs(&mut self, ctx: &egui::Context) {
        let palette = crate::skin::palette(ctx);
        let amber = palette.accent;
        let cyan = palette.info;

        if let Some(dialog) = self.active_dialog {
            match dialog {
                ActiveDialog::CommandPalette => {
                    let mut open = true;
                    egui::Window::new(tl!("dialog.palette.title"))
                        .id(egui::Id::unique("dialog.palette.title"))
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(520.0)
                        .show(ctx, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(tl!("dialog.palette.search"))
                                        .color(amber)
                                        .strong(),
                                );
                                ui.text_edit_singleline(&mut self.command_palette_query);
                            });
                            ui.separator();

                            let q = self.command_palette_query.to_lowercase();
                            let commands: &[(&str, &str, &str)] = &[
                                (
                                    "dialog.palette.cmd_backtest",
                                    "dialog.palette.cmd_backtest_desc",
                                    "cmd_backtest",
                                ),
                                (
                                    "dialog.palette.cmd_audit",
                                    "dialog.palette.cmd_audit_desc",
                                    "cmd_audit",
                                ),
                                (
                                    "dialog.palette.cmd_port",
                                    "dialog.palette.cmd_port_desc",
                                    "cmd_port",
                                ),
                                (
                                    "dialog.palette.cmd_bquant",
                                    "dialog.palette.cmd_bquant_desc",
                                    "cmd_bquant",
                                ),
                                (
                                    "dialog.palette.cmd_wealth",
                                    "dialog.palette.cmd_wealth_desc",
                                    "cmd_wealth",
                                ),
                                (
                                    "dialog.palette.cmd_feed",
                                    "dialog.palette.cmd_feed_desc",
                                    "cmd_feed",
                                ),
                                (
                                    "dialog.palette.cmd_ledger",
                                    "dialog.palette.cmd_ledger_desc",
                                    "cmd_ledger",
                                ),
                                (
                                    "dialog.palette.nav_planner",
                                    "dialog.palette.nav_planner_desc",
                                    "nav_planner",
                                ),
                                (
                                    "dialog.palette.nav_terminal",
                                    "dialog.palette.nav_terminal_desc",
                                    "nav_terminal",
                                ),
                                (
                                    "dialog.palette.nav_wealth",
                                    "dialog.palette.nav_wealth_desc",
                                    "nav_wealth",
                                ),
                                (
                                    "dialog.palette.nav_ledger",
                                    "dialog.palette.nav_ledger_desc",
                                    "nav_ledger",
                                ),
                                (
                                    "dialog.palette.nav_multi",
                                    "dialog.palette.nav_multi_desc",
                                    "nav_multi",
                                ),
                                (
                                    "dialog.palette.nav_crypto",
                                    "dialog.palette.nav_crypto_desc",
                                    "nav_crypto",
                                ),
                                (
                                    "dialog.palette.nav_paper",
                                    "dialog.palette.nav_paper_desc",
                                    "nav_paper",
                                ),
                                (
                                    "dialog.palette.nav_ai",
                                    "dialog.palette.nav_ai_desc",
                                    "nav_ai",
                                ),
                                (
                                    "dialog.palette.nav_honeypot",
                                    "dialog.palette.nav_honeypot_desc",
                                    "nav_honeypot",
                                ),
                                (
                                    "dialog.palette.nav_backtest",
                                    "dialog.palette.nav_backtest_desc",
                                    "nav_backtest",
                                ),
                                (
                                    "dialog.palette.nav_sources",
                                    "dialog.palette.nav_sources_desc",
                                    "nav_sources",
                                ),
                                (
                                    "dialog.palette.chart_candle",
                                    "dialog.palette.chart_candle_desc",
                                    "chart_candle",
                                ),
                                (
                                    "dialog.palette.chart_mountain",
                                    "dialog.palette.chart_mountain_desc",
                                    "chart_mountain",
                                ),
                                (
                                    "dialog.palette.chart_heikin",
                                    "dialog.palette.chart_heikin_desc",
                                    "chart_heikin",
                                ),
                                (
                                    "dialog.palette.view_theme",
                                    "dialog.palette.view_theme_desc",
                                    "view_theme",
                                ),
                                (
                                    "dialog.palette.view_zoom_reset",
                                    "dialog.palette.view_zoom_reset_desc",
                                    "view_zoom_reset",
                                ),
                                ("dialog.palette.tf_1d", "dialog.palette.tf_1d_desc", "tf_1d"),
                                ("dialog.palette.tf_1m", "dialog.palette.tf_1m_desc", "tf_1m"),
                                ("dialog.palette.tf_1y", "dialog.palette.tf_1y_desc", "tf_1y"),
                                (
                                    "dialog.palette.tf_1990",
                                    "dialog.palette.tf_1990_desc",
                                    "tf_1990",
                                ),
                                (
                                    "dialog.palette.help_shortcuts",
                                    "dialog.palette.help_shortcuts_desc",
                                    "help_shortcuts",
                                ),
                                (
                                    "dialog.palette.help_started",
                                    "dialog.palette.help_started_desc",
                                    "help_started",
                                ),
                                (
                                    "dialog.palette.help_usage",
                                    "dialog.palette.help_usage_desc",
                                    "help_usage",
                                ),
                                (
                                    "dialog.palette.help_tips",
                                    "dialog.palette.help_tips_desc",
                                    "help_tips",
                                ),
                                (
                                    "dialog.palette.help_pitfalls",
                                    "dialog.palette.help_pitfalls_desc",
                                    "help_pitfalls",
                                ),
                                (
                                    "dialog.palette.help_planned",
                                    "dialog.palette.help_planned_desc",
                                    "help_planned",
                                ),
                                (
                                    "dialog.palette.help_skills",
                                    "dialog.palette.help_skills_desc",
                                    "help_skills",
                                ),
                                (
                                    "dialog.palette.help_docs",
                                    "dialog.palette.help_docs_desc",
                                    "help_docs",
                                ),
                                (
                                    "dialog.palette.help_licenses",
                                    "dialog.palette.help_licenses_desc",
                                    "help_licenses",
                                ),
                                (
                                    "dialog.palette.help_about",
                                    "dialog.palette.help_about_desc",
                                    "help_about",
                                ),
                                (
                                    "dialog.palette.toggle_chat",
                                    "dialog.palette.toggle_chat_desc",
                                    "toggle_chat",
                                ),
                            ];

                            egui::ScrollArea::vertical()
                                .max_height(280.0)
                                .show(ui, |ui| {
                                    for (name_id, desc_id, action_id) in commands {
                                        let cmd_name = crate::i18n::tl(name_id);
                                        let cmd_desc = crate::i18n::tl(desc_id);
                                        if q.is_empty()
                                            || cmd_name.to_lowercase().contains(&q)
                                            || cmd_desc.to_lowercase().contains(&q)
                                        {
                                            if ui
                                                .button(egui::RichText::new(cmd_name).strong())
                                                .clicked()
                                            {
                                                match *action_id {
                                                    "cmd_backtest" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::Backtester;
                                                        self.run_backtest();
                                                    }
                                                    "cmd_audit" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::HoneypotAuditor;
                                                        self.run_audit();
                                                    }
                                                    "cmd_port" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::AiWorkflows;
                                                        self.ai_mode =
                                                            AiWorkflowMode::MacroStressTest;
                                                        self.run_ai_workflow();
                                                    }
                                                    "cmd_bquant" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::AiWorkflows;
                                                        self.ai_mode = AiWorkflowMode::StrategyGen;
                                                        self.run_ai_workflow();
                                                    }
                                                    "cmd_wealth" => {
                                                        self.run_wealth_simulation();
                                                    }
                                                    "cmd_feed" => {
                                                        self.fetch_market_feed();
                                                        self.fetch_multi_comparison();
                                                        self.fetch_derivatives();
                                                        self.fetch_news_ticker();
                                                    }
                                                    "cmd_ledger" => {
                                                        self.fetch_portfolio();
                                                    }
                                                    "nav_planner" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::Planner;
                                                    }
                                                    "nav_terminal" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::Terminal;
                                                        self.fetch_market_feed();
                                                    }
                                                    "nav_wealth" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::PersonalWealth;
                                                        self.run_wealth_simulation();
                                                    }
                                                    "nav_ledger" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::PortfolioLedger;
                                                        self.fetch_portfolio();
                                                    }
                                                    "nav_multi" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::MultiComparison;
                                                        self.fetch_multi_comparison();
                                                    }
                                                    "nav_crypto" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::CryptoDerivatives;
                                                        self.fetch_derivatives();
                                                    }
                                                    "nav_paper" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::FantasyTrading;
                                                        self.fetch_paper_account();
                                                    }
                                                    "nav_ai" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::AiWorkflows;
                                                    }
                                                    "nav_honeypot" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::HoneypotAuditor;
                                                    }
                                                    "nav_backtest" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::Backtester;
                                                    }
                                                    "nav_sources" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::DataSources;
                                                    }
                                                    "chart_candle" => {
                                                        self.chart_style = ChartStyle::Candlestick;
                                                    }
                                                    "chart_mountain" => {
                                                        self.chart_style = ChartStyle::MountainArea;
                                                    }
                                                    "chart_heikin" => {
                                                        self.chart_style = ChartStyle::HeikinAshi;
                                                    }
                                                    "view_theme" => {
                                                        self.skin.toggle_light();
                                                    }
                                                    "view_zoom_reset" => {
                                                        self.chart_zoom_bars = None;
                                                    }
                                                    "tf_1d" => {
                                                        self.set_date_preset(DateRangePreset::Day1);
                                                    }
                                                    "tf_1m" => {
                                                        self.set_date_preset(
                                                            DateRangePreset::Month1,
                                                        );
                                                    }
                                                    "tf_1y" => {
                                                        self.set_date_preset(
                                                            DateRangePreset::Year1,
                                                        );
                                                    }
                                                    "tf_1990" => {
                                                        self.set_date_preset(
                                                            DateRangePreset::Max1990,
                                                        );
                                                    }
                                                    "help_shortcuts" => {
                                                        self.active_dialog =
                                                            Some(ActiveDialog::KeyboardShortcuts);
                                                        return;
                                                    }
                                                    "help_started" => {
                                                        self.help_tab = HelpTab::GettingStarted;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_usage" => {
                                                        self.help_tab = HelpTab::Usage;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_tips" => {
                                                        self.help_tab = HelpTab::TipsTricks;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_pitfalls" => {
                                                        self.help_tab = HelpTab::PitfallsSafety;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_planned" => {
                                                        self.help_tab = HelpTab::PlannedExtensions;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_skills" => {
                                                        self.help_tab = HelpTab::BundledSkills;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_docs" => {
                                                        self.help_tab = HelpTab::ProjectFiles;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "toggle_chat" => {
                                                        self.chat_dock.open = !self.chat_dock.open;
                                                    }
                                                    "help_licenses" => {
                                                        self.active_dialog =
                                                            Some(ActiveDialog::LicensesNotices);
                                                        return;
                                                    }
                                                    "help_about" => {
                                                        self.active_dialog =
                                                            Some(ActiveDialog::About);
                                                        return;
                                                    }
                                                    _ => {}
                                                }
                                                self.status_message = tlf!(
                                                    "dialog.palette.executed",
                                                    command = cmd_name
                                                );
                                                self.active_dialog = None;
                                            }
                                            ui.label(
                                                egui::RichText::new(cmd_desc)
                                                    .small()
                                                    .color(ui.visuals().weak_text_color()),
                                            );
                                            ui.separator();
                                        }
                                    }
                                });
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::KeyboardShortcuts => {
                    let mut open = true;
                    egui::Window::new(tl!("dialog.shortcuts.title"))
                        .id(egui::Id::unique("dialog.shortcuts.title"))
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(540.0)
                        .show(ctx, |ui| {
                            egui::Grid::new("mc_shortcuts_grid")
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(tl!("dialog.shortcuts.col_shortcut"))
                                            .strong()
                                            .color(amber),
                                    );
                                    ui.label(
                                        egui::RichText::new(tl!("dialog.shortcuts.col_command"))
                                            .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(tl!("dialog.shortcuts.col_category"))
                                            .strong()
                                            .weak(),
                                    );
                                    ui.end_row();

                                    let shortcuts = [
                                        (
                                            "Ctrl/Cmd + K",
                                            "dialog.shortcuts.palette",
                                            "dialog.shortcuts.cat_help",
                                        ),
                                        (
                                            "Ctrl/Cmd + Shift + P",
                                            "dialog.shortcuts.palette_alt",
                                            "dialog.shortcuts.cat_help",
                                        ),
                                        (
                                            "F1",
                                            "dialog.shortcuts.shortcuts",
                                            "dialog.shortcuts.cat_help",
                                        ),
                                        (
                                            "Ctrl/Cmd + /",
                                            "dialog.shortcuts.shortcuts_alt",
                                            "dialog.shortcuts.cat_help",
                                        ),
                                        (
                                            "Ctrl/Cmd + J",
                                            "dialog.shortcuts.chat_dock",
                                            "dialog.shortcuts.cat_window",
                                        ),
                                        (
                                            "Ctrl/Cmd + ,",
                                            "dialog.shortcuts.preferences",
                                            "dialog.shortcuts.cat_edit",
                                        ),
                                        (
                                            "Ctrl/Cmd + N",
                                            "dialog.shortcuts.new_portfolio",
                                            "dialog.shortcuts.cat_file",
                                        ),
                                        (
                                            "Ctrl/Cmd + O",
                                            "dialog.shortcuts.open_ledger",
                                            "dialog.shortcuts.cat_file",
                                        ),
                                        (
                                            "Ctrl/Cmd + S",
                                            "dialog.shortcuts.save_ledger",
                                            "dialog.shortcuts.cat_file",
                                        ),
                                        (
                                            "Ctrl/Cmd + Shift + S",
                                            "dialog.shortcuts.save_ledger_as",
                                            "dialog.shortcuts.cat_file",
                                        ),
                                        (
                                            "Ctrl/Cmd + E",
                                            "dialog.shortcuts.export",
                                            "dialog.shortcuts.cat_file",
                                        ),
                                        (
                                            "Ctrl/Cmd + W",
                                            "dialog.shortcuts.close",
                                            "dialog.shortcuts.cat_file",
                                        ),
                                        (
                                            "Ctrl/Cmd + Q",
                                            "dialog.shortcuts.quit",
                                            "dialog.shortcuts.cat_file",
                                        ),
                                        (
                                            "Ctrl/Cmd + Z",
                                            "dialog.shortcuts.undo",
                                            "dialog.shortcuts.cat_edit",
                                        ),
                                        (
                                            "Ctrl/Cmd + Y",
                                            "dialog.shortcuts.redo",
                                            "dialog.shortcuts.cat_edit",
                                        ),
                                        (
                                            "Ctrl/Cmd + =",
                                            "dialog.shortcuts.zoom_in",
                                            "dialog.shortcuts.cat_view",
                                        ),
                                        (
                                            "Ctrl/Cmd + -",
                                            "dialog.shortcuts.zoom_out",
                                            "dialog.shortcuts.cat_view",
                                        ),
                                        (
                                            "Ctrl/Cmd + 0",
                                            "dialog.shortcuts.zoom_reset",
                                            "dialog.shortcuts.cat_view",
                                        ),
                                        (
                                            "Enter",
                                            "dialog.shortcuts.run_command",
                                            "dialog.shortcuts.cat_trading",
                                        ),
                                    ];

                                    for (sc, name, cat) in &shortcuts {
                                        ui.label(egui::RichText::new(*sc).color(cyan).strong());
                                        ui.label(crate::i18n::tl(name));
                                        ui.label(egui::RichText::new(crate::i18n::tl(cat)).weak());
                                        ui.end_row();
                                    }
                                });
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::ProjectDocs => {
                    let mut open = true;
                    egui::Window::new(tl!("dialog.help.title")).id(egui::Id::unique("dialog.help.title"))
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(true)
                        .default_width(720.0)
                        .default_height(520.0)
                        .show(ctx, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let tabs = [
                                    (HelpTab::GettingStarted, "dialog.help.tab_started"),
                                    (HelpTab::MoneyBasics, "dialog.help.tab_basics"),
                                    (HelpTab::Usage, "dialog.help.tab_usage"),
                                    (HelpTab::TipsTricks, "dialog.help.tab_tips"),
                                    (HelpTab::PitfallsSafety, "dialog.help.tab_pitfalls"),
                                    (HelpTab::PlannedExtensions, "dialog.help.tab_planned"),
                                    (HelpTab::BundledSkills, "dialog.help.tab_skills"),
                                    (HelpTab::ProjectFiles, "dialog.help.tab_files"),
                                    (HelpTab::OtherCrafts, "dialog.help.tab_crafts"),
                                ];
                                for (tab, label) in tabs {
                                    if ui
                                        .selectable_label(
                                            self.help_tab == tab,
                                            crate::i18n::tl(label),
                                        )
                                        .clicked()
                                    {
                                        self.help_tab = tab;
                                    }
                                }
                            });
                            ui.separator();

                            egui::ScrollArea::vertical()
                                .max_height(430.0)
                                .show(ui, |ui| match self.help_tab {
                                    HelpTab::GettingStarted => {
                                        ui.heading(tl!("dialog.help.started_heading"));
                                        ui.label(tl!("dialog.help.started_intro"));
                                        ui.add_space(6.0);
                                        for (step, desc) in [
                                            ("dialog.help.step1", "dialog.help.step1_desc"),
                                            ("dialog.help.step2", "dialog.help.step2_desc"),
                                            ("dialog.help.step3", "dialog.help.step3_desc"),
                                            ("dialog.help.step4", "dialog.help.step4_desc"),
                                            ("dialog.help.step5", "dialog.help.step5_desc"),
                                        ] {
                                            ui.group(|ui| {
                                                ui.label(egui::RichText::new(crate::i18n::tl(step)).strong().color(cyan));
                                                ui.label(crate::i18n::tl(desc));
                                            });
                                        }
                                    }
                                    HelpTab::MoneyBasics => {
                                        ui.heading(tl!("dialog.help.basics_heading"));
                                        ui.label(tl!("dialog.help.basics_intro"));
                                        ui.add_space(6.0);
                                        for (step, desc) in [
                                            ("dialog.help.basics_1", "dialog.help.basics_1_desc"),
                                            ("dialog.help.basics_2", "dialog.help.basics_2_desc"),
                                            ("dialog.help.basics_3", "dialog.help.basics_3_desc"),
                                            ("dialog.help.basics_4", "dialog.help.basics_4_desc"),
                                            ("dialog.help.basics_5", "dialog.help.basics_5_desc"),
                                        ] {
                                            ui.group(|ui| {
                                                ui.label(egui::RichText::new(crate::i18n::tl(step)).strong().color(cyan));
                                                ui.label(crate::i18n::tl(desc));
                                            });
                                        }
                                        ui.add_space(6.0);
                                        for (head, body) in [
                                            ("dialog.help.basics_at_head", "dialog.help.basics_at_body"),
                                            ("dialog.help.basics_us_head", "dialog.help.basics_us_body"),
                                        ] {
                                            ui.group(|ui| {
                                                ui.label(egui::RichText::new(crate::i18n::tl(head)).strong().color(cyan));
                                                ui.label(crate::i18n::tl(body));
                                            });
                                        }
                                        ui.add_space(6.0);
                                        ui.label(egui::RichText::new(tl!("dialog.help.basics_note")).small());
                                    }
                                    HelpTab::Usage => {
                                        ui.heading(tl!("dialog.help.usage_heading"));
                                        ui.label(egui::RichText::new(tl!("dialog.help.usage_gui")).strong());
                                        ui.label(tl!("dialog.help.usage_gui_body"));
                                        ui.add_space(6.0);
                                        ui.label(egui::RichText::new(tl!("dialog.help.usage_cli")).strong());
                                        ui.code("moneycraft-cli status\nmoneycraft-cli universe\nmoneycraft-cli ticker EUR/USD --source yahoo\nmoneycraft-cli compare \"DJIA,SPX,KOSPI\" --bars 60\nmoneycraft-cli ledger-add SAP.DE --side BUY --quantity 10 --price 228 --venue flatex\nmoneycraft-cli ledger-valuation --source yahoo\nmoneycraft-cli broker-place --broker paper AAPL --dry-run");
                                        ui.add_space(6.0);
                                        ui.label(egui::RichText::new(tl!("dialog.help.usage_mcp")).strong());
                                        ui.label(tl!("dialog.help.usage_mcp_body"));
                                    }
                                    HelpTab::TipsTricks => {
                                        ui.heading(tl!("dialog.help.tips_heading"));
                                        for tip in [
                                            "dialog.help.tip_universe",
                                            "dialog.help.tip_dry_run",
                                            "dialog.help.tip_airplane",
                                            "dialog.help.tip_wheel_zoom",
                                            "dialog.help.tip_chat_chips",
                                        ] {
                                            ui.label(crate::i18n::tl(tip));
                                            ui.add_space(3.0);
                                        }
                                    }
                                    HelpTab::PitfallsSafety => {
                                        ui.heading(tl!("dialog.help.pitfalls_heading"));
                                        for pitfall in [
                                            "dialog.help.pitfall_fifo",
                                            "dialog.help.pitfall_currency",
                                            "dialog.help.pitfall_csv",
                                            "dialog.help.pitfall_backup",
                                            "dialog.help.pitfall_paper",
                                            "dialog.help.pitfall_feeds",
                                        ] {
                                            ui.label(crate::i18n::tl(pitfall));
                                            ui.add_space(3.0);
                                        }
                                    }
                                    HelpTab::PlannedExtensions => {
                                        ui.heading(tl!("dialog.help.planned_heading"));
                                        for item in [
                                            "dialog.help.planned_brokers",
                                            "dialog.help.planned_dedup",
                                            "dialog.help.planned_layout",
                                        ] {
                                            ui.label(crate::i18n::tl(item));
                                            ui.add_space(4.0);
                                        }
                                    }
                                    HelpTab::BundledSkills => {
                                        ui.heading(tl!("dialog.help.skills_heading"));
                                        ui.label(tl!("dialog.help.skills_intro"));
                                        ui.add_space(4.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for (idx, skill) in moneycraft_core::skills::SKILLS.iter().enumerate() {
                                                if ui
                                                    .selectable_label(self.selected_skill_idx == idx, skill.name)
                                                    .clicked()
                                                {
                                                    self.selected_skill_idx = idx;
                                                }
                                            }
                                        });
                                        ui.separator();
                                        if let Some(skill) = moneycraft_core::skills::SKILLS.get(self.selected_skill_idx) {
                                            ui.label(egui::RichText::new(tlf!("dialog.help.skill_uri", uri = skill.uri)).small().color(cyan));
                                            ui.label(egui::RichText::new(skill.description).italics());
                                            ui.add_space(6.0);
                                            ui.code(skill.content);
                                        }
                                    }
                                    HelpTab::ProjectFiles => {
                                        ui.heading(tl!("dialog.help.files_heading"));
                                        ui.label(tl!("dialog.help.files_intro"));
                                        ui.separator();
                                        let docs: [(&str, &str); 9] = [
                                            ("HELP.md", "dialog.help.doc_help"),
                                            ("README.md", "dialog.help.doc_readme"),
                                            ("docs/PRD.md", "dialog.help.doc_prd"),
                                            ("docs/TOOLS.md", "dialog.help.doc_tools"),
                                            ("docs/MONEY_BASICS_AT.md, docs/MONEY_BASICS_US.md", "dialog.help.doc_basics"),
                                            ("docs/TAX_SOURCES_AT.md, docs/TAX_SOURCES_US.md", "dialog.help.doc_tax"),
                                            ("PORTFOLIO_SPEC.md", "dialog.help.doc_portfolio_spec"),
                                            ("LIVE_TRADING_PLAN.md", "dialog.help.doc_live_plan"),
                                            ("SPEC.md", "dialog.help.doc_spec"),
                                        ];
                                        for (doc_name, doc_desc) in &docs {
                                            ui.group(|ui| {
                                                ui.label(egui::RichText::new(*doc_name).strong().color(cyan));
                                                ui.label(egui::RichText::new(crate::i18n::tl(doc_desc)).small());
                                            });
                                        }
                                        ui.add_space(6.0);
                                        egui::CollapsingHeader::new(tl!("dialog.help.embedded_help")).id_salt("dialog.help.embedded_help")
                                            .default_open(false)
                                            .show(ui, |ui| {
                                                ui.code(moneycraft_core::skills::HELP_MD);
                                            });
                                    }
                                    HelpTab::OtherCrafts => {
                                        ui.heading(tl!("dialog.help.crafts_heading"));
                                        for (craft, desc) in [
                                            ("databasecraft", "dialog.help.craft_databasecraft"),
                                            ("democraft", "dialog.help.craft_democraft"),
                                            ("codercraft", "dialog.help.craft_codercraft"),
                                            ("calendarcraft", "dialog.help.craft_calendarcraft"),
                                            ("taskcraft", "dialog.help.craft_taskcraft"),
                                        ] {
                                            ui.group(|ui| {
                                                ui.label(egui::RichText::new(craft).strong().color(cyan));
                                                ui.label(crate::i18n::tl(desc));
                                            });
                                        }
                                    }
                                });
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::LicensesNotices => {
                    let mut open = true;
                    egui::Window::new(tl!("dialog.licenses.title"))
                        .id(egui::Id::unique("dialog.licenses.title"))
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(540.0)
                        .show(ctx, |ui| {
                            ui.heading(tl!("dialog.licenses.heading"));
                            ui.separator();
                            ui.label(tlf!(
                                "dialog.licenses.license",
                                license = "MIT OR Apache-2.0"
                            ));
                            ui.label(tl!("dialog.licenses.provenance"));
                            ui.label(tlf!(
                                "dialog.licenses.purity",
                                attribute = "#![forbid(unsafe_code)]"
                            ));
                            ui.label(tl!("dialog.licenses.network"));
                            ui.separator();
                            ui.label(tl!("dialog.licenses.crates_heading"));
                            ui.label(tlf!(
                                "dialog.licenses.crate_egui",
                                name = "eframe / egui 0.37"
                            ));
                            ui.label(tlf!(
                                "dialog.licenses.crate_sqlite",
                                name = "databasecraft / rusqlite 0.40"
                            ));
                            ui.label(tlf!("dialog.licenses.crate_tokio", name = CRATE_TOKIO));
                            ui.label(tlf!(
                                "dialog.licenses.crate_serde",
                                name = "serde / serde_json 1.0"
                            ));
                            ui.label(tlf!("dialog.licenses.crate_chrono", name = CRATE_CHRONO));
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::About => {
                    let mut open = true;
                    egui::Window::new(tl!("dialog.about.title"))
                        .id(egui::Id::unique("dialog.about.title"))
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(460.0)
                        .show(ctx, |ui| {
                            ui.heading(
                                egui::RichText::new(tlf!(
                                    "dialog.about.heading",
                                    version = "0.7.0"
                                ))
                                .color(amber),
                            );
                            ui.label(tl!("dialog.about.tagline"));
                            ui.separator();
                            ui.label(tl!("dialog.about.architecture"));
                            ui.label(tlf!("dialog.about.control_port", port = "14117"));
                            ui.label(tl!("dialog.about.safety"));
                            ui.label(tl!("dialog.about.database"));
                            ui.label(tl!("dialog.about.asset_desks"));
                            ui.separator();
                            ui.label(egui::RichText::new(tl!("dialog.about.credits")).weak());
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::Preferences => {
                    let mut open = true;
                    egui::Window::new(tl!("dialog.prefs.title"))
                        .id(egui::Id::unique("dialog.prefs.title"))
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(460.0)
                        .show(ctx, |ui| {
                            ui.heading(tl!("dialog.prefs.heading"));
                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.label(tl!("dialog.prefs.theme"));
                                let light = self.skin.is_light();
                                if ui
                                    .selectable_label(!light, tl!("dialog.prefs.theme_dark"))
                                    .clicked()
                                {
                                    self.skin.set_light(false);
                                }
                                if ui
                                    .selectable_label(light, tl!("dialog.prefs.theme_light"))
                                    .clicked()
                                {
                                    self.skin.set_light(true);
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label(tl!("menu.view.skin"));
                                self.skin_choices(ui);
                            });
                            ui.horizontal(|ui| {
                                ui.label(tl!("dialog.prefs.data_source"));
                                ui.label(egui::RichText::new(&self.active_data_source).strong());
                            });
                            ui.separator();
                            ui.label(tl!("dialog.prefs.wealth_defaults"));
                            ui.horizontal(|ui| {
                                ui.label(tl!("dialog.prefs.monthly_income"));
                                ui.add(
                                    egui::DragValue::new(
                                        &mut self.wealth_config.monthly_income_eur,
                                    )
                                    .speed(50.0)
                                    .range(0.0..=100000.0),
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label(tl!("dialog.prefs.monthly_costs"));
                                ui.add(
                                    egui::DragValue::new(
                                        &mut self.wealth_config.monthly_living_costs_eur,
                                    )
                                    .speed(50.0)
                                    .range(0.0..=100000.0),
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label(tl!("dialog.prefs.inflation_rate"));
                                ui.add(
                                    egui::DragValue::new(
                                        &mut self.wealth_config.inflation_run_rate_pct,
                                    )
                                    .speed(0.1)
                                    .range(0.0..=30.0),
                                );
                            });
                            if ui.button(tl!("dialog.prefs.recalculate")).clicked() {
                                self.run_wealth_simulation();
                            }
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
            }
        }
    }
}
