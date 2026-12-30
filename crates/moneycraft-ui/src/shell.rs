use super::*;
use crate::{tl, tlf};

impl eframe::App for MoneyCraftGui {
    /// The window is cleared to the skin's canvas, so no frame of the default
    /// grey shows through while panels are laid out.
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_replies();
        self.skin.apply(ui.ctx());
        crate::skin::wheel_zoom(ui.ctx());

        // Keyboard shortcuts
        ui.input(|i| {
            // Command palette shortcut: Ctrl+K or Ctrl+Shift+P
            if (i.modifiers.command && i.key_pressed(egui::Key::K))
                || (i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::P))
            {
                self.active_dialog = Some(ActiveDialog::CommandPalette);
            }
            // Keyboard shortcuts cheat sheet: F1 or Ctrl+/
            if i.key_pressed(egui::Key::F1)
                || (i.modifiers.command && i.key_pressed(egui::Key::Slash))
            {
                self.active_dialog = Some(ActiveDialog::KeyboardShortcuts);
            }
            // Preferences: Ctrl+,
            if i.modifiers.command && i.key_pressed(egui::Key::Comma) {
                self.active_dialog = Some(ActiveDialog::Preferences);
            }
            // AI Chat Dock: Ctrl+J
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::J) {
                self.chat_dock.open = !self.chat_dock.open;
                self.status_message = if self.chat_dock.open {
                    tl!("ui.shell.status.chat_opened").to_string()
                } else {
                    tl!("ui.shell.status.chat_closed").to_string()
                };
            }
            // File: Ctrl+N (New Portfolio)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::N) {
                self.status_message = tl!("ui.shell.status.file_new").to_string();
            }
            // File: Ctrl+O (Open Ledger)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::O) {
                self.fetch_portfolio();
                self.status_message = tl!("ui.shell.status.file_opened").to_string();
            }
            // File: Ctrl+S (Save Ledger)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::S) {
                self.status_message = tl!("ui.shell.status.file_saved").to_string();
            }
            // File: Ctrl+Shift+S (Save As)
            if i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::S) {
                self.status_message = tl!("ui.shell.status.file_save_as").to_string();
            }
            // File: Ctrl+E (Export Tax / CSV)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::E) {
                self.status_message = tl!("ui.shell.status.file_exported").to_string();
            }
            // File: Ctrl+W (Close)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::W) {
                self.active_workspace = ActiveWorkspace::Terminal;
                self.status_message = tl!("ui.shell.status.file_closed").to_string();
            }
            // File: Ctrl+Q (Quit)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Q) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            // Edit: Ctrl+Z (Undo)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Z) {
                self.status_message = tl!("ui.shell.status.edit_undo").to_string();
            }
            // Edit: Ctrl+Y (Redo)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Y) {
                self.status_message = tl!("ui.shell.status.edit_redo").to_string();
            }
            // View Zoom shortcuts
            if i.modifiers.command
                && (i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus))
            {
                let cur = self.chart_zoom_bars.unwrap_or(self.custom_bar_count);
                self.chart_zoom_bars = Some(cur.saturating_sub(10).max(10));
                self.status_message = tlf!(
                    "ui.shell.status.zoom_in",
                    bars = self.chart_zoom_bars.unwrap_or(self.custom_bar_count)
                );
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Minus) {
                let cur = self.chart_zoom_bars.unwrap_or(self.custom_bar_count);
                self.chart_zoom_bars = Some((cur + 10).min(self.custom_bar_count));
                self.status_message = tlf!(
                    "ui.shell.status.zoom_out",
                    bars = self.chart_zoom_bars.unwrap_or(self.custom_bar_count)
                );
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Num0) {
                self.chart_zoom_bars = None;
                self.status_message = tl!("ui.shell.status.zoom_reset").to_string();
            }
        });

        // The panels, in the order egui lays them out. Do not reorder: each
        // panel takes its space from what the ones before it left.
        self.shell_menu_bar(ui);
        self.shell_desks(ui);
        // The Planner is for personal planning: the market ribbon, the news
        // wire, the command bar and the index list stay out of its way. The
        // language picker moves to the menu bar while they are hidden.
        if self.active_workspace != ActiveWorkspace::Planner {
            self.shell_header(ui);
            self.shell_news_wire(ui);
            self.shell_status_bar(ui);
            self.shell_nav(ui);
        }
        self.shell_central(ui);

        // Modals
        if self.show_auth_modal {
            egui::Window::new(tl!("ui.shell.auth.title"))
                .id(egui::Id::unique("ui.shell.auth.title"))
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.label(tl!("ui.shell.auth.prompt"));
                    ui.horizontal(|ui| {
                        ui.label(tl!("ui.shell.auth.username"));
                        ui.text_edit_singleline(&mut self.auth_input_user);
                    });
                    ui.horizontal(|ui| {
                        ui.label(tl!("ui.shell.auth.password"));
                        ui.text_edit_singleline(&mut self.auth_input_pass);
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button(tl!("ui.shell.auth.authenticate")).clicked() {
                            self.is_authenticated = true;
                            self.auth_username = self.auth_input_user.clone();
                            self.show_auth_modal = false;
                            self.status_message =
                                tlf!("ui.shell.status.signed_in", name = self.auth_username);
                        }
                        if ui.button(tl!("ui.shell.auth.cancel")).clicked() {
                            self.show_auth_modal = false;
                        }
                    });
                });
        }

        if self.show_about_dialog {
            self.show_about_dialog = false;
            self.active_dialog = Some(ActiveDialog::About);
        }

        // Storytold Craft Standard: Render modal/popup dialogs (Help suite & Preferences)
        self.render_dialogs(ui.ctx());
        self.render_welcome(ui.ctx());

        if let Some(capture) = &mut self.capture {
            capture.tick(ui.ctx());
        }
    }
}
