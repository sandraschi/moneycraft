//! Pins the workspace screens: every workspace draws for three frames without a
//! panic and puts something on screen. Written before the UI file was split
//! into modules, so the split can be shown to change nothing.

use eframe::egui;
use moneycraft_ui::{ActiveWorkspace, MoneyCraftGui};

const ALL: [ActiveWorkspace; 12] = [
    ActiveWorkspace::Planner,
    ActiveWorkspace::Terminal,
    ActiveWorkspace::DataSources,
    ActiveWorkspace::PersonalWealth,
    ActiveWorkspace::MultiComparison,
    ActiveWorkspace::CryptoDerivatives,
    ActiveWorkspace::FantasyTrading,
    ActiveWorkspace::AiWorkflows,
    ActiveWorkspace::HoneypotAuditor,
    ActiveWorkspace::Backtester,
    ActiveWorkspace::PortfolioLedger,
    ActiveWorkspace::Help,
];

fn input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 800.0),
        )),
        ..Default::default()
    }
}

#[test]
fn every_workspace_renders_three_frames() {
    let mut gui = match MoneyCraftGui::open_embedded() {
        Ok(gui) => gui,
        Err(e) => {
            assert!(e.is_empty(), "could not open the embedded app: {e}");
            return;
        }
    };
    let ctx = egui::Context::default();
    let mut drawn = 0usize;
    for ws in ALL {
        gui.set_workspace(ws);
        let mut shapes = 0usize;
        for _ in 0..3 {
            let mut out = ctx.run_ui(input(), |ui| {
                egui::ScrollArea::both().show(ui, |ui| gui.render_embedded(ui));
            });
            // No renderer here: acknowledge the font texture updates.
            out.textures_delta.clear();
            shapes = out.shapes.len();
        }
        assert!(shapes > 0, "{ws:?} drew nothing");
        drawn += 1;
    }
    assert_eq!(drawn, ALL.len());
}
