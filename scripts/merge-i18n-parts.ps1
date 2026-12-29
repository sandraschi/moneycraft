<#
.SYNOPSIS
    Merges the row files in i18n/parts into i18n/en.tsv.

.DESCRIPTION
    Each part file holds rows "@id<TAB>id<TAB>English text" written while the
    text of one screen was moved into the catalog. This script checks every
    row (three columns, non-empty text, no id twice across parts or already in
    en.tsv), then appends the rows to en.tsv sorted by id, grouped under one
    comment line per part. Without -Execute it only reports.

.PARAMETER Root
    Repository root. Defaults to the parent of this script's folder.

.PARAMETER Execute
    Write en.tsv. Without it the script previews and changes nothing.

.EXAMPLE
    pwsh -NoProfile -File scripts/merge-i18n-parts.ps1
    pwsh -NoProfile -File scripts/merge-i18n-parts.ps1 -Execute
#>
[CmdletBinding()]
param(
    [string]$Root = (Split-Path -Parent $PSScriptRoot),
    [switch]$Execute
)

$ErrorActionPreference = 'Stop'
$enPath = Join-Path $Root 'i18n/en.tsv'
$partsDir = Join-Path $Root 'i18n/parts'
if (-not (Test-Path $partsDir)) { throw "No folder $partsDir" }

$seen = @{}
foreach ($line in [System.IO.File]::ReadAllLines($enPath)) {
    $cols = $line -split "`t"
    if ($cols.Count -ge 3 -and $cols[0] -eq '@id') { $seen[$cols[1]] = 'en.tsv' }
}

$problems = [System.Collections.Generic.List[string]]::new()
$blocks = [System.Collections.Generic.List[string]]::new()
$total = 0
foreach ($part in Get-ChildItem $partsDir -Filter '*.tsv' | Sort-Object Name) {
    $rows = [System.Collections.Generic.List[string]]::new()
    $lineNo = 0
    foreach ($line in [System.IO.File]::ReadAllLines($part.FullName)) {
        $lineNo++
        if ($line.Trim() -eq '' -or $line.StartsWith('#')) { continue }
        $cols = $line -split "`t"
        if ($cols.Count -ne 3 -or $cols[0] -ne '@id' -or $cols[1] -eq '' -or $cols[2] -eq '') {
            $problems.Add("$($part.Name):$lineNo malformed row")
            continue
        }
        if ($cols[1] -notmatch '^[a-z0-9_]+(\.[a-z0-9_]+)+$') {
            $problems.Add("$($part.Name):$lineNo bad id '$($cols[1])'")
        }
        if ($seen.ContainsKey($cols[1])) {
            $problems.Add("$($part.Name):$lineNo id '$($cols[1])' already in $($seen[$cols[1]])")
            continue
        }
        $seen[$cols[1]] = $part.Name
        $rows.Add($line)
    }
    $sorted = [string[]]$rows
    [Array]::Sort($sorted, [System.StringComparer]::Ordinal)
    $blocks.Add("# From $($part.BaseName)")
    $blocks.AddRange($sorted)
    $total += $sorted.Count
    Write-Output ('{0,5} rows  {1}' -f $sorted.Count, $part.Name)
}

if ($problems.Count -gt 0) {
    $problems | ForEach-Object { Write-Output "PROBLEM $_" }
    throw "$($problems.Count) problem(s); nothing written."
}

if ($Execute) {
    $existing = [System.IO.File]::ReadAllText($enPath).TrimEnd("`r", "`n") -replace "`r`n", "`n"
    $text = $existing + "`n" + ($blocks -join "`n") + "`n"
    [System.IO.File]::WriteAllText($enPath, $text, [System.Text.UTF8Encoding]::new($false))
    Write-Output "Wrote $total rows to $enPath"
} else {
    Write-Output "Preview: $total rows would be added to $enPath. Run with -Execute to write."
}
