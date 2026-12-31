//! A plan written down: titled sections of label and value lines and
//! tables, as a web page and as sheets of cells. The Planner fills it in
//! the user's language; `export` hands it to other apps for PDF, Word,
//! workbook and designed layouts.

use serde::{Deserialize, Serialize};

/// One value: the text as shown, and the number behind it when it is one,
/// so that a workbook gets a number and not a string.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub text: String,
    pub value: Option<f64>,
}

impl Cell {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            value: None,
        }
    }

    pub fn number(text: impl Into<String>, value: f64) -> Self {
        Self {
            text: text.into(),
            value: value.is_finite().then_some(value),
        }
    }
}

/// A table: the first column is text, the others are right-aligned.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ReportTable {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ReportSection {
    pub title: String,
    pub lines: Vec<(String, Cell)>,
    pub table: Option<ReportTable>,
    pub notes: Vec<String>,
}

impl ReportSection {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn line(&mut self, label: impl Into<String>, cell: Cell) {
        self.lines.push((label.into(), cell));
    }

    pub fn note(&mut self, text: impl Into<String>) {
        self.notes.push(text.into());
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PlanReport {
    pub title: String,
    pub subtitle: String,
    /// Language tag for the page, such as `de`.
    pub language: String,
    /// US Letter paper instead of A4.
    pub letter_paper: bool,
    /// Accent colour as `#rrggbb`.
    pub accent: String,
    /// Column heads of the label and value lines: "Item", "Value".
    pub line_heads: (String, String),
    pub sections: Vec<ReportSection>,
    pub footer: Vec<String>,
    /// Money in and out per month, for the workbook's cash flow sheet, its
    /// PivotTable and the chart on the summary sheet. May be empty.
    pub flows: Vec<Flow>,
    /// The texts of the workbook's own sheets.
    pub book: BookLabels,
}

/// One amount per month: income is positive, spending is negative.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Flow {
    pub group: String,
    pub item: String,
    pub monthly: f64,
}

impl Flow {
    pub fn new(group: impl Into<String>, item: impl Into<String>, monthly: f64) -> Self {
        Self {
            group: group.into(),
            item: item.into(),
            monthly: if monthly.is_finite() { monthly } else { 0.0 },
        }
    }
}

/// Names and heads of the sheets the workbook adds around the sections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookLabels {
    pub summary: String,
    pub key_figures: String,
    pub contents: String,
    /// Head of the summary's table and chart of spending per group.
    pub outgoings: String,
    pub cash_flow: String,
    pub by_group: String,
    pub group: String,
    pub per_month: String,
    pub per_year: String,
    pub total: String,
    /// One sentence under the cash flow table on how to read it.
    pub flow_note: String,
}

impl Default for BookLabels {
    fn default() -> Self {
        Self {
            summary: "Summary".into(),
            key_figures: "Key figures".into(),
            contents: "Contents".into(),
            outgoings: "Where the month goes".into(),
            cash_flow: "Cash flow".into(),
            by_group: "By group".into(),
            group: "Group".into(),
            per_month: "Per month".into(),
            per_year: "Per year".into(),
            total: "Total".into(),
            flow_note: "Income is positive, spending is negative.".into(),
        }
    }
}

/// Text made safe inside HTML.
fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            other => out.push(other),
        }
    }
    out
}

/// `#rrggbb`, or the default blue when the text is anything else, so that
/// a colour can never carry markup into the page.
fn safe_accent(accent: &str) -> &str {
    let hex = accent.strip_prefix('#').unwrap_or("");
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        accent
    } else {
        "#1f4fd8"
    }
}

/// Sheet names: at most 31 characters and none of `[]:*?/\`.
pub(crate) fn sheet_name(title: &str, taken: &[String]) -> String {
    let clean: String = title
        .chars()
        .map(|c| if "[]:*?/\\".contains(c) { ' ' } else { c })
        .collect();
    let base: String = clean.trim().chars().take(28).collect();
    let base = if base.is_empty() {
        "Sheet".to_string()
    } else {
        base
    };
    let mut name = base.clone();
    let mut number = 2;
    while taken.iter().any(|t| t.eq_ignore_ascii_case(&name)) {
        name = format!("{base} {number}");
        number += 1;
    }
    name
}

impl PlanReport {
    /// The report as one web page. With `with_title` false the page starts
    /// at the first section: a designed layout sets its own title.
    pub fn to_html(&self, with_title: bool) -> String {
        let accent = safe_accent(&self.accent);
        let mut h = String::new();
        h.push_str("<!DOCTYPE html>\n<html lang=\"");
        h.push_str(&esc(&self.language));
        h.push_str("\"><head><meta charset=\"utf-8\"><title>");
        h.push_str(&esc(&self.title));
        h.push_str("</title>\n<style>\n");
        h.push_str(
            "body { font-family: \"Segoe UI\", Arial, sans-serif; color: #1b2330; \
             max-width: 820px; margin: 24px auto; padding: 0 16px; font-size: 10.5pt; }\n",
        );
        h.push_str(&format!(
            "h1 {{ color: {accent}; font-size: 24pt; margin-bottom: 2pt; }}\n\
             h2 {{ color: {accent}; font-size: 14pt; margin-top: 18pt; \
             border-bottom: 1px solid #c9d3e6; }}\n"
        ));
        h.push_str(
            "table { border-collapse: collapse; width: 100%; margin-top: 6pt; }\n\
             th { background: #e8eefc; text-align: left; padding: 4pt 8pt; }\n\
             td { padding: 4pt 8pt; border-bottom: 1px solid #dfe5f0; }\n\
             td.num, th.num { text-align: right; }\n\
             p.note { color: #5b6678; font-size: 9pt; }\n\
             </style></head>\n<body>\n",
        );
        if with_title {
            h.push_str(&format!("<h1>{}</h1>\n", esc(&self.title)));
            if !self.subtitle.is_empty() {
                h.push_str(&format!("<p class=\"note\">{}</p>\n", esc(&self.subtitle)));
            }
        }
        for section in &self.sections {
            h.push_str(&format!("<h2>{}</h2>\n", esc(&section.title)));
            if !section.lines.is_empty() {
                h.push_str(&format!(
                    "<table>\n<tr><th>{}</th><th class=\"num\">{}</th></tr>\n",
                    esc(&self.line_heads.0),
                    esc(&self.line_heads.1)
                ));
                for (label, cell) in &section.lines {
                    h.push_str(&format!(
                        "<tr><td>{}</td><td class=\"num\">{}</td></tr>\n",
                        esc(label),
                        esc(&cell.text)
                    ));
                }
                h.push_str("</table>\n");
            }
            if let Some(table) = &section.table {
                h.push_str("<table>\n<tr>");
                for (i, head) in table.headers.iter().enumerate() {
                    let class = if i == 0 { "" } else { " class=\"num\"" };
                    h.push_str(&format!("<th{class}>{}</th>", esc(head)));
                }
                h.push_str("</tr>\n");
                for row in &table.rows {
                    h.push_str("<tr>");
                    for (i, cell) in row.iter().enumerate() {
                        let class = if i == 0 { "" } else { " class=\"num\"" };
                        h.push_str(&format!("<td{class}>{}</td>", esc(&cell.text)));
                    }
                    h.push_str("</tr>\n");
                }
                h.push_str("</table>\n");
            }
            for note in &section.notes {
                h.push_str(&format!("<p class=\"note\">{}</p>\n", esc(note)));
            }
        }
        for line in &self.footer {
            h.push_str(&format!("<p class=\"note\">{}</p>\n", esc(line)));
        }
        h.push_str("</body></html>\n");
        h
    }

    /// One sheet per section: its lines, an empty row, then its table.
    /// Names are unique and valid as workbook sheet names.
    pub fn sheets(&self) -> Vec<(String, Vec<Vec<Cell>>)> {
        let mut taken: Vec<String> = Vec::new();
        let mut sheets = Vec::new();
        for section in &self.sections {
            let mut rows: Vec<Vec<Cell>> = Vec::new();
            if !section.lines.is_empty() {
                rows.push(vec![
                    Cell::text(self.line_heads.0.clone()),
                    Cell::text(self.line_heads.1.clone()),
                ]);
                for (label, cell) in &section.lines {
                    rows.push(vec![Cell::text(label.clone()), cell.clone()]);
                }
            }
            if let Some(table) = &section.table {
                if !rows.is_empty() {
                    rows.push(Vec::new());
                }
                rows.push(table.headers.iter().cloned().map(Cell::text).collect());
                rows.extend(table.rows.iter().cloned());
            }
            if rows.is_empty() {
                continue;
            }
            let name = sheet_name(&section.title, &taken);
            taken.push(name.clone());
            sheets.push((name, rows));
        }
        sheets
    }
}
