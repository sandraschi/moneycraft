use super::*;
use crate::tl;

impl MoneyCraftGui {
    pub(crate) fn render_multi_comparison(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let cyan = theme_cyan(ui);
        let gold = theme_gold(ui);
        let green = theme_green(ui);
        let red = theme_red();
        let purple = theme_purple(ui);
        // Deep orange for the 6th series: readable on white and dark canvas.
        let orange = if ui.visuals().dark_mode {
            Color32::from_rgb(255, 128, 0)
        } else {
            Color32::from_rgb(190, 78, 0)
        };
        let colors = [cyan, gold, green, red, purple, orange];

        ui.heading(egui::RichText::new(tl!("ui.compare.title")).color(amber));
        ui.label(tl!("ui.compare.intro"));

        // Sub-toolbar: Date Ranges & Active Ticker Tags
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(tl!("ui.compare.date_range"))
                    .color(amber)
                    .monospace(),
            );
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Day1,
                    tl!("ui.compare.range_1d"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Day1);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Week1,
                    tl!("ui.compare.range_1w"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Week1);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Month1,
                    tl!("ui.compare.range_1m"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Month1);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Month3,
                    tl!("ui.compare.range_3m"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Month3);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::YearToDate,
                    tl!("ui.compare.range_ytd"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::YearToDate);
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Year1,
                    tl!("ui.compare.range_1y"),
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Year1);
            }

            ui.separator();
            ui.label(tl!("ui.compare.compare_assets"));
            for (idx, sym) in self.comparison_symbols.iter().enumerate() {
                let c = colors[idx % colors.len()];
                ui.colored_label(c, format!("● {sym}"));
            }
        });
        ui.separator();

        let available_size = ui.available_size();
        let chart_height = (available_size.y - 40.0).max(380.0);
        let (response, painter) = ui.allocate_painter(
            Vec2::new(available_size.x, chart_height),
            egui::Sense::hover(),
        );
        let rect = response.rect;

        painter.rect_filled(rect, 4.0, Color32::from_rgb(6, 8, 12));
        painter.rect_stroke(
            rect,
            4.0,
            Stroke::new(1.0, Color32::from_rgb(33, 41, 54)),
            egui::StrokeKind::Inside,
        );

        let Some(ref comp) = self.comparison_data else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                tl!("ui.compare.loading"),
                egui::FontId::proportional(16.0),
                Color32::WHITE,
            );
            return;
        };

        let Some(series_list) = comp["series"].as_array() else {
            return;
        };

        if series_list.is_empty() {
            return;
        }

        let margin_left = 60.0;
        let margin_right = 70.0;
        let top_padding = 24.0;
        let bottom_padding = 24.0;

        let total_w = rect.width() - margin_left - margin_right;
        let main_h = rect.height() - top_padding - bottom_padding;
        let main_top = rect.top() + top_padding;
        let main_bottom = main_top + main_h;

        // Auto-scale normalized percentage returns (e.g. -15% to +25%)
        let mut min_pct = 0.0_f64;
        let mut max_pct = 0.0_f64;

        for s in series_list {
            if let Some(ret_arr) = s["normalized_pct_series"].as_array() {
                for r in ret_arr {
                    if let Some(val) = r.as_f64() {
                        if val > max_pct {
                            max_pct = val;
                        }
                        if val < min_pct {
                            min_pct = val;
                        }
                    }
                }
            }
        }

        let pct_range = (max_pct - min_pct).max(2.0);
        let scaled_min = min_pct - pct_range * 0.1;
        let scaled_max = max_pct + pct_range * 0.1;
        let scaled_range = scaled_max - scaled_min;

        let to_y = |val: f64| -> f32 {
            let norm = ((val - scaled_min) / scaled_range) as f32;
            main_bottom - norm * main_h
        };

        // Baseline (0.0% return dashed line)
        let y_zero = to_y(0.0);
        painter.line_segment(
            [
                Pos2::new(rect.left() + margin_left, y_zero),
                Pos2::new(rect.right() - margin_right, y_zero),
            ],
            Stroke::new(1.2, Color32::from_rgb(100, 115, 140)),
        );
        painter.text(
            Pos2::new(rect.right() - margin_right + 6.0, y_zero),
            egui::Align2::LEFT_CENTER,
            tl!("ui.compare.baseline"),
            egui::FontId::monospace(10.0),
            Color32::from_rgb(180, 190, 210),
        );

        // Horizontal Grid Lines & Percent Labels
        for i in 0..=4 {
            let f = i as f64 / 4.0;
            let val = scaled_min + f * scaled_range;
            let y = to_y(val);

            painter.line_segment(
                [
                    Pos2::new(rect.left() + margin_left, y),
                    Pos2::new(rect.right() - margin_right, y),
                ],
                Stroke::new(0.8, Color32::from_rgb(20, 26, 36)),
            );

            painter.text(
                Pos2::new(rect.right() - margin_right + 6.0, y),
                egui::Align2::LEFT_CENTER,
                format!("{val:+.1}%"),
                egui::FontId::monospace(10.0),
                Color32::from_rgb(140, 150, 165),
            );
        }

        // Draw each stock's normalized percentage line
        for (idx, s) in series_list.iter().enumerate() {
            let sym = s["symbol"].as_str().unwrap_or("");
            let stroke_color = colors[idx % colors.len()];

            if let Some(ret_arr) = s["normalized_pct_series"].as_array() {
                let n = ret_arr.len();
                if n < 2 {
                    continue;
                }
                let step_x = total_w / ((n - 1) as f32);

                let mut prev = None;
                for (b_idx, r) in ret_arr.iter().enumerate() {
                    if let Some(val) = r.as_f64() {
                        let curr = Pos2::new(
                            rect.left() + margin_left + (b_idx as f32) * step_x,
                            to_y(val),
                        );
                        if let Some(p) = prev {
                            painter.line_segment([p, curr], Stroke::new(2.0, stroke_color));
                        }
                        prev = Some(curr);
                    }
                }

                // Tag current final return at line end
                if let Some(last_pos) = prev {
                    let last_val = ret_arr.last().and_then(|v| v.as_f64()).unwrap_or(0.0);
                    painter.text(
                        Pos2::new(last_pos.x + 4.0, last_pos.y),
                        egui::Align2::LEFT_CENTER,
                        format!("{sym} ({last_val:+.1}%)"),
                        egui::FontId::monospace(11.0),
                        stroke_color,
                    );
                }
            }
        }
    }
}
