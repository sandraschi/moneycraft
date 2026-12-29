<#
.SYNOPSIS
    Sets or adds rows in one i18n catalog from a small TSV of id and text.

.DESCRIPTION
    Reads rows of "id<TAB>text" from -RowsFile and writes them into
    i18n/<Code>.tsv: an existing id gets the new text in place, a new id is
    appended. The catalog stays UTF-8 without BOM with LF line ends. Without
    -Execute it only reports what would change. A timestamped .bak copy of the
    catalog is written before the first change.

.PARAMETER Code
    Catalog to change: en, de, fr, es, ja, ko or zh.

.PARAMETER RowsFile
    UTF-8 file with one "id<TAB>text" per line. Lines starting with # are skipped.

.PARAMETER Execute
    Write the changes. Without it the script is a dry run.

.EXAMPLE
    pwsh -NoProfile -File scripts/set-catalog-rows.ps1 -Code de -RowsFile rows-de.tsv -Execute
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('en', 'de', 'fr', 'es', 'ja', 'ko', 'zh')][string]$Code,
    [Parameter(Mandatory)][string]$RowsFile,
    [switch]$Execute
)
$ErrorActionPreference = 'Stop'
$encoding = [System.Text.UTF8Encoding]::new($false)
$repoRoot = Split-Path -Parent $PSScriptRoot
$catalogPath = Join-Path $repoRoot "i18n\$Code.tsv"
if (-not (Test-Path $catalogPath)) { throw "Catalog not found: $catalogPath" }
if (-not (Test-Path $RowsFile)) { throw "Rows file not found: $RowsFile" }

$lines = [System.Collections.Generic.List[string]]::new()
foreach ($line in ([System.IO.File]::ReadAllText($catalogPath) -replace "`r`n", "`n").TrimEnd("`n").Split("`n")) {
    $lines.Add($line)
}
$index = @{}
for ($i = 0; $i -lt $lines.Count; $i++) {
    $parts = $lines[$i].Split("`t", 3)
    if ($parts.Count -eq 3 -and $parts[0] -eq '@id') { $index[$parts[1]] = $i }
}

$changed = 0; $added = 0; $same = 0
foreach ($row in ([System.IO.File]::ReadAllText($RowsFile) -replace "`r`n", "`n").Split("`n")) {
    if ($row.Trim().Length -eq 0 -or $row.StartsWith('#')) { continue }
    $parts = $row.Split("`t", 2)
    if ($parts.Count -ne 2 -or $parts[0].Trim().Length -eq 0) { throw "Bad row (need id<TAB>text): $row" }
    $id = $parts[0].Trim()
    $newLine = "@id`t$id`t$($parts[1])"
    if ($index.ContainsKey($id)) {
        if ($lines[$index[$id]] -ceq $newLine) { $same++ } else { $lines[$index[$id]] = $newLine; $changed++ }
    }
    else {
        $index[$id] = $lines.Count
        $lines.Add($newLine)
        $added++
    }
}

if ($Execute -and ($changed + $added) -gt 0) {
    Copy-Item $catalogPath "$catalogPath.$(Get-Date -Format 'yyyyMMdd_HHmmss').bak"
    [System.IO.File]::WriteAllText($catalogPath, ($lines -join "`n") + "`n", $encoding)
}
$mode = if ($Execute) { 'written' } else { 'dry run' }
Write-Output "$Code changed=$changed added=$added unchanged=$same ($mode)"
