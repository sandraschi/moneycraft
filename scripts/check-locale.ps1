<#
.SYNOPSIS
    Checks one translated catalog (i18n/<code>.tsv) against i18n/en.tsv.

.DESCRIPTION
    Read-only. Reports rows that are malformed, ids missing from or unknown to
    the English catalog, duplicate ids, placeholders ({name}) or escapes (\n)
    that differ from the English row, and rows whose text is identical to
    English (a list to review, not an error). Exit code 1 when a problem is
    found.

.PARAMETER Code
    Locale code as in the file name, for example de or zh.

.PARAMETER Root
    Repository root. Defaults to the parent of this script's folder.

.EXAMPLE
    pwsh -NoProfile -File scripts/check-locale.ps1 -Code de
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Code,
    [string]$Root = (Split-Path -Parent $PSScriptRoot)
)

$ErrorActionPreference = 'Stop'

function Read-Catalog([string]$path) {
    $rows = [ordered]@{}
    $bad = [System.Collections.Generic.List[string]]::new()
    $n = 0
    foreach ($line in [System.IO.File]::ReadAllLines($path)) {
        $n++
        if ($line.Trim() -eq '' -or $line.StartsWith('#')) { continue }
        $cols = $line -split "`t"
        if ($cols.Count -ne 3 -or $cols[0] -ne '@id' -or $cols[2] -eq '') { $bad.Add("line ${n}: malformed"); continue }
        if ($rows.Contains($cols[1])) { $bad.Add("line ${n}: duplicate id $($cols[1])"); continue }
        $rows[$cols[1]] = $cols[2]
    }
    return @{ Rows = $rows; Bad = $bad }
}

function Get-Marks([string]$text) {
    $marks = [regex]::Matches($text, '\{[a-z_0-9]+\}|\\n|\\t') | ForEach-Object { $_.Value } | Sort-Object
    return ($marks -join ' ')
}

$en = Read-Catalog (Join-Path $Root 'i18n/en.tsv')
$loc = Read-Catalog (Join-Path $Root "i18n/$Code.tsv")
$problems = [System.Collections.Generic.List[string]]::new()
$problems.AddRange($loc.Bad)
$skip = @('test.fallback_only')

foreach ($id in $en.Rows.Keys) {
    if ($skip -contains $id) { continue }
    if (-not $loc.Rows.Contains($id)) { $problems.Add("missing id $id"); continue }
    $a = Get-Marks $en.Rows[$id]; $b = Get-Marks $loc.Rows[$id]
    if ($a -cne $b) { $problems.Add("placeholders differ in ${id}: en [$a] $Code [$b]") }
    $enLead = $en.Rows[$id].Length - $en.Rows[$id].TrimStart(' ').Length
    $locLead = $loc.Rows[$id].Length - $loc.Rows[$id].TrimStart(' ').Length
    if ($enLead -ne $locLead) { $problems.Add("leading spaces differ in $id") }
}
foreach ($id in $loc.Rows.Keys) {
    if ($id -eq 'language.name') { continue }
    if (-not $en.Rows.Contains($id)) { $problems.Add("unknown id $id") }
}
$raw = [System.IO.File]::ReadAllBytes((Join-Path $Root "i18n/$Code.tsv"))
if ($raw -contains 13) { $problems.Add('file has CR bytes; must be LF only') }
if ($raw.Length -ge 3 -and $raw[0] -eq 0xEF -and $raw[1] -eq 0xBB -and $raw[2] -eq 0xBF) { $problems.Add('file has a BOM') }
$text = [System.Text.Encoding]::UTF8.GetString($raw)
foreach ($ch in @([char]0x2014, [char]0x2013)) {
    if ($text.Contains($ch)) { $problems.Add(('file contains dash U+{0:X4}; use an ASCII hyphen unless the English row has the same character' -f [int]$ch)) }
}

$same = @($en.Rows.Keys | Where-Object { $loc.Rows.Contains($_) -and $loc.Rows[$_] -ceq $en.Rows[$_] })
Write-Output "$Code rows=$($loc.Rows.Count) english=$($en.Rows.Count) identical-to-english=$($same.Count) problems=$($problems.Count)"
$problems | Select-Object -First 60 | ForEach-Object { Write-Output "PROBLEM $_" }
if ($problems.Count -gt 0) { exit 1 }
