//! Writes a plan report to a file. The web page is written here; PDF,
//! Word, workbook and designed layouts are made by other craft apps
//! through their command-line tools, when those are installed:
//! WordCraft (`wordcraft-cli convert`), GridCraft (`gridcraft-cli run`)
//! and DesignCraft (`designcraft-cli run`).

use super::report::{Cell, PlanReport};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// An app whose command-line tool does part of an export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Helper {
    WordCraft,
    GridCraft,
    DesignCraft,
}

impl Helper {
    pub fn name(self) -> &'static str {
        match self {
            Self::WordCraft => "WordCraft",
            Self::GridCraft => "GridCraft",
            Self::DesignCraft => "DesignCraft",
        }
    }

    fn cli(self) -> &'static str {
        match self {
            Self::WordCraft => "wordcraft-cli",
            Self::GridCraft => "gridcraft-cli",
            Self::DesignCraft => "designcraft-cli",
        }
    }

    /// Environment variable that names the tool's path, before the usual
    /// install folders are tried: `MONEYCRAFT_WORDCRAFT_CLI` and so on.
    pub fn env_var(self) -> String {
        format!("MONEYCRAFT_{}_CLI", self.name().to_uppercase())
    }

    /// Where the tool is, or `None` when the app is not installed.
    pub fn find(self) -> Option<PathBuf> {
        if let Some(path) = std::env::var_os(self.env_var()) {
            let path = PathBuf::from(path);
            return path.is_file().then_some(path);
        }
        let exe = format!("{}{}", self.cli(), std::env::consts::EXE_SUFFIX);
        let mut folders: Vec<PathBuf> = Vec::new();
        for var in ["ProgramFiles", "ProgramW6432"] {
            if let Some(base) = std::env::var_os(var) {
                folders.push(PathBuf::from(base).join(self.name()));
            }
        }
        if let Some(base) = std::env::var_os("LOCALAPPDATA") {
            folders.push(PathBuf::from(base).join("Programs").join(self.name()));
        }
        if let Some(paths) = std::env::var_os("PATH") {
            folders.extend(std::env::split_paths(&paths));
        }
        folders
            .into_iter()
            .map(|folder| folder.join(&exe))
            .find(|path| path.is_file())
    }
}

/// What to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKind {
    /// A web page, written by MoneyCraft itself.
    Html,
    /// PDF through WordCraft.
    Pdf,
    /// Word document through WordCraft.
    Word,
    /// Workbook with one sheet per section, through GridCraft.
    Workbook,
    /// PDF laid out in DesignCraft (WordCraft prepares the text).
    DesignedPdf,
    /// The DesignCraft document itself, to go on designing.
    DesignFile,
}

impl ExportKind {
    pub const ALL: [Self; 6] = [
        Self::Html,
        Self::Pdf,
        Self::Word,
        Self::Workbook,
        Self::DesignedPdf,
        Self::DesignFile,
    ];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Pdf | Self::DesignedPdf => "pdf",
            Self::Word => "docx",
            Self::Workbook => "xlsx",
            Self::DesignFile => "designcraft",
        }
    }

    /// The apps this kind needs; empty for the web page.
    pub fn helpers(self) -> &'static [Helper] {
        match self {
            Self::Html => &[],
            Self::Pdf | Self::Word => &[Helper::WordCraft],
            Self::Workbook => &[Helper::GridCraft],
            Self::DesignedPdf | Self::DesignFile => &[Helper::WordCraft, Helper::DesignCraft],
        }
    }

    /// The first needed app that is not installed.
    pub fn missing(self) -> Option<Helper> {
        self.helpers()
            .iter()
            .copied()
            .find(|helper| helper.find().is_none())
    }

    /// The kind a file name asks for. A `.pdf` is the plain PDF unless
    /// `designed` is set.
    pub fn from_path(path: &Path, designed: bool) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match ext.as_str() {
            "html" | "htm" => Self::Html,
            "pdf" if designed => Self::DesignedPdf,
            "pdf" => Self::Pdf,
            "docx" => Self::Word,
            "xlsx" => Self::Workbook,
            "designcraft" => Self::DesignFile,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExportError {
    /// The app that makes this kind of file is not installed.
    HelperMissing(Helper),
    /// A file or folder could not be written.
    Io(String),
    /// The app ran and reported a failure, or wrote no file.
    HelperFailed { helper: Helper, detail: String },
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HelperMissing(helper) => write!(
                f,
                "{} is not installed (looked for {}; set {} to its path).",
                helper.name(),
                helper.cli(),
                helper.env_var()
            ),
            Self::Io(detail) => write!(f, "{detail}"),
            Self::HelperFailed { helper, detail } => {
                write!(f, "{} failed: {detail}", helper.name())
            }
        }
    }
}

impl std::error::Error for ExportError {}

fn io(context: &str, error: std::io::Error) -> ExportError {
    ExportError::Io(format!("{context}: {error}"))
}

/// A folder for the in-between files of one export, removed when dropped.
struct WorkFolder(PathBuf);

impl WorkFolder {
    fn new() -> Result<Self, ExportError> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path =
            std::env::temp_dir().join(format!("moneycraft-export-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&path).map_err(|e| io("Could not make a work folder", e))?;
        Ok(Self(path))
    }
}

impl Drop for WorkFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs a helper and waits at most two minutes. Fails when it exits with
/// an error or does not leave `expect` behind.
fn run(helper: Helper, mut command: Command, expect: &Path) -> Result<(), ExportError> {
    let failed = |detail: String| ExportError::HelperFailed { helper, detail };
    let _ = std::fs::remove_file(expect);
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window flashing up beside the app.
        command.creation_flags(0x0800_0000);
    }
    let mut child = command
        .spawn()
        .map_err(|e| failed(format!("could not start: {e}")))?;
    // Read the messages on another thread, so a chatty tool cannot block.
    let stderr = child.stderr.take();
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(mut pipe) = stderr {
            let _ = std::io::Read::read_to_string(&mut pipe, &mut text);
        }
        text
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > Duration::from_secs(120) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(failed("no answer after two minutes".into()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(40)),
            Err(e) => return Err(failed(e.to_string())),
        }
    };
    let messages = reader.join().unwrap_or_default();
    if !status.success() {
        let last = messages
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("no message");
        return Err(failed(format!("{status}: {}", last.trim())));
    }
    if !expect.is_file() {
        return Err(failed(format!("it wrote no file at {}", expect.display())));
    }
    Ok(())
}

fn need(helper: Helper) -> Result<PathBuf, ExportError> {
    helper.find().ok_or(ExportError::HelperMissing(helper))
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// WordCraft turns the web page into `out` (PDF or Word).
fn through_wordcraft(report: &PlanReport, with_title: bool, out: &Path) -> Result<(), ExportError> {
    let tool = need(Helper::WordCraft)?;
    let work = WorkFolder::new()?;
    let page = work.0.join("plan.html");
    std::fs::write(&page, report.to_html(with_title))
        .map_err(|e| io("Could not write the page", e))?;
    let mut command = Command::new(tool);
    command.arg("convert").arg(&page).arg(out);
    // The paper follows the plan's country, not this computer's region.
    command.env(
        "WORDCRAFT_REGION",
        if report.letter_paper {
            "en-US"
        } else {
            "de-AT"
        },
    );
    run(Helper::WordCraft, command, out)
}

/// The GridCraft script: one sheet per section, bold heads, fitted columns.
pub fn workbook_script(report: &PlanReport) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut push = |id: &str, params: serde_json::Value| lines.push(format!("{id}={params}"));
    let sheets = report.sheets();
    for (index, (name, rows)) in sheets.iter().enumerate() {
        if index == 0 {
            push("sheet.rename", json!({ "name": name }));
        } else {
            push("home.insertSheet", json!({ "name": name, "before": index }));
            push("sheet.activate", json!({ "sheet": name }));
        }
        let width = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let values: Vec<Vec<serde_json::Value>> = rows
            .iter()
            .map(|row| {
                (0..width)
                    .map(|col| match row.get(col) {
                        Some(Cell {
                            value: Some(number),
                            ..
                        }) => json!(number),
                        Some(cell) => json!(cell.text),
                        None => serde_json::Value::Null,
                    })
                    .collect()
            })
            .collect();
        push(
            "range.setValues",
            json!({ "range": "A1", "values": values, "parse": false }),
        );
        let last = column_letter(width - 1);
        // Head rows: the first row, and the row after each empty one.
        let mut head = true;
        for (number, row) in rows.iter().enumerate() {
            if head && !row.is_empty() {
                let at = number + 1;
                push(
                    "home.bold",
                    json!({ "range": format!("A{at}:{last}{at}"), "on": true }),
                );
            }
            head = row.is_empty();
        }
        push(
            "home.autofitColumnWidth",
            json!({ "cols": format!("A:{last}") }),
        );
    }
    if sheets.len() > 1 {
        push("sheet.activate", json!({ "sheet": sheets[0].0 }));
    }
    lines.join("\n") + "\n"
}

/// Column letters: 0 is A, 25 is Z, 26 is AA.
fn column_letter(mut index: usize) -> String {
    let mut name = String::new();
    loop {
        name.insert(0, (b'A' + (index % 26) as u8) as char);
        if index < 26 {
            return name;
        }
        index = index / 26 - 1;
    }
}

fn through_gridcraft(report: &PlanReport, out: &Path) -> Result<(), ExportError> {
    let tool = need(Helper::GridCraft)?;
    let work = WorkFolder::new()?;
    let script = work.0.join("plan.jsonl");
    std::fs::write(&script, workbook_script(report))
        .map_err(|e| io("Could not write the workbook script", e))?;
    let mut command = Command::new(tool);
    command
        .arg("run")
        .arg("--script")
        .arg(&script)
        .arg("--out")
        .arg(out)
        .arg("--quiet");
    run(Helper::GridCraft, command, out)
}

/// The DesignCraft commands: a page with a colour band, the title in
/// white on it, and the report's text flowed in below over as many pages
/// as it needs. `body` is the Word file WordCraft made from the report.
pub fn design_commands(report: &PlanReport, body: &Path) -> Vec<String> {
    // Points: A4 is 595 x 842, US Letter 612 x 792.
    let (preset, width, height) = if report.letter_paper {
        ("Letter", 612.0, 792.0)
    } else {
        ("A4", 595.0, 842.0)
    };
    let margin = 48.0;
    let accent = if report.accent.len() == 7 && report.accent.starts_with('#') {
        report.accent.clone()
    } else {
        "#1f4fd8".to_string()
    };
    let cmd = |id: &str, params: serde_json::Value| format!("{id}={params}");
    vec![
        cmd(
            "file.new",
            json!({ "preset": preset, "margins": margin, "facingPages": false, "title": report.title }),
        ),
        cmd(
            "swatch.create",
            json!({ "name": "PlanAccent", "color": accent }),
        ),
        cmd(
            "frame.create",
            json!({ "rect": [0, 0, width, 84], "shape": "rectangle", "content": "unassigned" }),
        ),
        cmd("object.fill", json!({ "swatch": "PlanAccent" })),
        "edit.deselectAll".to_string(),
        cmd(
            "frame.create",
            json!({ "rect": [margin, 26, width - margin, 70], "content": "text", "caret": true }),
        ),
        cmd(
            "type.char",
            json!({ "attrs": { "size": 24, "fill": "[Paper]", "fontFamily": "Segoe UI", "fontStyle": "Bold" } }),
        ),
        cmd("text.insert", json!({ "text": report.title, "raw": true })),
        "edit.deselectAll".to_string(),
        cmd(
            "file.place",
            json!({
                "path": path_text(body),
                "page": 0,
                "rect": [margin, 108, width - margin, height - margin],
                "autoflow": true
            }),
        ),
        cmd(
            "style.paragraph.edit",
            json!({ "name": "Heading 2", "chars": { "fill": "PlanAccent" } }),
        ),
        "edit.deselectAll".to_string(),
    ]
}

fn through_designcraft(report: &PlanReport, out: &Path) -> Result<(), ExportError> {
    let tool = need(Helper::DesignCraft)?;
    need(Helper::WordCraft)?;
    let work = WorkFolder::new()?;
    let body = work.0.join("body.docx");
    through_wordcraft(report, false, &body)?;
    let mut command = Command::new(tool);
    command.arg("run");
    for line in design_commands(report, &body) {
        command.arg("--cmd").arg(line);
    }
    command.arg("--export").arg(out);
    run(Helper::DesignCraft, command, out)
}

/// Writes `report` to `out` as `kind`. The folder of `out` is made when
/// it is missing; an existing file is replaced.
pub fn export(report: &PlanReport, kind: ExportKind, out: &Path) -> Result<(), ExportError> {
    if let Some(helper) = kind.missing() {
        return Err(ExportError::HelperMissing(helper));
    }
    if let Some(folder) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(folder).map_err(|e| io("Could not make the folder", e))?;
    }
    // The helpers get a full path: they may run in another folder.
    let out = std::path::absolute(out).map_err(|e| io("Not a usable file name", e))?;
    match kind {
        ExportKind::Html => std::fs::write(&out, report.to_html(true))
            .map_err(|e| io("Could not write the page", e)),
        ExportKind::Pdf | ExportKind::Word => through_wordcraft(report, true, &out),
        ExportKind::Workbook => through_gridcraft(report, &out),
        ExportKind::DesignedPdf | ExportKind::DesignFile => through_designcraft(report, &out),
    }
}
