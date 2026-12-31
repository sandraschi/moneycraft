//! The plan report and its exports: the page, the sheets, and the command
//! scripts handed to GridCraft and DesignCraft. No other app is run here.

use moneycraft_core::planner::export::{
    design_commands, export, workbook_script, ExportError, ExportKind, Helper,
};
use moneycraft_core::planner::{BookLabels, Cell, Flow, PlanReport, ReportSection, ReportTable};
use std::path::Path;

fn sample() -> PlanReport {
    let mut overview = ReportSection::new("Overview");
    overview.line("Net pay per month", Cell::number("$5,135", 5135.0));
    overview.line("Emergency fund", Cell::text("2.1 of 6 months"));
    let mut loans = ReportSection::new("Loans: A/B [test]");
    loans.table = Some(ReportTable {
        headers: vec!["Plan".into(), "Per month".into()],
        rows: vec![vec![
            Cell::text("Standard"),
            Cell::number("$340.95", 340.95),
        ]],
    });
    loans.note("Federal loans only.");
    PlanReport {
        title: "My plan 2026, USA".into(),
        subtitle: "Written on 2026-12-30.".into(),
        language: "en".into(),
        letter_paper: true,
        accent: "#1f4fd8".into(),
        line_heads: ("Item".into(), "Value".into()),
        sections: vec![overview, loans, ReportSection::new("Empty")],
        footer: vec!["Not tax advice.".into()],
        flows: vec![
            Flow::new("Income", "Net income", 5200.0),
            Flow::new("Housing", "Rent", -1500.0),
            Flow::new("Housing", "Heating", -90.0),
            Flow::new("Wants", "Wants", -1100.0),
        ],
        book: BookLabels::default(),
    }
}

#[test]
fn the_page_has_every_section_line_table_and_note() {
    let html = sample().to_html(true);
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("<html lang=\"en\">"));
    assert!(html.contains("<h1>My plan 2026, USA</h1>"));
    assert!(html.contains("<h2>Overview</h2>"));
    assert!(html.contains("<td>Net pay per month</td><td class=\"num\">$5,135</td>"));
    assert!(html.contains("<th>Plan</th><th class=\"num\">Per month</th>"));
    assert!(html.contains("<p class=\"note\">Federal loans only.</p>"));
    assert!(html.contains("<p class=\"note\">Not tax advice.</p>"));
}

#[test]
fn the_page_without_title_starts_at_the_first_section() {
    let html = sample().to_html(false);
    assert!(!html.contains("<h1>"));
    assert!(!html.contains("Written on 2026-12-30."));
    assert!(html.contains("<h2>Overview</h2>"));
}

#[test]
fn text_from_the_user_cannot_become_markup() {
    let mut report = sample();
    report.title = "A <b> & \"C\"".into();
    report.sections[0].line("<script>alert(1)</script>", Cell::text("x > y"));
    report.accent = "red; } body { display: none".into();
    let html = report.to_html(true);
    assert!(html.contains("A &lt;b&gt; &amp; &quot;C&quot;"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(html.contains("x &gt; y"));
    assert!(!html.contains("<script>"));
    // A colour that is not #rrggbb falls back to the default.
    assert!(!html.contains("display: none"));
    assert!(html.contains("color: #1f4fd8"));
}

#[test]
fn sheets_have_valid_distinct_names_and_skip_empty_sections() {
    let mut report = sample();
    report.sections.push(ReportSection {
        title: "overview".into(),
        lines: vec![("A".into(), Cell::text("b"))],
        ..ReportSection::default()
    });
    let sheets = report.sheets();
    let names: Vec<&str> = sheets.iter().map(|s| s.0.as_str()).collect();
    assert_eq!(names, ["Overview", "Loans  A B  test", "overview 2"]);
    // Lines come with their column heads; a table brings its own.
    assert_eq!(sheets[0].1.len(), 3);
    assert_eq!(sheets[0].1[1][1].value, Some(5135.0));
    assert_eq!(sheets[1].1[0][0].text, "Plan");
}

#[test]
fn a_long_title_is_cut_to_a_sheet_name_excel_accepts() {
    let mut report = sample();
    report.sections[0].title = "A very long section title that goes on and on".into();
    let name = &report.sheets()[0].0;
    assert!(name.chars().count() <= 31, "{name}");
}

#[test]
fn the_workbook_script_writes_numbers_as_numbers() {
    let script = workbook_script(&sample());
    let lines: Vec<&str> = script.lines().collect();
    assert_eq!(lines[0], r#"sheet.rename={"name":"Summary"}"#);
    assert!(script.contains(r#"["Net pay per month",5135.0]"#));
    assert!(script.contains(r#"["Emergency fund","2.1 of 6 months"]"#));
    assert!(script.contains(r#""parse":false"#));
    assert!(script.contains(r#"home.insertSheet={"before":1,"name":"Overview"}"#));
    assert!(script.contains(r#"home.insertSheet={"before":2,"name":"Loans  A B  test"}"#));
    assert!(script.contains(r#"["Standard",340.95]"#));
    // Dollars keep their sign in the number format, cents where written.
    assert!(script.contains(r##""code":"\"$\"#,##0;[Red]-\"$\"#,##0""##));
    assert!(script.contains(r##"\"$\"#,##0.00"##));
    // The note of a section is on its sheet.
    assert!(script.contains(r#"["Federal loans only."]"#));
    // The last step shows the summary again.
    assert_eq!(lines.last(), Some(&r#"sheet.activate={"sheet":"Summary"}"#));
    // Every line is `id={json}` with JSON that parses.
    for line in lines {
        let (id, params) = line.split_once('=').expect("id={json}");
        assert!(!id.is_empty());
        serde_json::from_str::<serde_json::Value>(params).expect("valid JSON");
    }
}

#[test]
fn the_workbook_has_a_summary_a_cash_flow_sheet_and_a_pivot() {
    let script = workbook_script(&sample());
    // The summary links to every other sheet and charts the spending.
    for sheet in ["Overview", "Loans  A B  test", "Cash flow", "By group"] {
        assert!(
            script.contains(&format!(r##"=HYPERLINK(\"#'{sheet}'!A1\""##)),
            "{sheet}"
        );
    }
    assert!(script.contains(r#"["Housing",1590.0]"#));
    assert!(script.contains(r#"["Wants",1100.0]"#));
    assert!(script.contains(r#""type":"bar""#));
    // One row per amount, a year column and a total that is a formula.
    assert!(script.contains(r#"["Housing","Rent",-1500.0,-18000.0]"#));
    assert!(script.contains(r#"["Total",null,"=SUM(C4:C7)","=SUM(D4:D7)"]"#));
    // The PivotTable reads exactly the head and the four rows.
    assert!(script.contains("insert.pivotTable="));
    assert!(script.contains(r#""source":"'Cash flow'!$A$3:$D$7""#));
    assert!(script.contains(r#""destination":"'By group'!A3""#));
}

#[test]
fn a_report_without_flows_gets_no_cash_flow_sheet_or_pivot() {
    let mut report = sample();
    report.flows.clear();
    let script = workbook_script(&report);
    assert!(!script.contains("insert.pivotTable"));
    assert!(!script.contains("Cash flow"));
    assert!(!script.contains("insert.chart"));
    assert!(script.contains(r#"sheet.rename={"name":"Summary"}"#));
}

#[test]
fn a_section_named_like_a_fixed_sheet_gets_its_own_name() {
    let mut report = sample();
    report.sections[0].title = "Summary".into();
    let script = workbook_script(&report);
    assert!(script.contains(r#"home.insertSheet={"before":1,"name":"Summary 2"}"#));
}

#[test]
fn a_table_over_years_gets_a_line_chart_and_one_format_per_column() {
    let mut report = sample();
    let mut savings = ReportSection::new("Savings");
    savings.table = Some(ReportTable {
        headers: vec!["Year".into(), "Balance".into()],
        rows: (1..=4)
            .map(|year| {
                vec![
                    Cell::number(year.to_string(), f64::from(year)),
                    Cell::number("$1,000", 1000.0 * f64::from(year)),
                ]
            })
            .collect(),
    });
    report.sections.push(savings);
    let script = workbook_script(&report);
    assert!(script.contains(r#""type":"line""#));
    assert!(script.contains(r#""range":"B3:B7""#));
    // Once on its own sheet and once moved to the summary; the loans
    // table starts with text, so it gets no chart.
    assert_eq!(script.matches(r#""type":"line""#).count(), 2);
    assert!(script.contains(r#"chart.move={"at":"D21","sheet":"Summary"}"#));
    assert!(script.contains(r#""categories":"'Savings'!A4:A7""#));
}

#[test]
fn the_design_commands_follow_the_paper_and_carry_the_title() {
    let mut report = sample();
    report.title = "Plan \"A\" \\ 2026".into();
    let letter = design_commands(&report, Path::new(r"C:\tmp\body.docx"));
    assert!(letter[0].contains(r#""preset":"Letter""#));
    assert!(letter.iter().any(|c| c.contains("C:/tmp/body.docx")));
    let title = letter
        .iter()
        .find(|c| c.starts_with("text.insert="))
        .expect("the title is typed");
    let params: serde_json::Value =
        serde_json::from_str(title.split_once('=').expect("id=json").1).expect("valid JSON");
    assert_eq!(params["text"], "Plan \"A\" \\ 2026");
    report.letter_paper = false;
    let a4 = design_commands(&report, Path::new("body.docx"));
    assert!(a4[0].contains(r#""preset":"A4""#));
}

#[test]
fn the_file_ending_picks_the_kind() {
    let kind = |name: &str, designed| ExportKind::from_path(Path::new(name), designed);
    assert_eq!(kind("a.HTML", false), Some(ExportKind::Html));
    assert_eq!(kind("a.pdf", false), Some(ExportKind::Pdf));
    assert_eq!(kind("a.pdf", true), Some(ExportKind::DesignedPdf));
    assert_eq!(kind("a.docx", false), Some(ExportKind::Word));
    assert_eq!(kind("a.xlsx", true), Some(ExportKind::Workbook));
    assert_eq!(kind("a.designcraft", false), Some(ExportKind::DesignFile));
    assert_eq!(kind("a.txt", false), None);
    assert_eq!(kind("noending", false), None);
    assert!(ExportKind::Html.helpers().is_empty());
    assert_eq!(
        ExportKind::DesignedPdf.helpers(),
        [Helper::WordCraft, Helper::DesignCraft]
    );
}

#[test]
fn the_page_is_written_and_a_missing_app_is_named() {
    let dir = std::env::temp_dir().join(format!("moneycraft-report-test-{}", std::process::id()));
    let page = dir.join("sub").join("plan.html");
    export(&sample(), ExportKind::Html, &page).expect("the page needs no other app");
    assert!(std::fs::read_to_string(&page)
        .expect("written")
        .contains("<h2>Overview</h2>"));

    // Point GridCraft at a file that is not there: the export must say
    // which app is missing and write nothing.
    std::env::set_var(Helper::GridCraft.env_var(), dir.join("no-such-tool.exe"));
    let book = dir.join("plan.xlsx");
    let result = export(&sample(), ExportKind::Workbook, &book);
    std::env::remove_var(Helper::GridCraft.env_var());
    assert_eq!(result, Err(ExportError::HelperMissing(Helper::GridCraft)));
    let message = result.expect_err("missing").to_string();
    assert!(message.contains("GridCraft") && message.contains("MONEYCRAFT_GRIDCRAFT_CLI"));
    assert!(!book.exists());
    let _ = std::fs::remove_dir_all(dir);
}
