# Verify that every copy of the Kaelis mark paints the same 14 facets.
#
# Sources compared, in polygon order, with point coordinates and fill colour:
#   crates/kaelis-gui/src/mark.rs   the in-app mark (canonical)
#   tools/make-brand-assets.ps1     the icon, PNG and social card generator
#   site/assets/kaelis-mark.svg     the standalone SVG
#   site/index.html                 the header and the footer inline SVGs
#
# Run from anywhere:
#   powershell -NoProfile -File tools/check-mark.ps1
# CI runs the same script in the "Site assets" job.

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$invariant = [System.Globalization.CultureInfo]::InvariantCulture

function Format-Number([double]$value) {
    return $value.ToString('0.####', $invariant)
}

function ConvertTo-Hex([int]$red, [int]$green, [int]$blue) {
    return ('#{0:x2}{1:x2}{2:x2}' -f $red, $green, $blue)
}

function Read-Source([string]$relative) {
    $path = Join-Path $root $relative
    if (-not (Test-Path -LiteralPath $path)) {
        throw "file not found: $relative"
    }
    return [System.IO.File]::ReadAllText($path)
}

function Get-RustFacets([string]$raw) {
    # Drop comments first: a commented-out facet or point is not painted.
    $text = [regex]::Replace($raw, '(?s)/\*.*?\*/', '')
    $text = [regex]::Replace($text, '(?m)//[^\r\n]*', '')
    $colors = @{}
    $colorPattern = '(?m)^\s*const\s+([A-Z0-9_]+)\s*:\s*egui::Color32\s*=\s*egui::Color32::from_rgb\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\);'
    foreach ($match in [regex]::Matches($text, $colorPattern)) {
        $colors[$match.Groups[1].Value.ToLowerInvariant()] = ConvertTo-Hex ([int]$match.Groups[2].Value) ([int]$match.Groups[3].Value) ([int]$match.Groups[4].Value)
    }
    $points = @{}
    $pointPattern = '(?m)^\s*const\s+([A-Z0-9_]+)\s*:\s*\(f32,\s*f32\)\s*=\s*\(\s*(-?[\d.]+)\s*,\s*(-?[\d.]+)\s*\);'
    foreach ($match in [regex]::Matches($text, $pointPattern)) {
        $points[$match.Groups[1].Value.ToLowerInvariant()] = (Format-Number ([double]$match.Groups[2].Value)) + ',' + (Format-Number ([double]$match.Groups[3].Value))
    }
    $block = [regex]::Match($text, '(?m)^\s*const\s+FACETS\s*:[^=]*=\s*\[(.*?)\r?\n\];', [System.Text.RegularExpressions.RegexOptions]::Singleline)
    if (-not $block.Success) {
        throw 'FACETS array not found'
    }
    $facets = @()
    foreach ($match in [regex]::Matches($block.Groups[1].Value, '(?m)^\s*\(&\[([^\]]+)\]\s*,\s*([A-Z0-9_]+)\s*\)')) {
        $coords = @()
        foreach ($rawName in ($match.Groups[1].Value -split '\s*,\s*')) {
            $name = $rawName.Trim().ToLowerInvariant()
            if (-not $points.ContainsKey($name)) {
                throw "unknown point '$rawName'"
            }
            $coords += $points[$name]
        }
        $colorName = $match.Groups[2].Value.ToLowerInvariant()
        if (-not $colors.ContainsKey($colorName)) {
            throw "unknown colour '$($match.Groups[2].Value)'"
        }
        $facets += (($coords -join ' ') + ' ' + $colors[$colorName])
    }
    return $facets
}

function Get-PowerShellFacets([string]$raw) {
    # Drop comments first: a commented-out facet or point is not painted.
    $text = [regex]::Replace($raw, '(?s)<#.*?#>', '')
    $text = [regex]::Replace($text, '(?m)^\s*#.*$', '')
    $colors = @{}
    # Statements may share a line after a semicolon; comments are already gone.
    $colorPattern = '\$(\w+)\s*=\s*\[System\.Drawing\.Color\]::FromArgb\(\s*255\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)'
    foreach ($match in [regex]::Matches($text, $colorPattern)) {
        $colors[$match.Groups[1].Value.ToLowerInvariant()] = ConvertTo-Hex ([int]$match.Groups[2].Value) ([int]$match.Groups[3].Value) ([int]$match.Groups[4].Value)
    }
    $points = @{}
    $pointPattern = '\$([A-Za-z]\w*)\s*=\s*@\(\s*(-?[\d.]+)\s*,\s*(-?[\d.]+)\s*\)'
    foreach ($match in [regex]::Matches($text, $pointPattern)) {
        $points[$match.Groups[1].Value.ToLowerInvariant()] = (Format-Number ([double]$match.Groups[2].Value)) + ',' + (Format-Number ([double]$match.Groups[3].Value))
    }
    $facetsBlock = [regex]::Match($text, '(?m)^\s*\$facets\s*=\s*@\((.*?)\r?\n\)', [System.Text.RegularExpressions.RegexOptions]::Singleline)
    if (-not $facetsBlock.Success) {
        throw 'facets list not found'
    }
    $colorList = [regex]::Match($text, '(?m)^\s*\$facetColors\s*=\s*@\(([^)]+)\)')
    if (-not $colorList.Success) {
        throw 'facetColors list not found'
    }
    $colorNames = @()
    foreach ($rawName in ($colorList.Groups[1].Value -split '\s*,\s*')) {
        $name = $rawName.Trim().TrimStart('$')
        if ($name) {
            $colorNames += $name.ToLowerInvariant()
        }
    }
    $polygons = @()
    foreach ($match in [regex]::Matches($facetsBlock.Groups[1].Value, '(?m)^\s*@\(\s*(\$[A-Za-z]\w*(?:\s*,\s*\$[A-Za-z]\w*)+)\s*\)')) {
        $coords = @()
        foreach ($rawName in ($match.Groups[1].Value -split '\s*,\s*')) {
            $name = $rawName.Trim().TrimStart('$').ToLowerInvariant()
            if (-not $points.ContainsKey($name)) {
                throw "unknown point '$rawName'"
            }
            $coords += $points[$name]
        }
        $polygons += ($coords -join ' ')
    }
    if ($polygons.Count -ne $colorNames.Count) {
        throw "$($polygons.Count) polygons but $($colorNames.Count) colours"
    }
    $facets = @()
    for ($index = 0; $index -lt $polygons.Count; $index++) {
        $colorName = $colorNames[$index]
        if (-not $colors.ContainsKey($colorName)) {
            throw "unknown colour '$colorName'"
        }
        $facets += ($polygons[$index] + ' ' + $colors[$colorName])
    }
    return $facets
}

function ConvertTo-NormalizedPoints([string]$raw) {
    $pairs = @()
    foreach ($pair in ($raw.Trim() -split '\s+')) {
        $xy = $pair -split ','
        if ($xy.Count -ne 2) {
            throw "bad point '$pair'"
        }
        $pairs += (Format-Number ([double]$xy[0])) + ',' + (Format-Number ([double]$xy[1]))
    }
    return ($pairs -join ' ')
}

function Get-SvgFacets([string]$text) {
    $facets = @()
    foreach ($tag in [regex]::Matches($text, '<polygon\b[^>]*/>')) {
        $points = [regex]::Match($tag.Value, '\bpoints="([^"]+)"')
        $fill = [regex]::Match($tag.Value, '\bfill="(#[0-9A-Fa-f]{6})"')
        if (-not $points.Success -or -not $fill.Success) {
            throw "polygon without points and fill: $($tag.Value.Trim())"
        }
        $facets += ((ConvertTo-NormalizedPoints $points.Groups[1].Value) + ' ' + $fill.Groups[1].Value.ToLowerInvariant())
    }
    return $facets
}

$sources = New-Object System.Collections.Generic.List[object]
$failures = New-Object System.Collections.Generic.List[string]

function Add-Source([string]$name, [object[]]$facets) {
    if ($null -eq $facets -or @($facets).Count -ne 14) {
        $count = 0
        if ($null -ne $facets) {
            $count = @($facets).Count
        }
        $script:failures.Add("$name`: expected 14 facets, found $count")
        return
    }
    $script:sources.Add(@{ Name = $name; Facets = @($facets) })
}

try {
    Add-Source 'mark.rs' (Get-RustFacets (Read-Source 'crates/kaelis-gui/src/mark.rs'))
} catch {
    $failures.Add("mark.rs: $($_.Exception.Message)")
}
try {
    Add-Source 'make-brand-assets.ps1' (Get-PowerShellFacets (Read-Source 'tools/make-brand-assets.ps1'))
} catch {
    $failures.Add("make-brand-assets.ps1: $($_.Exception.Message)")
}
try {
    Add-Source 'kaelis-mark.svg' (Get-SvgFacets (Read-Source 'site/assets/kaelis-mark.svg'))
} catch {
    $failures.Add("kaelis-mark.svg: $($_.Exception.Message)")
}
try {
    $page = Read-Source 'site/index.html'
    $blocks = [regex]::Matches($page, '<svg\b[^>]*viewBox="0 0 128 128"[^>]*>(.*?)</svg>', [System.Text.RegularExpressions.RegexOptions]::Singleline)
    if ($blocks.Count -ne 2) {
        $failures.Add("site/index.html: expected 2 inline mark SVGs, found $($blocks.Count)")
    } else {
        Add-Source 'site/index.html header SVG' (Get-SvgFacets $blocks[0].Groups[1].Value)
        Add-Source 'site/index.html footer SVG' (Get-SvgFacets $blocks[1].Groups[1].Value)
    }
} catch {
    $failures.Add("site/index.html: $($_.Exception.Message)")
}

if ($sources.Count -gt 0) {
    $canonical = $sources[0]
    for ($sourceIndex = 1; $sourceIndex -lt $sources.Count; $sourceIndex++) {
        $other = $sources[$sourceIndex]
        for ($facetIndex = 0; $facetIndex -lt 14; $facetIndex++) {
            $expected = $canonical.Facets[$facetIndex]
            $actual = $other.Facets[$facetIndex]
            if ($expected -ne $actual) {
                $failures.Add("$($other.Name) facet $($facetIndex + 1): expected '$expected', found '$actual'")
            }
        }
    }
}

if ($failures.Count -gt 0) {
    foreach ($failure in $failures) {
        Write-Host "FAIL $failure"
    }
    Write-Host "mark facets differ across sources"
    exit 1
}

$names = @($sources | ForEach-Object { $_.Name })
Write-Host "mark facets match: 14 polygons in $($names -join ', ')"
exit 0
