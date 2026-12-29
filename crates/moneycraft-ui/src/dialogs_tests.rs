//! A dialog keeps its window id when the language changes, so egui keeps its
//! position and size. Before 2026-12-29 the id came from the translated title.

use crate::{ActiveDialog, MoneyCraftGui};
use eframe::egui;

const DIALOGS: [(ActiveDialog, &str); 6] = [
    (ActiveDialog::CommandPalette, "dialog.palette.title"),
    (ActiveDialog::KeyboardShortcuts, "dialog.shortcuts.title"),
    (ActiveDialog::ProjectDocs, "dialog.help.title"),
    (ActiveDialog::LicensesNotices, "dialog.licenses.title"),
    (ActiveDialog::About, "dialog.about.title"),
    (ActiveDialog::Preferences, "dialog.prefs.title"),
];

fn frame(ctx: &egui::Context, gui: &mut MoneyCraftGui) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 800.0),
        )),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| gui.render_dialogs(ui.ctx()));
    out.textures_delta.clear();
}

#[test]
fn dialogs_keep_their_window_across_a_language_switch() {
    let Ok(mut gui) = MoneyCraftGui::open_embedded() else {
        return;
    };
    for (dialog, key) in DIALOGS {
        let ctx = egui::Context::default();
        let id = egui::Id::unique(key);
        gui.active_dialog = Some(dialog);

        gui.set_language("en");
        frame(&ctx, &mut gui);
        frame(&ctx, &mut gui);
        let english = ctx.memory(|m| m.area_rect(id));
        assert!(english.is_some(), "{key}: no window in English");

        gui.set_language("de");
        frame(&ctx, &mut gui);
        frame(&ctx, &mut gui);
        let german = ctx.memory(|m| m.area_rect(id));
        assert!(german.is_some(), "{key}: the window id changed in German");
        assert_eq!(
            english.map(|r| r.min),
            german.map(|r| r.min),
            "{key}: the window moved with the language"
        );
        assert_eq!(gui.active_dialog, Some(dialog), "{key}: dialog closed");
    }
    gui.set_language("en");
}
