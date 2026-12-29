use super::*;
use crate::tl;

impl MoneyCraftGui {
    pub fn fetch_market_feed(&mut self) {
        // New data: the zoom window resets (it is a view over the loaded bars).
        self.chart_zoom_bars = None;
        let symbol = self.selected_symbol.clone();
        let bars = self.custom_bar_count;
        let source = self.active_data_source.clone();
        self.send(
            Command::GetMarketFeed {
                symbol: symbol.clone(),
                bar_count: Some(bars),
                source: Some(source.clone()),
            },
            Reply::MarketFeed {
                symbol,
                bars,
                source,
            },
        );
    }

    pub fn fetch_multi_comparison(&mut self) {
        self.send(
            Command::GetMultiSymbolFeed {
                symbols: self.comparison_symbols.clone(),
                bar_count: Some(self.custom_bar_count),
                source: Some(self.active_data_source.clone()),
            },
            Reply::Comparison,
        );
    }

    pub fn set_date_preset(&mut self, preset: DateRangePreset) {
        self.date_preset = preset;
        self.custom_bar_count = match preset {
            DateRangePreset::Day1 => 24,
            DateRangePreset::Week1 => 35,
            DateRangePreset::Month1 => 60,
            DateRangePreset::Month3 => 90,
            DateRangePreset::YearToDate => 120,
            DateRangePreset::Year1 => 180,
            DateRangePreset::Year5 => 240,
            DateRangePreset::Max1990 => 300,
            DateRangePreset::Historic1850 => 350,
            DateRangePreset::AllTime1720 => 400,
        };
        self.fetch_market_feed();
        self.fetch_multi_comparison();
    }

    pub fn fetch_derivatives(&mut self) {
        self.send(
            Command::GetCryptoDerivativesFeed {
                symbol: self.selected_symbol.clone(),
            },
            Reply::Derivatives,
        );
    }

    pub fn fetch_news_ticker(&mut self) {
        self.send(Command::GetNewsTicker, Reply::News);
    }

    pub fn fetch_paper_account(&mut self) {
        self.send(Command::PaperGetAccount, Reply::PaperAccount);
    }

    pub fn open_paper_order(&mut self) {
        self.send(
            Command::PaperOpenPosition {
                symbol: self.selected_symbol.clone(),
                side: self.paper_order_side.clone(),
                order_type: self.paper_order_type.clone(),
                quantity: self.paper_quantity,
                leverage: self.paper_leverage,
                price: None,
            },
            Reply::PaperAction {
                fallback: tl!("ui.status.paper_position_placed"),
            },
        );
    }

    pub fn close_paper_position(&mut self, pos_id: &str) {
        self.send(
            Command::PaperClosePosition {
                position_id: pos_id.to_string(),
            },
            Reply::PaperAction {
                fallback: tl!("ui.status.paper_position_closed"),
            },
        );
    }

    pub fn reset_paper_account(&mut self) {
        self.send(
            Command::PaperResetAccount {
                initial_balance: Some(100_000.0),
            },
            Reply::PaperAction {
                fallback: tl!("ui.status.paper_account_reset"),
            },
        );
    }

    pub fn run_ai_workflow(&mut self) {
        let workflow = match self.ai_mode {
            AiWorkflowMode::StrategyGen => "STRATEGY_GEN",
            AiWorkflowMode::MacroStressTest => "STRESS_TEST",
            AiWorkflowMode::SentimentAlpha => "SENTIMENT_ALPHA",
            AiWorkflowMode::ExecutionRouter => "EXECUTION_ROUTER",
        };
        self.send(
            Command::RunAiWorkflow {
                workflow_type: workflow.to_string(),
                prompt: self.ai_prompt.clone(),
                target_asset: self.selected_symbol.clone(),
            },
            Reply::AiWorkflow { workflow },
        );
    }

    pub fn run_audit(&mut self) {
        self.send(
            Command::AuditContract {
                contract_address: self.audit_address.clone(),
                chain: self.audit_chain.clone(),
            },
            Reply::Audit,
        );
    }

    pub fn run_backtest(&mut self) {
        self.send(
            Command::RunBacktest {
                strategy: self.strategy_name.clone(),
                symbol: self.selected_symbol.clone(),
                initial_capital: self.initial_capital,
            },
            Reply::Backtest,
        );
    }

    pub fn fetch_portfolio(&mut self) {
        // Real personal ledger (shared file with the CLI/MCP tools).
        self.send(
            Command::LedgerValuation {
                source: Some(self.active_data_source.clone()),
                db_path: None,
            },
            Reply::Portfolio,
        );
    }

    pub fn run_wealth_simulation(&mut self) {
        let rep = compute_personal_wealth_projection(&self.wealth_config);
        self.wealth_report = Some(serde_json::to_value(&rep).unwrap_or(Value::Null));
        self.status_message = tl!("ui.status.wealth_recalculated").to_string();
    }
}
