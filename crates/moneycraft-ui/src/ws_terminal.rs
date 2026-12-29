use super::*;
use crate::{tl, tlf};

impl MoneyCraftGui {
    pub(crate) fn render_bloomberg_terminal(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();
        let cyan = theme_cyan(ui);
        let gold = theme_gold(ui);
        let purple = theme_purple(ui);

        // Top Toolbar: Data Feed Source Selector & Real/Delayed Status
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(tl!("ui.terminal.feed_source"))
                    .color(amber)
                    .monospace()
                    .strong(),
            );
            let current_source_name = match self.active_data_source.as_str() {
                "binance" => tl!("ui.terminal.current.binance"),
                "hyperliquid" => tl!("ui.terminal.current.hyperliquid"),
                "yahoo" => tl!("ui.terminal.source.yahoo"),
                "ecb" => tl!("ui.terminal.current.ecb"),
                "twelve_data" => tl!("ui.terminal.current.twelve_data"),
                "interactive_brokers" => tl!("ui.terminal.current.ibkr"),
                "polygon_io" => tl!("ui.terminal.current.polygon"),
                "bloomberg_bpipe" => tl!("ui.terminal.current.bloomberg"),
                _ => tl!("ui.terminal.source.synthetic"),
            };

            egui::ComboBox::from_id_salt("feed_source_combo")
                .selected_text(current_source_name)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "synthetic".to_string(),
                            tl!("ui.terminal.source.synthetic"),
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "binance".to_string(),
                            tl!("ui.terminal.source.binance"),
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "hyperliquid".to_string(),
                            tl!("ui.terminal.source.hyperliquid"),
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "yahoo".to_string(),
                            tl!("ui.terminal.source.yahoo"),
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "ecb".to_string(),
                            tl!("ui.terminal.source.ecb"),
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new(tl!("ui.terminal.paid_tiers"))
                            .color(amber)
                            .small(),
                    );
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "twelve_data".to_string(),
                            tl!("ui.terminal.source.twelve_data"),
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "interactive_brokers".to_string(),
                            tl!("ui.terminal.source.ibkr"),
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "polygon_io".to_string(),
                            tl!("ui.terminal.source.polygon"),
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "bloomberg_bpipe".to_string(),
                            tl!("ui.terminal.source.bloomberg"),
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                });

            if let Some(ref mkt) = self.market_data {
                if let Some(note) = mkt["status_note"].as_str() {
                    let is_live = mkt["is_live"].as_bool().unwrap_or(false);
                    let badge_col = if is_live { green } else { gold };
                    ui.colored_label(badge_col, note);
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(tl!("ui.terminal.view_matrix")).clicked() {
                    self.active_workspace = ActiveWorkspace::DataSources;
                }
            });
        });
        ui.separator();

        // Sub-toolbar: Date Ranges, Timeframes, Chart Styles & Overlays
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(tl!("ui.terminal.chart_range"))
                    .color(amber)
                    .monospace(),
            );
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Day1,
                    tl!("ui.terminal.range.day1"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Day1);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Week1,
                    tl!("ui.terminal.range.week1"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Week1);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Month1,
                    tl!("ui.terminal.range.month1"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Month1);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Month3,
                    tl!("ui.terminal.range.month3"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Month3);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::YearToDate,
                    tl!("ui.terminal.range.ytd"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::YearToDate);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Year1,
                    tl!("ui.terminal.range.year1"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Year1);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Year5,
                    tl!("ui.terminal.range.year5"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Year5);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Max1990,
                    tl!("ui.terminal.range.max1990"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Max1990);
                self.show_historic_panics = true;
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Historic1850,
                    tl!("ui.terminal.range.historic1850"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Historic1850);
                self.show_historic_panics = true;
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::AllTime1720,
                    tl!("ui.terminal.range.alltime1720"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::AllTime1720);
                self.show_historic_panics = true;
            }

            ui.separator();
            ui.label(
                egui::RichText::new(tl!("ui.terminal.chart_style"))
                    .color(amber)
                    .monospace(),
            );
            if ui
                .selectable_label(
                    self.chart_style == ChartStyle::Candlestick,
                    tl!("ui.terminal.style.candlestick"),
                )
                .clicked()
            {
                self.chart_style = ChartStyle::Candlestick;
            }
            if ui
                .selectable_label(
                    self.chart_style == ChartStyle::MountainArea,
                    tl!("ui.terminal.style.mountain"),
                )
                .clicked()
            {
                self.chart_style = ChartStyle::MountainArea;
            }
            if ui
                .selectable_label(
                    self.chart_style == ChartStyle::HeikinAshi,
                    tl!("ui.terminal.style.heikin_ashi"),
                )
                .clicked()
            {
                self.chart_style = ChartStyle::HeikinAshi;
            }

            ui.separator();
            ui.label(
                egui::RichText::new(tl!("ui.terminal.overlays"))
                    .color(amber)
                    .monospace(),
            );
            ui.toggle_value(
                &mut self.show_sma20,
                egui::RichText::new(tl!("ui.terminal.overlay.sma20")).color(cyan),
            );
            ui.toggle_value(
                &mut self.show_ema50,
                egui::RichText::new(tl!("ui.terminal.overlay.ema50")).color(gold),
            );
            ui.toggle_value(
                &mut self.show_bollinger,
                egui::RichText::new(tl!("ui.terminal.overlay.bollinger")).color(purple),
            );
            ui.toggle_value(&mut self.show_volume, tl!("ui.terminal.overlay.volume"));
            ui.toggle_value(&mut self.show_rsi, tl!("ui.terminal.overlay.rsi"));
            ui.toggle_value(
                &mut self.show_historic_panics,
                egui::RichText::new(tl!("ui.terminal.overlay.panics")).color(red),
            );
            ui.separator();
            if self.chart_zoom_bars.is_some() {
                ui.label(egui::RichText::new(tl!("ui.terminal.zoomed_hint")).small());
            } else {
                ui.label(
                    egui::RichText::new(tl!("ui.terminal.zoom_hint"))
                        .small()
                        .weak(),
                );
            }
        });
        ui.separator();

        // High-Density Bloomberg Time-Series Graph Area
        let available_size = ui.available_size();
        let chart_height = (available_size.y - 40.0).max(360.0);
        let (response, painter) = ui.allocate_painter(
            Vec2::new(available_size.x, chart_height),
            egui::Sense::hover(),
        );
        let rect = response.rect;

        // Mouse-wheel zoom: local view window over the already-loaded bars.
        // Plain wheel zooms (the terminal chart is NOT inside a ScrollArea,
        // so nothing else competes for the gesture). No refetch - zoom only
        // slices the loaded series; changing symbol/source/range resets it.
        let loaded_bars = self
            .market_data
            .as_ref()
            .and_then(|m| m.get("candles"))
            .and_then(|c| c.as_array())
            .map_or(0, |a| a.len());
        if response.hovered() && loaded_bars > 10 {
            let wheel = ui.input(|i| i.smooth_scroll_delta.y);
            if wheel != 0.0 {
                let cur = self
                    .chart_zoom_bars
                    .unwrap_or(loaded_bars)
                    .clamp(10, loaded_bars);
                let step = (cur / 8).max(2);
                let next = if wheel > 0.0 {
                    cur.saturating_sub(step).max(10)
                } else {
                    (cur + step).min(loaded_bars)
                };
                self.chart_zoom_bars = if next >= loaded_bars {
                    None
                } else {
                    Some(next)
                };
            }
        }

        // Black Obsidian Canvas Background
        painter.rect_filled(rect, 4.0, Color32::from_rgb(6, 8, 12));
        painter.rect_stroke(
            rect,
            4.0,
            Stroke::new(1.0, Color32::from_rgb(33, 41, 54)),
            egui::StrokeKind::Inside,
        );

        let Some(ref mkt) = self.market_data else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                tl!("ui.terminal.no_data"),
                egui::FontId::proportional(16.0),
                Color32::WHITE,
            );
            return;
        };

        let Some(candles) = mkt["candles"].as_array() else {
            return;
        };

        let n = candles.len();
        if n == 0 {
            return;
        }

        // Zoom window: render the last `view_n` of the `n` loaded bars.
        // Every data loop below iterates the full arrays with `.skip(skip)`
        // and maps through `to_x(view_idx)`, so SMA/EMA/BB/RSI/volume stay
        // aligned with the candles. Price auto-scale also uses the view.
        let view_lo = 10.min(n);
        let view_n = self.chart_zoom_bars.unwrap_or(n).clamp(view_lo, n);
        let skip = n.saturating_sub(view_n);
        let n = view_n;

        // Sub-panel boundaries
        let margin_left = 60.0;
        let margin_right = 70.0;
        let top_padding = 24.0;
        let bottom_padding = 20.0;

        let has_vol = self.show_volume;
        let has_rsi = self.show_rsi;
        let rsi_height = if has_rsi { 75.0 } else { 0.0 };
        let vol_height = if has_vol { 60.0 } else { 0.0 };

        let total_w = rect.width() - margin_left - margin_right;
        let main_chart_h =
            rect.height() - top_padding - bottom_padding - rsi_height - vol_height - 16.0;

        let main_top = rect.top() + top_padding;
        let main_bottom = main_top + main_chart_h;

        let vol_top = main_bottom + 8.0;
        let vol_bottom = vol_top + vol_height;

        let rsi_top = if has_vol {
            vol_bottom + 8.0
        } else {
            main_bottom + 8.0
        };
        let rsi_bottom = rsi_top + rsi_height;

        // Calculate min/max price for auto-scaling
        let mut min_price = f64::MAX;
        let mut max_price = f64::MIN;
        let mut max_vol = 0.0;

        for c in candles.iter().skip(skip) {
            let h = c["high"].as_f64().unwrap_or(1.0);
            let l = c["low"].as_f64().unwrap_or(1.0);
            let v = c["volume"].as_f64().unwrap_or(0.0);
            if h > max_price {
                max_price = h;
            }
            if l < min_price {
                min_price = l;
            }
            if v > max_vol {
                max_vol = v;
            }
        }

        // Add 5% padding
        let p_range = (max_price - min_price).max(0.0001);
        let scaled_min = min_price - p_range * 0.05;
        let scaled_max = max_price + p_range * 0.05;
        let scaled_range = scaled_max - scaled_min;

        let to_y = |val: f64| -> f32 {
            let norm = ((val - scaled_min) / scaled_range) as f32;
            main_bottom - norm * main_chart_h
        };

        let step_x = total_w / (n as f32);
        let to_x = |idx: usize| -> f32 { rect.left() + margin_left + (idx as f32 + 0.5) * step_x };

        // Horizontal Grid Lines & Price Labels
        for i in 0..=5 {
            let f = i as f64 / 5.0;
            let val = scaled_min + f * scaled_range;
            let y = to_y(val);

            painter.line_segment(
                [
                    Pos2::new(rect.left() + margin_left, y),
                    Pos2::new(rect.right() - margin_right, y),
                ],
                Stroke::new(0.8, Color32::from_rgb(20, 26, 36)),
            );

            let is_fx = self.selected_symbol.contains("EUR")
                || self.selected_symbol.contains("JPY")
                || self.selected_symbol.contains("GBP")
                || self.selected_symbol.contains("CNY");
            let label = if is_fx {
                if self.selected_symbol.contains("JPY") {
                    format!("{val:.2}")
                } else {
                    format!("{val:.4}")
                }
            } else {
                format!("{val:.2}")
            };

            painter.text(
                Pos2::new(rect.right() - margin_right + 6.0, y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::FontId::monospace(10.0),
                Color32::from_rgb(140, 150, 165),
            );
        }

        // Bollinger Bands Background Ribbon
        if self.show_bollinger {
            if let Some(inds) = mkt.get("indicators") {
                if let (Some(u_arr), Some(l_arr)) =
                    (inds["bb_upper"].as_array(), inds["bb_lower"].as_array())
                {
                    let mut points_upper = Vec::new();
                    let mut points_lower = Vec::new();
                    for idx in 0..n {
                        if let (Some(u), Some(l)) = (
                            u_arr.get(skip + idx).and_then(|v| v.as_f64()),
                            l_arr.get(skip + idx).and_then(|v| v.as_f64()),
                        ) {
                            let x = to_x(idx);
                            points_upper.push(Pos2::new(x, to_y(u)));
                            points_lower.push(Pos2::new(x, to_y(l)));
                        }
                    }
                    if points_upper.len() >= 2 {
                        for i in 0..(points_upper.len() - 1) {
                            let p1 = points_upper[i];
                            let p2 = points_upper[i + 1];
                            let p3 = points_lower[i + 1];
                            let p4 = points_lower[i];
                            painter.add(egui::Shape::convex_polygon(
                                vec![p1, p2, p3, p4],
                                Color32::from_rgba_unmultiplied(179, 136, 255, 20),
                                Stroke::NONE,
                            ));
                            painter.line_segment(
                                [p1, p2],
                                Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(179, 136, 255, 90),
                                ),
                            );
                            painter.line_segment(
                                [p4, p3],
                                Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(179, 136, 255, 90),
                                ),
                            );
                        }
                    }
                }
            }
        }

        // Render Candles / Mountain Chart
        let bar_w = (step_x * 0.7).clamp(2.0, 16.0);

        if self.chart_style == ChartStyle::MountainArea {
            let mut line_points = Vec::with_capacity(n);
            for (idx, c) in candles.iter().skip(skip).enumerate() {
                let close = c["close"].as_f64().unwrap_or(0.0);
                line_points.push(Pos2::new(to_x(idx), to_y(close)));
            }
            if line_points.len() >= 2 {
                for i in 0..(line_points.len() - 1) {
                    let p1 = line_points[i];
                    let p2 = line_points[i + 1];
                    let base1 = Pos2::new(p1.x, main_bottom);
                    let base2 = Pos2::new(p2.x, main_bottom);
                    painter.add(egui::Shape::convex_polygon(
                        vec![p1, p2, base2, base1],
                        Color32::from_rgba_unmultiplied(0, 230, 118, 30),
                        Stroke::NONE,
                    ));
                    painter.line_segment([p1, p2], Stroke::new(2.0, green));
                }
            }
        } else {
            // Candlesticks (Standard or Heikin-Ashi)
            for (idx, c) in candles.iter().skip(skip).enumerate() {
                let x = to_x(idx);
                let open = c["open"].as_f64().unwrap_or(0.0);
                let high = c["high"].as_f64().unwrap_or(0.0);
                let low = c["low"].as_f64().unwrap_or(0.0);
                let close = c["close"].as_f64().unwrap_or(0.0);

                let is_bull = close >= open;
                let candle_color = if is_bull { green } else { red };

                let y_high = to_y(high);
                let y_low = to_y(low);
                let y_open = to_y(open);
                let y_close = to_y(close);

                // Wick
                painter.line_segment(
                    [Pos2::new(x, y_high), Pos2::new(x, y_low)],
                    Stroke::new(1.0, candle_color),
                );

                // Body
                let (top, bot) = if y_open > y_close {
                    (y_close, y_open)
                } else {
                    (y_open, y_close)
                };
                let body_h = (bot - top).max(1.5);
                let candle_rect = Rect::from_center_size(
                    Pos2::new(x, top + body_h * 0.5),
                    Vec2::new(bar_w, body_h),
                );
                painter.rect_filled(candle_rect, 1.0, candle_color);
            }
        }

        // Render SMA 20 Overlay
        if self.show_sma20 {
            if let Some(inds) = mkt.get("indicators") {
                if let Some(arr) = inds["sma_20"].as_array() {
                    let mut prev = None;
                    for (idx, v) in arr.iter().skip(skip).enumerate() {
                        if let Some(val) = v.as_f64() {
                            let curr = Pos2::new(to_x(idx), to_y(val));
                            if let Some(p) = prev {
                                painter.line_segment([p, curr], Stroke::new(1.6, cyan));
                            }
                            prev = Some(curr);
                        }
                    }
                }
            }
        }

        // Render EMA 50 Overlay
        if self.show_ema50 {
            if let Some(inds) = mkt.get("indicators") {
                if let Some(arr) = inds["ema_50"].as_array() {
                    let mut prev = None;
                    for (idx, v) in arr.iter().skip(skip).enumerate() {
                        if let Some(val) = v.as_f64() {
                            let curr = Pos2::new(to_x(idx), to_y(val));
                            if let Some(p) = prev {
                                painter.line_segment([p, curr], Stroke::new(1.6, gold));
                            }
                            prev = Some(curr);
                        }
                    }
                }
            }
        }

        // Volume Profile Sub-Panel
        if has_vol {
            painter.line_segment(
                [
                    Pos2::new(rect.left(), vol_top),
                    Pos2::new(rect.right(), vol_top),
                ],
                Stroke::new(1.0, Color32::from_rgb(25, 32, 44)),
            );
            painter.text(
                Pos2::new(rect.left() + 6.0, vol_top + 4.0),
                egui::Align2::LEFT_TOP,
                tl!("ui.terminal.panel.volume"),
                egui::FontId::monospace(10.0),
                Color32::from_rgb(140, 150, 165),
            );

            let safe_max_vol = max_vol.max(1.0);
            for (idx, c) in candles.iter().skip(skip).enumerate() {
                let x = to_x(idx);
                let v = c["volume"].as_f64().unwrap_or(0.0);
                let open = c["open"].as_f64().unwrap_or(0.0);
                let close = c["close"].as_f64().unwrap_or(0.0);
                let is_bull = close >= open;
                let c_color = if is_bull {
                    Color32::from_rgba_unmultiplied(0, 230, 118, 120)
                } else {
                    Color32::from_rgba_unmultiplied(255, 23, 68, 120)
                };

                let h = ((v / safe_max_vol) as f32 * (vol_height - 6.0)).max(1.0);
                let v_rect = Rect::from_min_max(
                    Pos2::new(x - bar_w * 0.45, vol_bottom - h),
                    Pos2::new(x + bar_w * 0.45, vol_bottom),
                );
                painter.rect_filled(v_rect, 0.5, c_color);
            }
        }

        // Historic Panics Vertical Marker Overlays
        if self.show_historic_panics {
            let panics = moneycraft_core::history::MarketHistory::all_panics();
            // Determine time span based on current date preset
            let (start_year, end_year) = match self.date_preset {
                DateRangePreset::AllTime1720 => (1720.0, 2026.0),
                DateRangePreset::Historic1850 => (1850.0, 2026.0),
                DateRangePreset::Max1990 => (1990.0, 2026.0),
                DateRangePreset::Year5 => (2021.0, 2026.0),
                DateRangePreset::Year1 => (2025.0, 2026.0),
                _ => (2025.0, 2026.0),
            };

            for p in &panics {
                let py = p.year as f64;
                if py >= start_year && py <= end_year {
                    let norm = (py - start_year) / (end_year - start_year);
                    let px = rect.left() + margin_left + (norm as f32) * total_w;

                    // Crimson vertical line with marker flag at top
                    painter.line_segment(
                        [Pos2::new(px, main_top), Pos2::new(px, main_bottom)],
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 23, 68, 160)),
                    );

                    // Panic Badge Banner
                    let badge_rect = Rect::from_min_size(
                        Pos2::new(px - 16.0, main_top + 4.0),
                        Vec2::new(32.0, 14.0),
                    );
                    painter.rect_filled(badge_rect, 2.0, Color32::from_rgb(180, 15, 45));
                    painter.text(
                        badge_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        format!("{}", p.year),
                        egui::FontId::monospace(9.0),
                        Color32::WHITE,
                    );

                    // Hover tooltip trigger if mouse is near vertical marker line
                    if let Some(mouse_pos) = response.hover_pos() {
                        if (mouse_pos.x - px).abs() < 12.0
                            && mouse_pos.y >= main_top
                            && mouse_pos.y <= main_bottom
                        {
                            let tip_w = 340.0;
                            let tip_h = 130.0;
                            let tip_x = (px + 10.0).min(rect.right() - tip_w - 10.0);
                            let tip_rect = Rect::from_min_size(
                                Pos2::new(tip_x, mouse_pos.y.min(main_bottom - tip_h)),
                                Vec2::new(tip_w, tip_h),
                            );

                            painter.rect_filled(
                                tip_rect,
                                4.0,
                                Color32::from_rgba_unmultiplied(15, 18, 26, 245),
                            );
                            painter.rect_stroke(
                                tip_rect,
                                4.0,
                                Stroke::new(1.0, Color32::from_rgb(255, 23, 68)),
                                egui::StrokeKind::Inside,
                            );

                            let tip_txt = tlf!(
                                "ui.terminal.tip.panic",
                                name = p.name,
                                date = p.date_str,
                                drop = format!("{:.1}", p.peak_to_trough_drop_pct),
                                epicenter = p.epicenter,
                                catalyst = p.primary_catalyst,
                                lesson = p.lessons_for_modern_quants
                            );
                            painter.text(
                                Pos2::new(tip_rect.left() + 8.0, tip_rect.top() + 8.0),
                                egui::Align2::LEFT_TOP,
                                tip_txt,
                                egui::FontId::proportional(11.0),
                                Color32::WHITE,
                            );
                        }
                    }
                }
            }
        }

        // RSI 14 Sub-Panel
        if has_rsi {
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rsi_top),
                    Pos2::new(rect.right(), rsi_top),
                ],
                Stroke::new(1.0, Color32::from_rgb(25, 32, 44)),
            );
            painter.text(
                Pos2::new(rect.left() + 6.0, rsi_top + 4.0),
                egui::Align2::LEFT_TOP,
                tl!("ui.terminal.panel.rsi"),
                egui::FontId::monospace(10.0),
                Color32::from_rgb(140, 150, 165),
            );

            // Threshold bands: 70 and 30
            let rsi_to_y = |val: f64| -> f32 {
                let norm = (val as f32) / 100.0;
                rsi_bottom - norm * (rsi_height - 10.0) - 5.0
            };

            let y70 = rsi_to_y(70.0);
            let y30 = rsi_to_y(30.0);
            painter.line_segment(
                [
                    Pos2::new(rect.left() + margin_left, y70),
                    Pos2::new(rect.right() - margin_right, y70),
                ],
                Stroke::new(0.8, Color32::from_rgb(45, 55, 75)),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.left() + margin_left, y30),
                    Pos2::new(rect.right() - margin_right, y30),
                ],
                Stroke::new(0.8, Color32::from_rgb(45, 55, 75)),
            );

            if let Some(inds) = mkt.get("indicators") {
                if let Some(arr) = inds["rsi_14"].as_array() {
                    let mut prev = None;
                    for (idx, v) in arr.iter().skip(skip).enumerate() {
                        if let Some(val) = v.as_f64() {
                            let curr = Pos2::new(to_x(idx), rsi_to_y(val));
                            if let Some(p) = prev {
                                painter.line_segment([p, curr], Stroke::new(1.5, purple));
                            }
                            prev = Some(curr);
                        }
                    }
                }
            }
        }

        // Interactive Crosshair & Floating HUD
        if let Some(mouse_pos) = response.hover_pos() {
            if mouse_pos.x >= rect.left() + margin_left
                && mouse_pos.x <= rect.right() - margin_right
            {
                let hover_x = mouse_pos.x;
                let rel_x = hover_x - (rect.left() + margin_left);
                let bar_idx = ((rel_x / step_x).floor() as usize).min(n.saturating_sub(1));

                // Vertical Crosshair line
                let cross_x = to_x(bar_idx);
                painter.line_segment(
                    [
                        Pos2::new(cross_x, rect.top()),
                        Pos2::new(cross_x, rect.bottom()),
                    ],
                    Stroke::new(1.0, Color32::from_rgb(80, 95, 120)),
                );

                // Horizontal Crosshair line in main chart
                if mouse_pos.y <= main_bottom {
                    painter.line_segment(
                        [
                            Pos2::new(rect.left() + margin_left, mouse_pos.y),
                            Pos2::new(rect.right() - margin_right, mouse_pos.y),
                        ],
                        Stroke::new(1.0, Color32::from_rgb(80, 95, 120)),
                    );
                }

                // Floating HUD Tooltip Card
                if let Some(c) = candles.get(skip + bar_idx) {
                    let o = c["open"].as_f64().unwrap_or(0.0);
                    let h = c["high"].as_f64().unwrap_or(0.0);
                    let l = c["low"].as_f64().unwrap_or(0.0);
                    let cl = c["close"].as_f64().unwrap_or(0.0);
                    let v = c["volume"].as_f64().unwrap_or(0.0);

                    let hud_rect = Rect::from_min_size(
                        Pos2::new(rect.left() + margin_left + 8.0, main_top + 8.0),
                        Vec2::new(260.0, 95.0),
                    );
                    painter.rect_filled(
                        hud_rect,
                        4.0,
                        Color32::from_rgba_unmultiplied(12, 16, 24, 230),
                    );
                    painter.rect_stroke(
                        hud_rect,
                        4.0,
                        Stroke::new(1.0, Color32::from_rgb(45, 55, 75)),
                        egui::StrokeKind::Inside,
                    );

                    let hud_txt = tlf!(
                        "ui.terminal.hud.bar",
                        bar = bar_idx,
                        open = format!("{o:.4}"),
                        high = format!("{h:.4}"),
                        low = format!("{l:.4}"),
                        close = format!("{cl:.4}"),
                        volume = format!("{v:.1}")
                    );
                    painter.text(
                        Pos2::new(hud_rect.left() + 8.0, hud_rect.top() + 8.0),
                        egui::Align2::LEFT_TOP,
                        hud_txt,
                        egui::FontId::monospace(11.0),
                        Color32::WHITE,
                    );
                }
            }
        }
    }
}
