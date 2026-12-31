# Report exports

Written: 2026-12-30. Checked by running every kind on 2026-12-30 with WordCraft 0.21.0,
GridCraft 0.20.0, DesignCraft 0.23.0 and PdfCraft 0.23.2 (versions as listed in the craft
inventory of that day).

The Planner can write the whole plan down as a report: one section per tab, in the language
the window is set to, for the country that is selected.

## Kinds

| Kind | File | Made by | Needs |
| :--- | :--- | :--- | :--- |
| Web page | `.html` | MoneyCraft itself | nothing |
| PDF | `.pdf` | WordCraft | WordCraft installed |
| Word document | `.docx` | WordCraft | WordCraft installed |
| Excel workbook | `.xlsx` | GridCraft | GridCraft installed |
| Designed PDF | `.pdf` | DesignCraft (WordCraft prepares the text) | both installed |
| DesignCraft document | `.designcraft` | DesignCraft (WordCraft prepares the text) | both installed |

MoneyCraft does not contain a PDF, Word or Excel writer. It writes the report as a web page
and hands it to the other apps through their command-line tools. When an app is missing, its
menu entries are greyed out and say which app is not installed; the web page always works.

## In the window

Planner > **Export report** (in the row with the country and the tax year). Pick a kind. The
file is written to `Documents\MoneyCraft\` as `plan-<country>-<date>.<ending>` (the designed
PDF ends in `-designed.pdf`), and a line under the header shows the path with **Open** and
**Show in folder**. A second export on the same day replaces the first of the same kind.

## On the command line

```powershell
moneycraft --export-plan plan.html
```

```powershell
moneycraft --export-plan plan.pdf --country us --lang en
```

```powershell
moneycraft --export-plan plan.pdf --designed
```

| Option | Meaning |
| :--- | :--- |
| `--export-plan PATH` | Write the saved plan to PATH and exit. The ending picks the kind: `.html`, `.pdf`, `.docx`, `.xlsx`, `.designcraft` |
| `--designed` | With a `.pdf`: the DesignCraft layout instead of the plain PDF |
| `--example` | The worked example instead of the saved plan |
| `--country at\|us` | The country to report; default is the one last used in the Planner |
| `--lang CODE` | The language of the report; default is the saved language |

Exit code 0 and `wrote <path>` on success; exit code 1 with one line of reason otherwise.

## What is in the report

Overview, income (Austria: with the three kinds of payslip), budget, emergency fund, debts,
health costs and student loans (USA only; loans only when a balance is entered), net worth,
goal, long-term saving with the year-by-year table, retirement. Each section ends with the
same scope notes the tabs show. The last lines name the tax year and say that it is an
estimate, not advice.

The workbook has one sheet per section. Amounts are numbers, not text, rounded as shown
(whole units, or cents where the tab shows cents); shares are fractions (0.285 for 28.5 %).

Layout of the workbook (since 2026-12-31):

- **Summary**, the first sheet: a title band, the key figures, "Where the month goes"
  (spending per group with bars in the cells and a bar chart), links to every other sheet,
  and the first year-by-year chart of the plan (long-term saving).
- **One sheet per section**, each with its own tab colour: title band, shaded head row,
  banded rows, currency and percent formats (negative amounts in red), notes in grey
  italics. A table that runs over years gets a line chart beside it.
- **Cash flow**: one row per amount of the month (group, item, per month, per year), income
  positive and spending negative, housing item by item, with a total row that is a formula.
  The head row stays in view when scrolling.
- **By group**: a PivotTable over the cash flow sheet, grouped by group and item, with
  subtotals and a grand total. It can be regrouped in GridCraft or Excel.

Limits: grid lines are hidden and no theme is set, so the colours are fixed and do not
follow a theme chosen later. The PivotTable's own labels ("Row Labels", "Grand Total") are
GridCraft's and stay English. The sheets were looked at as GridCraft renders them to PDF;
the file was not opened in Microsoft Excel.

Paper: A4 for Austria, US Letter for the USA, whatever the computer's region is.

## How the other apps are found

For each app, in this order: the environment variable, then `%ProgramFiles%\<App>\`, then
`%LOCALAPPDATA%\Programs\<App>\`, then the `PATH`.

| App | Tool | Environment variable |
| :--- | :--- | :--- |
| WordCraft | `wordcraft-cli` | `MONEYCRAFT_WORDCRAFT_CLI` |
| GridCraft | `gridcraft-cli` | `MONEYCRAFT_GRIDCRAFT_CLI` |
| DesignCraft | `designcraft-cli` | `MONEYCRAFT_DESIGNCRAFT_CLI` |

What is run:

- PDF and Word: `wordcraft-cli convert plan.html <out>` with `WORDCRAFT_REGION` set for the paper.
- Workbook: `gridcraft-cli run --script plan.jsonl --out <out>`; the script renames and adds
  sheets, writes the cells, styles them, and adds the charts and the PivotTable
  (`crates/moneycraft-core/src/planner/workbook.rs`).
- Designed PDF and DesignCraft document: WordCraft first turns the report (without its title)
  into a Word file; `designcraft-cli run` then makes a page with a colour band and the title
  in white, flows the Word file in below over as many pages as it needs, and exports.

A helper gets two minutes; after that it is stopped and the export fails with a message.
The in-between files are in a folder under the temp folder and are removed afterwards.

## Limits

- The designed layout is plainer than the plain PDF inside the tables: DesignCraft keeps the
  tables from the Word file with black rules, left-aligned numbers and half the page width.
  The band, the white title and the coloured section heads are set by MoneyCraft. The
  `.designcraft` file is there to go on designing by hand.
- The designed PDF is about 2 MB for a few pages (measured on 2026-12-30); the plain PDF
  about 0.1 MB.
- The report has no charts.
- The colours of the report are fixed (blue on white), not taken from the skin.
- No file chooser: the window always writes to `Documents\MoneyCraft\`. The command line
  writes where it is told.
- The browser build has no export.
- Not available from `moneycraft-cli plan` or the MCP tool `finance_plan`: the report is built
  from the Planner's saved state and its translated texts, which live in the desktop app.
- Other apps' versions than the ones named at the top were not tried. A changed command name
  in a later version would make that kind fail with the other app's message.
- PdfCraft is not used. It was used once by hand to look at the results.
