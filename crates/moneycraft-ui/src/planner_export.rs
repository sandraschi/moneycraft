//! "Export report" in the Planner: the plan as a web page, and through
//! other installed craft apps as PDF and Word (WordCraft), a workbook
//! (GridCraft) and a designed layout (DesignCraft). The work runs on its
//! own thread; the window stays usable.

use crate::planner_state::PlannerState;
use crate::skin::Palette;
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::export::{export, ExportKind};
use moneycraft_core::planner::Country;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
enum Status {
    #[default]
    Idle,
    Working,
    Done(PathBuf),
    Failed(String),
}

type Shared = Arc<Mutex<Status>>;

/// The status, also after a thread that held it panicked.
fn lock(shared: &Shared) -> std::sync::MutexGuard<'_, Status> {
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn label_id(kind: ExportKind) -> &'static str {
    match kind {
        ExportKind::Html => "ui.plan.export.html",
        ExportKind::Pdf => "ui.plan.export.pdf",
        ExportKind::Word => "ui.plan.export.word",
        ExportKind::Workbook => "ui.plan.export.workbook",
        ExportKind::DesignedPdf => "ui.plan.export.designed",
        ExportKind::DesignFile => "ui.plan.export.design_file",
    }
}

/// `Documents\MoneyCraft`, or the temp folder when there is no home folder.
fn reports_folder() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(|home| PathBuf::from(home).join("Documents"))
        .unwrap_or_else(std::env::temp_dir)
        .join("MoneyCraft")
}

/// The file name of a report: country, date and kind, so that one kind
/// does not overwrite another.
pub fn file_name(country: Country, date: &str, kind: ExportKind) -> String {
    let code = match country {
        Country::At => "at",
        Country::Us => "us",
        Country::Uk => "uk",
    };
    let tail = if kind == ExportKind::DesignedPdf {
        "-designed"
    } else {
        ""
    };
    format!("plan-{code}-{date}{tail}.{}", kind.extension())
}

/// Opens a file with its usual app, or shows it in its folder.
fn open(path: &Path, in_folder: bool) {
    let mut command;
    if cfg!(windows) {
        command = std::process::Command::new("explorer");
        if in_folder {
            command.arg(format!("/select,{}", path.display()));
        } else {
            command.arg(path);
        }
    } else {
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        command = std::process::Command::new(opener);
        let target = if in_folder {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        command.arg(target);
    }
    let _ = command.spawn();
}

/// The button with its menu, for the Planner's header row.
pub(crate) fn menu(ui: &mut Ui, state: &PlannerState) {
    let shared: Shared = ui.data_mut(|data| {
        data.get_temp_mut_or_default::<Shared>(egui::Id::unique("plan_export_status"))
            .clone()
    });
    let working = matches!(*lock(&shared), Status::Working);
    ui.add_enabled_ui(!working, |ui| {
        ui.menu_button(tl!("ui.plan.export.button"), |ui| {
            for kind in ExportKind::ALL {
                let missing = kind.missing();
                let button = ui.add_enabled(
                    missing.is_none(),
                    egui::Button::new(crate::i18n::tl(label_id(kind))),
                );
                if let Some(helper) = missing {
                    button.on_disabled_hover_text(tlf!(
                        "ui.plan.export.missing",
                        app = helper.name()
                    ));
                } else if button.clicked() {
                    ui.close();
                    start(ui.ctx().clone(), shared.clone(), state, kind);
                }
            }
            ui.separator();
            ui.label(RichText::new(tl!("ui.plan.export.hint")).weak().small());
        });
    });
}

fn start(ctx: egui::Context, shared: Shared, state: &PlannerState, kind: ExportKind) {
    // The report is built here, in the window's language; only the file
    // writing leaves this thread.
    let report = crate::planner_report::build(state);
    let date = crate::planner_report::today().unwrap_or_else(|| "UNKNOWN-DATE".to_string());
    let out = reports_folder().join(file_name(state.country, &date, kind));
    *lock(&shared) = Status::Working;
    std::thread::spawn(move || {
        let result = match export(&report, kind, &out) {
            Ok(()) => Status::Done(out),
            Err(error) => Status::Failed(error.to_string()),
        };
        *lock(&shared) = result;
        ctx.request_repaint();
    });
}

/// One line under the header: working, saved (with buttons to open the
/// file or its folder) or failed. Nothing before the first export.
pub(crate) fn status_line(ui: &mut Ui, pal: &Palette) {
    let shared: Shared = ui.data_mut(|data| {
        data.get_temp_mut_or_default::<Shared>(egui::Id::unique("plan_export_status"))
            .clone()
    });
    let status = lock(&shared).clone();
    match status {
        Status::Idle => {}
        Status::Working => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tl!("ui.plan.export.working"));
            });
        }
        Status::Done(path) => {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tlf!("ui.plan.export.done", path = path.display()))
                        .color(pal.good),
                );
                if ui.button(tl!("ui.plan.export.open")).clicked() {
                    open(&path, false);
                }
                if ui.button(tl!("ui.plan.export.folder")).clicked() {
                    open(&path, true);
                }
            });
        }
        Status::Failed(error) => {
            ui.label(
                RichText::new(tlf!("ui.plan.export.failed", error = error))
                    .color(pal.bad)
                    .strong(),
            );
        }
    }
}

/// Command line: writes the saved plan (or the worked example) to `out`.
/// The file name's ending picks the kind; `designed` asks for the
/// DesignCraft layout when the ending is `.pdf`.
pub fn export_to(
    out: &Path,
    designed: bool,
    country: Option<&str>,
    example: bool,
) -> Result<(), String> {
    let kind = ExportKind::from_path(out, designed).ok_or_else(|| {
        format!(
            "'{}' does not end in a kind this can write. Use .html, .pdf, .docx, .xlsx or .designcraft.",
            out.display()
        )
    })?;
    let mut state = if example {
        PlannerState::default()
    } else {
        PlannerState::load()
    };
    match country {
        None => {}
        Some("at") => state.country = Country::At,
        Some("us") => state.country = Country::Us,
        Some("uk") => state.country = Country::Uk,
        Some(other) => return Err(format!("Unknown country '{other}'. Use at, us or uk.")),
    }
    let report = crate::planner_report::build(&state);
    export(&report, kind, out).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_tell_the_kinds_apart() {
        let name = |kind| file_name(Country::Us, "2026-12-30", kind);
        assert_eq!(name(ExportKind::Pdf), "plan-us-2026-12-30.pdf");
        assert_eq!(
            name(ExportKind::DesignedPdf),
            "plan-us-2026-12-30-designed.pdf"
        );
        assert_eq!(
            file_name(Country::At, "2026-12-30", ExportKind::Workbook),
            "plan-at-2026-12-30.xlsx"
        );
    }

    #[test]
    fn an_unknown_ending_or_country_is_refused_with_the_choices() {
        let odd = export_to(Path::new("plan.txt"), false, None, true);
        assert!(odd.is_err_and(|m| m.contains(".xlsx")));
        let dir = std::env::temp_dir().join(format!("moneycraft-test-{}", std::process::id()));
        let out = dir.join("plan.html");
        let bad = export_to(&out, false, Some("xx"), true);
        assert!(bad.is_err_and(|m| m.contains("at, us or uk")));
    }

    #[test]
    fn the_web_page_is_written_without_any_other_app() {
        let dir = std::env::temp_dir().join(format!("moneycraft-test-{}", std::process::id()));
        let out = dir.join("example.html");
        assert_eq!(export_to(&out, false, Some("us"), true), Ok(()));
        let page = std::fs::read_to_string(&out).unwrap_or_default();
        assert!(page.starts_with("<!DOCTYPE html>"));
        assert!(page.contains(crate::i18n::tl("ui.plan.tab.retirement")));
        let _ = std::fs::remove_dir_all(dir);
    }
}
