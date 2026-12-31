//! The plan report as a GridCraft script: a styled workbook with a summary
//! sheet (key figures, a chart of where the month goes, links to every
//! sheet), one sheet per section, a cash flow sheet and a PivotTable of it.
//!
//! The script is text (`command={json}` per line) for `gridcraft-cli run`.
//! Building it needs no file and no other program, so it is tested here;
//! `export` runs it.

use super::report::{sheet_name, Cell, PlanReport, ReportSection};
use serde_json::{json, Value};

/// Colours for sheet tabs and chart series after the accent.
const HUES: [&str; 6] = [
    "#0E9F6E", "#D97706", "#7C3AED", "#DB2777", "#0891B2", "#64748B",
];
const INK: &str = "#1B1F2A";
const MUTED: &str = "#5B6472";

struct Script {
    lines: Vec<String>,
    accent: String,
    /// A pale and a middle tint of the accent, for bands and heads.
    pale: String,
    soft: String,
}

impl Script {
    fn push(&mut self, id: &str, params: Value) {
        self.lines.push(format!("{id}={params}"));
    }

    fn values(&mut self, at: &str, values: Vec<Vec<Value>>) {
        if !values.is_empty() {
            self.push(
                "range.setValues",
                json!({ "range": at, "values": values, "parse": false }),
            );
        }
    }

    /// A new sheet after the ones already there, made the active one.
    fn sheet(&mut self, index: usize, name: &str, tab: &str) {
        if index == 0 {
            self.push("sheet.rename", json!({ "name": name }));
        } else {
            self.push("home.insertSheet", json!({ "name": name, "before": index }));
            self.push("sheet.activate", json!({ "sheet": name }));
        }
        self.push("sheet.tabColor", json!({ "color": tab }));
        self.push("view.gridlines", json!({ "on": false }));
    }

    /// The sheet's title: white on the accent colour across `last` columns.
    fn title(&mut self, last: &str, size: u32, points: u32) {
        let range = format!("A1:{last}1");
        let accent = self.accent.clone();
        self.push("home.mergeCells", json!({ "range": range }));
        self.push("home.fillColor", json!({ "range": range, "color": accent }));
        self.push(
            "home.fontColor",
            json!({ "range": range, "color": "#FFFFFF" }),
        );
        self.push("home.fontSize", json!({ "range": range, "size": size }));
        self.push("home.bold", json!({ "range": range, "on": true }));
        self.push("home.alignMiddle", json!({ "range": range }));
        self.push("home.rowHeight", json!({ "rows": "1:1", "points": points }));
    }

    /// A head row of a block: bold on the middle tint, with a rule below.
    fn head(&mut self, range: &str) {
        let (soft, accent) = (self.soft.clone(), self.accent.clone());
        self.push("home.fillColor", json!({ "range": range, "color": soft }));
        self.push("home.fontColor", json!({ "range": range, "color": INK }));
        self.push("home.bold", json!({ "range": range, "on": true }));
        self.push(
            "home.borders",
            json!({ "range": range, "preset": "bottom", "style": "medium", "color": accent }),
        );
    }

    /// Every second row of a block on the pale tint, and a frame around it.
    fn body(&mut self, first_col: &str, last_col: &str, first: usize, last: usize) {
        let pale = self.pale.clone();
        let soft = self.soft.clone();
        for row in (first..=last).filter(|row| (row - first) % 2 == 1) {
            self.push(
                "home.fillColor",
                json!({ "range": format!("{first_col}{row}:{last_col}{row}"), "color": pale }),
            );
        }
        if last >= first {
            self.push(
                "home.borders",
                json!({
                    "range": format!("{first_col}{first}:{last_col}{last}"),
                    "preset": "outside", "style": "thin", "color": soft
                }),
            );
        }
    }

    fn format(&mut self, range: &str, code: &str) {
        self.push("home.numberFormat", json!({ "range": range, "code": code }));
    }

    fn widths(&mut self, widths: &[usize]) {
        for (index, chars) in widths.iter().enumerate() {
            let col = column_letter(index);
            self.push(
                "home.columnWidth",
                json!({ "cols": format!("{col}:{col}"), "chars": chars }),
            );
        }
    }

    fn muted(&mut self, range: &str) {
        self.push("home.italic", json!({ "range": range, "on": true }));
        self.push("home.fontColor", json!({ "range": range, "color": MUTED }));
    }
}

/// The steps that build the workbook. Amounts are written as numbers with a
/// number format, so sums and charts work in any spreadsheet program.
pub fn workbook_script(report: &PlanReport) -> String {
    let accent = accent_of(report);
    let mut s = Script {
        lines: Vec::new(),
        pale: mix(&accent, 0.92),
        soft: mix(&accent, 0.74),
        accent,
    };
    let money = money_code(report);
    let book = &report.book;
    let has_flows = !report.flows.is_empty();

    // Names first: the summary links to every sheet.
    let mut taken = vec![book.summary.clone()];
    if has_flows {
        taken.push(book.cash_flow.clone());
        taken.push(book.by_group.clone());
    }
    let mut section_sheets: Vec<(String, &ReportSection)> = Vec::new();
    for section in &report.sections {
        if section.lines.is_empty() && section.table.is_none() {
            continue;
        }
        let name = sheet_name(&section.title, &taken);
        taken.push(name.clone());
        section_sheets.push((name, section));
    }
    let mut all_names: Vec<String> = section_sheets.iter().map(|(n, _)| n.clone()).collect();
    if has_flows {
        all_names.push(book.cash_flow.clone());
        all_names.push(book.by_group.clone());
    }

    summary_sheet(&mut s, report, &all_names, &money);
    let mut index = 1;
    let mut summary_chart = false;
    for (name, section) in &section_sheets {
        let hue = HUES[(index - 1) % HUES.len()];
        s.sheet(index, name, hue);
        section_sheet(&mut s, report, section, name, &mut summary_chart, &money);
        index += 1;
    }
    if has_flows {
        let last_row = flow_sheet(&mut s, report, index, &money);
        pivot_sheet(&mut s, report, index + 1, last_row, &money);
    }
    s.push("sheet.activate", json!({ "sheet": book.summary }));
    s.lines.join("\n") + "\n"
}

fn summary_sheet(s: &mut Script, report: &PlanReport, sheets: &[String], money: &str) {
    let book = &report.book;
    let accent = s.accent.clone();
    s.sheet(0, &book.summary, &accent);
    let mut rows: Vec<Vec<Value>> = vec![
        vec![json!(report.title)],
        vec![json!(report.subtitle)],
        vec![],
    ];
    let mut heads: Vec<usize> = Vec::new();
    let mut formats: Vec<(usize, String)> = Vec::new();
    let mut blocks: Vec<(usize, usize)> = Vec::new();

    // Key figures: the lines of the first section (the overview).
    if let Some(first) = report.sections.first().filter(|f| !f.lines.is_empty()) {
        rows.push(vec![json!(book.key_figures), json!(report.line_heads.1)]);
        heads.push(rows.len());
        let start = rows.len() + 1;
        for (label, cell) in &first.lines {
            rows.push(vec![json!(label), cell_value(cell)]);
            if let Some(code) = code_for(cell, money) {
                formats.push((rows.len(), code));
            }
        }
        blocks.push((start, rows.len()));
        rows.push(vec![]);
    }

    // Where the month goes: money out per group, as positive amounts.
    let out = outgoings(report);
    let mut chart: Option<(usize, usize)> = None;
    if !out.is_empty() {
        rows.push(vec![json!(book.outgoings), json!(book.per_month)]);
        heads.push(rows.len());
        let head = rows.len();
        for (group, amount) in &out {
            rows.push(vec![json!(group), json!(amount)]);
            formats.push((rows.len(), money.to_string()));
        }
        blocks.push((head + 1, rows.len()));
        chart = Some((head, rows.len()));
        rows.push(vec![]);
    }

    rows.push(vec![json!(book.contents)]);
    heads.push(rows.len());
    let links_from = rows.len() + 1;
    for name in sheets {
        let target = format!("#{}!A1", quoted(name)).replace('"', "\"\"");
        let shown = name.replace('"', "\"\"");
        rows.push(vec![json!(format!("=HYPERLINK(\"{target}\",\"{shown}\")"))]);
    }
    let links_to = rows.len();
    rows.push(vec![]);
    let notes_from = rows.len() + 1;
    for line in &report.footer {
        rows.push(vec![json!(line)]);
    }
    let notes_to = rows.len();

    s.values("A1", rows);
    s.title("J", 20, 38);
    s.muted("A2");
    for head in heads {
        s.head(&format!("A{head}:B{head}"));
    }
    for (first, last) in blocks {
        s.body("A", "B", first, last);
        s.push(
            "home.bold",
            json!({ "range": format!("B{first}:B{last}"), "on": true }),
        );
        s.push(
            "home.alignRight",
            json!({ "range": format!("B{first}:B{last}") }),
        );
    }
    for (row, code) in formats {
        s.format(&format!("B{row}"), &code);
    }
    if links_to >= links_from {
        let range = format!("A{links_from}:A{links_to}");
        s.push("home.fontColor", json!({ "range": range, "color": accent }));
        s.push("home.underline", json!({ "range": range, "on": true }));
    }
    if notes_to >= notes_from {
        s.muted(&format!("A{notes_from}:A{notes_to}"));
    }
    if let Some((head, last)) = chart {
        s.push(
            "home.conditionalFormat",
            json!({
                "range": format!("B{}:B{last}", head + 1),
                "rule": { "type": "dataBar", "color": s.soft }
            }),
        );
        if last - head >= 2 {
            s.push(
                "insert.chart",
                json!({
                    "range": format!("A{head}:B{last}"), "type": "bar",
                    "title": report.book.outgoings, "at": "D4", "width": 470, "height": 300
                }),
            );
            s.push("chart.changeColors", json!({ "colors": [s.accent] }));
            s.push("chart.set", json!({ "legend": "none", "dataLabels": true }));
        }
    }
    s.widths(&[40, 20, 3]);
}

fn section_sheet(
    s: &mut Script,
    report: &PlanReport,
    section: &ReportSection,
    name: &str,
    summary_chart: &mut bool,
    money: &str,
) {
    let table_cols = section
        .table
        .as_ref()
        .map(|t| {
            t.headers
                .len()
                .max(t.rows.iter().map(Vec::len).max().unwrap_or(0))
        })
        .unwrap_or(0);
    let cols = table_cols.max(2);
    let last_col = column_letter(cols.max(6) - 1);
    let mut rows: Vec<Vec<Value>> = vec![vec![json!(section.title)], vec![]];
    let mut widths = vec![12usize; cols];
    let note_width = |text: &str, col: usize, widths: &mut Vec<usize>| {
        if let Some(width) = widths.get_mut(col) {
            *width = (*width).max((text.chars().count() + 3).min(48));
        }
    };

    let mut lines_at: Option<(usize, usize)> = None;
    let mut formats: Vec<(String, String)> = Vec::new();
    if !section.lines.is_empty() {
        rows.push(vec![json!(report.line_heads.0), json!(report.line_heads.1)]);
        let head = rows.len();
        for (label, cell) in &section.lines {
            rows.push(vec![json!(label), cell_value(cell)]);
            note_width(label, 0, &mut widths);
            note_width(&cell.text, 1, &mut widths);
            if let Some(code) = code_for(cell, money) {
                formats.push((format!("B{}", rows.len()), code));
            }
        }
        lines_at = Some((head, rows.len()));
        rows.push(vec![]);
    }

    let mut table_at: Option<(usize, usize)> = None;
    if let Some(table) = &section.table {
        rows.push(table.headers.iter().map(|h| json!(h)).collect());
        let head = rows.len();
        for (col, text) in table.headers.iter().enumerate() {
            note_width(text, col, &mut widths);
        }
        for row in &table.rows {
            rows.push(row.iter().map(cell_value).collect());
            for (col, cell) in row.iter().enumerate() {
                note_width(&cell.text, col, &mut widths);
            }
        }
        let last = rows.len();
        table_at = Some((head, last));
        // One format per column, taken from its first number.
        for col in 0..table_cols {
            let code = table
                .rows
                .iter()
                .filter_map(|row| row.get(col))
                .find_map(|cell| code_for(cell, money));
            if let (Some(code), true) = (code, last > head) {
                let letter = column_letter(col);
                formats.push((format!("{letter}{}:{letter}{last}", head + 1), code));
            }
        }
        rows.push(vec![]);
    }
    let notes_from = rows.len() + 1;
    for note in &section.notes {
        rows.push(vec![json!(note)]);
    }
    let notes_to = rows.len();

    s.values("A1", rows);
    s.title(&last_col, 15, 30);
    if let Some((head, last)) = lines_at {
        s.head(&format!("A{head}:B{head}"));
        s.body("A", "B", head + 1, last);
        s.push(
            "home.alignRight",
            json!({ "range": format!("B{head}:B{last}") }),
        );
    }
    if let (Some((head, last)), Some(table)) = (table_at, &section.table) {
        let end = column_letter(table_cols.max(1) - 1);
        s.head(&format!("A{head}:{end}{head}"));
        s.body("A", &end, head + 1, last);
        if table_cols > 1 {
            s.push(
                "home.alignRight",
                json!({ "range": format!("B{head}:{end}{last}") }),
            );
        }
        // A table that runs over years gets a line chart beside it.
        let numeric_first = table
            .rows
            .iter()
            .all(|row| row.first().is_some_and(|cell| cell.value.is_some()));
        if numeric_first && table.rows.len() >= 3 && table_cols >= 2 {
            let mut colors = vec![s.accent.clone()];
            colors.extend(HUES.iter().map(|hue| hue.to_string()));
            // The first such chart is also shown on the summary sheet.
            let copies = if *summary_chart { 1 } else { 2 };
            *summary_chart = true;
            for copy in 0..copies {
                s.push(
                    "insert.chart",
                    json!({
                        "range": format!("B{head}:{end}{last}"), "type": "line",
                        "title": section.title,
                        "at": format!("{}{head}", column_letter(table_cols + 1)),
                        "width": if copy == 0 { 560 } else { 470 }, "height": 300
                    }),
                );
                s.push(
                    "chart.selectData",
                    json!({ "categories": format!("{}!A{}:A{last}", quoted(name), head + 1) }),
                );
                s.push("chart.changeColors", json!({ "colors": colors }));
                s.push("chart.set", json!({ "legend": "bottom" }));
                if copy == 1 {
                    s.push(
                        "chart.move",
                        json!({ "sheet": report.book.summary, "at": "D21" }),
                    );
                }
            }
        }
    }
    for (range, code) in formats {
        s.format(&range, &code);
    }
    if notes_to >= notes_from {
        s.muted(&format!("A{notes_from}:A{notes_to}"));
    }
    s.widths(&widths);
}

/// The cash flow sheet: one row per amount, income positive and spending
/// negative, with a total. Returns the last data row.
fn flow_sheet(s: &mut Script, report: &PlanReport, index: usize, money: &str) -> usize {
    let book = &report.book;
    s.sheet(index, &book.cash_flow, HUES[0]);
    let mut rows: Vec<Vec<Value>> = vec![
        vec![json!(book.cash_flow)],
        vec![],
        vec![
            json!(book.group),
            json!(report.line_heads.0),
            json!(book.per_month),
            json!(book.per_year),
        ],
    ];
    let mut widths = [14usize, 14, 16, 16];
    for flow in &report.flows {
        rows.push(vec![
            json!(flow.group),
            json!(flow.item),
            json!(round2(flow.monthly)),
            json!(round2(flow.monthly * 12.0)),
        ]);
        widths[0] = widths[0].max((flow.group.chars().count() + 3).min(40));
        widths[1] = widths[1].max((flow.item.chars().count() + 3).min(48));
    }
    let last = rows.len();
    rows.push(vec![
        json!(book.total),
        Value::Null,
        json!(format!("=SUM(C4:C{last})")),
        json!(format!("=SUM(D4:D{last})")),
    ]);
    let total = rows.len();
    rows.push(vec![]);
    rows.push(vec![json!(book.flow_note)]);
    let note = rows.len();
    s.values("A1", rows);
    s.title("F", 15, 30);
    s.head("A3:D3");
    s.body("A", "D", 4, last);
    s.push(
        "home.alignRight",
        json!({ "range": format!("C3:D{total}") }),
    );
    s.format(&format!("C4:D{total}"), &signed(money));
    s.push(
        "home.bold",
        json!({ "range": format!("A{total}:D{total}"), "on": true }),
    );
    s.push(
        "home.borders",
        json!({ "range": format!("A{total}:D{total}"), "preset": "topDoubleBottom", "color": s.accent }),
    );
    s.muted(&format!("A{note}"));
    s.push("view.freezePanes", json!({ "cell": "A4" }));
    s.widths(&widths);
    last
}

/// A PivotTable of the cash flow: groups with their items, month and year.
fn pivot_sheet(s: &mut Script, report: &PlanReport, index: usize, last_row: usize, money: &str) {
    let book = &report.book;
    s.sheet(index, &book.by_group, HUES[0]);
    s.values("A1", vec![vec![json!(book.by_group)]]);
    s.title("F", 15, 30);
    s.push(
        "insert.pivotTable",
        json!({
            "source": format!("{}!$A$3:$D${last_row}", quoted(&book.cash_flow)),
            "destination": format!("{}!A3", quoted(&book.by_group)),
            "name": "CashFlowByGroup",
            "rows": [book.group, report.line_heads.0],
            "values": [
                { "field": book.per_month, "func": "sum", "name": format!("\u{2211} {}", book.per_month) },
                { "field": book.per_year, "func": "sum", "name": format!("\u{2211} {}", book.per_year) }
            ]
        }),
    );
    // Head, one row per group and per item, and the grand total.
    let mut groups: Vec<&str> = report.flows.iter().map(|f| f.group.as_str()).collect();
    groups.dedup();
    groups.sort_unstable();
    groups.dedup();
    let rows = groups.len() + report.flows.len() + 1;
    s.format(&format!("B4:C{}", 3 + rows), &signed(money));
    s.widths(&[36, 20, 20]);
}

/// Money going out per group, as positive amounts, in the order given.
fn outgoings(report: &PlanReport) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    for flow in report.flows.iter().filter(|f| f.monthly < 0.0) {
        match out.iter_mut().find(|(group, _)| *group == flow.group) {
            Some((_, sum)) => *sum += -flow.monthly,
            None => out.push((flow.group.clone(), -flow.monthly)),
        }
    }
    for (_, sum) in &mut out {
        *sum = round2(*sum);
    }
    out
}

fn round2(value: f64) -> f64 {
    if value.is_finite() {
        (value * 100.0).round() / 100.0
    } else {
        0.0
    }
}

fn cell_value(cell: &Cell) -> Value {
    match cell.value {
        Some(number) => json!(number),
        None => json!(cell.text),
    }
}

/// The number format of whole amounts in the report's currency. The symbol
/// is read from the report's own texts, so the two always agree.
fn money_code(report: &PlanReport) -> String {
    let texts = report.sections.iter().flat_map(|section| {
        let lines = section.lines.iter().map(|(_, cell)| cell);
        let table = section.table.iter().flat_map(|t| t.rows.iter().flatten());
        lines.chain(table)
    });
    let mut symbol = "";
    for cell in texts.filter(|cell| cell.value.is_some()) {
        if cell.text.contains('\u{20ac}') {
            symbol = "\u{20ac}";
            break;
        }
        if cell.text.contains('$') {
            symbol = "$";
            break;
        }
    }
    match symbol {
        "$" => "\"$\"#,##0".to_string(),
        "" => "#,##0".to_string(),
        other => format!("#,##0 \"{other}\""),
    }
}

/// The same format with negative amounts in red.
fn signed(code: &str) -> String {
    format!("{code};[Red]-{code}")
}

/// The number format that shows a cell the way the report wrote it.
fn code_for(cell: &Cell, money: &str) -> Option<String> {
    let value = cell.value?;
    let text = &cell.text;
    if text.contains('%') {
        return Some("0.0%".to_string());
    }
    let cents = (value * 100.0).round() % 100.0 != 0.0;
    if text.contains('\u{20ac}') || text.contains('$') {
        let code = if cents {
            money.replace("#,##0", "#,##0.00")
        } else {
            money.to_string()
        };
        return Some(signed(&code));
    }
    cents.then(|| "0.0#".to_string())
}

/// `'Name'` for a formula or a range; an apostrophe in the name is doubled.
fn quoted(name: &str) -> String {
    format!("'{}'", name.replace('\'', "''"))
}

fn accent_of(report: &PlanReport) -> String {
    let hex = report.accent.strip_prefix('#').unwrap_or("");
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        format!("#{}", hex.to_ascii_uppercase())
    } else {
        "#1F4FD8".to_string()
    }
}

/// The colour mixed with white: 0 is the colour, 1 is white.
fn mix(color: &str, white: f64) -> String {
    let channel = |at: usize| -> f64 {
        color
            .get(at..at + 2)
            .and_then(|hex| u8::from_str_radix(hex, 16).ok())
            .map_or(0.0, f64::from)
    };
    let blend = |at: usize| -> u8 {
        let value = channel(at) + (255.0 - channel(at)) * white.clamp(0.0, 1.0);
        value.round().clamp(0.0, 255.0) as u8
    };
    format!("#{:02X}{:02X}{:02X}", blend(1), blend(3), blend(5))
}

/// Column letters: 0 is A, 25 is Z, 26 is AA.
pub(crate) fn column_letter(mut index: usize) -> String {
    let mut name = String::new();
    loop {
        name.insert(0, (b'A' + (index % 26) as u8) as char);
        if index < 26 {
            return name;
        }
        index = index / 26 - 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_mixes_towards_white() {
        assert_eq!(mix("#000000", 0.0), "#000000");
        assert_eq!(mix("#000000", 1.0), "#FFFFFF");
        assert_eq!(mix("#1F4FD8", 0.5), "#8FA7EC");
    }

    #[test]
    fn a_sheet_name_with_an_apostrophe_is_safe_in_a_formula() {
        assert_eq!(quoted("Vue d'ensemble"), "'Vue d''ensemble'");
    }

    #[test]
    fn columns_are_lettered_past_z() {
        assert_eq!(column_letter(0), "A");
        assert_eq!(column_letter(25), "Z");
        assert_eq!(column_letter(26), "AA");
    }

    #[test]
    fn a_format_follows_the_way_the_report_wrote_the_number() {
        let euro = "#,##0 \"\u{20ac}\"";
        let cell = Cell::number("1.234 \u{20ac}", 1234.0);
        assert_eq!(code_for(&cell, euro), Some(signed(euro)));
        let cents = Cell::number("12,50 \u{20ac}", 12.5);
        assert!(code_for(&cents, euro).is_some_and(|code| code.contains("0.00")));
        let share = Cell::number("37,9 %", 0.379);
        assert_eq!(code_for(&share, euro), Some("0.0%".to_string()));
        assert_eq!(code_for(&Cell::number("12", 12.0), euro), None);
        assert_eq!(code_for(&Cell::text("n/a"), euro), None);
    }
}
