# Regenerate the static brand assets from the same geometry as the in-app mark
# (crates/kaelis-gui/src/mark.rs). Run from the repository root:
#   powershell -NoProfile -File tools/make-brand-assets.ps1
#
# Outputs: assets/kaelis-mark.png (1024 px master), assets/kaelis.ico (16-256 px),
#          the 192/512 PWA icons (site/assets/kaelis-mark-192.png and
#          kaelis-mark-512.png), a 180 px touch icon and the 1200x630 social card.
#
# The mark is an aurora crystal with a glowing core: fourteen flat facets cut
# one tall shard, drawn on a fully transparent canvas with no plate. Keep these
# points in sync with crates/kaelis-gui/src/mark.rs and
# site/assets/kaelis-mark.svg.

Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$accent = [System.Drawing.Color]::FromArgb(255, 112, 152, 255)
$crownL = [System.Drawing.Color]::FromArgb(255, 232, 242, 255)
$crownR = [System.Drawing.Color]::FromArgb(255, 194, 215, 255)
$tableL = [System.Drawing.Color]::FromArgb(255, 244, 248, 255)
$tableR = [System.Drawing.Color]::FromArgb(255, 169, 201, 255)
$shoulderL = [System.Drawing.Color]::FromArgb(255, 143, 240, 225)
$midL = [System.Drawing.Color]::FromArgb(255, 85, 220, 203)
$shoulderR = [System.Drawing.Color]::FromArgb(255, 157, 189, 255)
$midR = [System.Drawing.Color]::FromArgb(255, 112, 152, 255)
$coreR = [System.Drawing.Color]::FromArgb(255, 232, 244, 255)
$coreL = [System.Drawing.Color]::FromArgb(255, 184, 255, 243)
$lowerL = [System.Drawing.Color]::FromArgb(255, 47, 179, 166)
$violet = [System.Drawing.Color]::FromArgb(255, 161, 136, 255)
$deep = [System.Drawing.Color]::FromArgb(255, 74, 104, 238)
$indigo = [System.Drawing.Color]::FromArgb(255, 52, 70, 196)

# Crystal outline, crown table and aurora core in the 128 px design grid.
$A = @(62.0, 4.0); $B = @(94.0, 22.0); $C = @(106.0, 56.0); $D = @(96.0, 88.0)
$E = @(58.0, 124.0); $F = @(26.0, 96.0); $G = @(20.0, 58.0); $H = @(36.0, 24.0)
$T1 = @(62.0, 16.0); $T2 = @(82.0, 30.0); $T3 = @(58.0, 46.0); $T4 = @(42.0, 32.0)
$C1 = @(58.0, 50.0); $C2 = @(74.0, 68.0); $C3 = @(56.0, 98.0); $C4 = @(40.0, 74.0)

$facets = @(
    @($A, $H, $T4, $T1),
    @($A, $T1, $T2, $B),
    @($T1, $T4, $T3),
    @($T1, $T3, $T2),
    @($H, $G, $T4),
    @($T4, $G, $C4, $C1, $T3),
    @($B, $C, $T2),
    @($T2, $C, $C2, $C1, $T3),
    @($C1, $C2, $C3),
    @($C1, $C3, $C4),
    @($G, $F, $C4),
    @($C4, $F, $E, $C3),
    @($C, $D, $C2),
    @($C2, $D, $E, $C3)
)
$facetColors = @($crownL, $crownR, $tableL, $tableR, $shoulderL, $midL, $shoulderR, $midR, $coreR, $coreL, $lowerL, $violet, $deep, $indigo)

function New-MarkBitmap([int]$size) {
    $bitmap = New-Object System.Drawing.Bitmap $size, $size
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $graphics.Clear([System.Drawing.Color]::Transparent)
    $k = $size / 128.0

    for ($index = 0; $index -lt $facets.Count; $index++) {
        $facet = $facets[$index]
        $points = [System.Drawing.PointF[]]($facet | ForEach-Object {
            New-Object System.Drawing.PointF ([single]($_[0] * $k)), ([single]($_[1] * $k))
        })
        $brush = New-Object System.Drawing.SolidBrush $facetColors[$index]
        $graphics.FillPolygon($brush, $points)
        $brush.Dispose()
    }

    $graphics.Dispose()
    return $bitmap
}

function Save-MarkPng([string]$path, [int]$size) {
    $bitmap = New-MarkBitmap $size
    $bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
    Write-Host "wrote $path ($size px)"
}

# 32-bit BMP payload: the uncompressed form every Windows icon surface and
# installer reads. Alpha rides in the fourth byte and the AND mask marks fully
# transparent pixels, so the icon stays crisp on light and dark shells alike.
function Write-IconDib($bitmap, $stream) {
    $size = $bitmap.Width
    $rowBytes = $size * 4
    $maskBytes = [int]([math]::Ceiling($size / 32.0) * 4)
    $writer = New-Object System.IO.BinaryWriter ($stream, [System.Text.Encoding]::UTF8, $true)
    $writer.Write([UInt32]40)
    $writer.Write([Int32]$size)
    $writer.Write([Int32]($size * 2))
    $writer.Write([UInt16]1)
    $writer.Write([UInt16]32)
    $writer.Write([UInt32]0)
    $writer.Write([UInt32]($rowBytes * $size + $maskBytes * $size))
    $writer.Write([Int32]0)
    $writer.Write([Int32]0)
    $writer.Write([UInt32]0)
    $writer.Write([UInt32]0)
    for ($y = $size - 1; $y -ge 0; $y--) {
        for ($x = 0; $x -lt $size; $x++) {
            $pixel = $bitmap.GetPixel($x, $y)
            $writer.Write([byte]$pixel.B)
            $writer.Write([byte]$pixel.G)
            $writer.Write([byte]$pixel.R)
            $writer.Write([byte]$pixel.A)
        }
    }
    for ($y = $size - 1; $y -ge 0; $y--) {
        $mask = New-Object byte[] $maskBytes
        for ($x = 0; $x -lt $size; $x++) {
            if ($bitmap.GetPixel($x, $y).A -lt 128) {
                $mask[[int][math]::Floor($x / 8)] = $mask[[int][math]::Floor($x / 8)] -bor (0x80 -shr ($x % 8))
            }
        }
        $writer.Write($mask)
    }
    $writer.Flush()
}

# ICO container: BMP entries up to 128 px for universal support, PNG for 256 px.
function Save-MarkIco([string]$path, [int[]]$sizes) {
    $payloads = @()
    foreach ($size in $sizes) {
        $bitmap = New-MarkBitmap $size
        $stream = New-Object System.IO.MemoryStream
        if ($size -gt 64) {
            # 128 and 256 are PNG to keep the file small; every size the shell
            # and installers actually request stays BMP for older tools.
            $bitmap.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
        } else {
            Write-IconDib $bitmap $stream
        }
        $payloads += , $stream.ToArray()
        $stream.Dispose()
        $bitmap.Dispose()
    }
    $file = [System.IO.File]::Create($path)
    $writer = New-Object System.IO.BinaryWriter $file
    $writer.Write([UInt16]0)
    $writer.Write([UInt16]1)
    $writer.Write([UInt16]$sizes.Count)
    $offset = 6 + 16 * $sizes.Count
    for ($index = 0; $index -lt $sizes.Count; $index++) {
        $size = $sizes[$index]
        $writer.Write([byte]$(if ($size -ge 256) { 0 } else { $size }))
        $writer.Write([byte]$(if ($size -ge 256) { 0 } else { $size }))
        $writer.Write([byte]0)
        $writer.Write([byte]0)
        $writer.Write([UInt16]1)
        $writer.Write([UInt16]32)
        $writer.Write([UInt32]$payloads[$index].Length)
        $writer.Write([UInt32]$offset)
        $offset += $payloads[$index].Length
    }
    foreach ($payload in $payloads) {
        $writer.Write($payload)
    }
    $writer.Dispose()
    $file.Dispose()
    Write-Host "wrote $path ($($sizes -join ', ') px)"
}

Save-MarkPng (Join-Path $root "assets/kaelis-mark.png") 1024
Save-MarkPng (Join-Path $root "site/assets/kaelis-mark-192.png") 192
Save-MarkPng (Join-Path $root "site/assets/kaelis-mark-512.png") 512
Save-MarkPng (Join-Path $root "site/assets/kaelis-touch.png") 180
Save-MarkIco (Join-Path $root "assets/kaelis.ico") @(16, 20, 24, 32, 40, 48, 64, 128, 256)

# Social card: one mark, one line, no clutter. Text lives in the card, never in
# the icon itself.
function Save-SocialCard([string]$path) {
    $w = 1200; $h = 630
    $bitmap = New-Object System.Drawing.Bitmap $w, $h
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $graphics.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic

    $bounds = New-Object System.Drawing.Rectangle 0, 0, $w, $h
    $background = New-Object System.Drawing.Drawing2D.LinearGradientBrush $bounds, ([System.Drawing.Color]::FromArgb(255, 8, 9, 12)), ([System.Drawing.Color]::FromArgb(255, 12, 18, 31)), 20
    $graphics.FillRectangle($background, $bounds)

    $glowPath = New-Object System.Drawing.Drawing2D.GraphicsPath
    $glowPath.AddEllipse(-140, -40, 760, 760)
    $glow = New-Object System.Drawing.Drawing2D.PathGradientBrush $glowPath
    $glow.CenterColor = [System.Drawing.Color]::FromArgb(74, 61, 130, 246)
    $glow.SurroundColors = @([System.Drawing.Color]::FromArgb(0, 61, 130, 246))
    $graphics.FillPath($glow, $glowPath)

    $mark = New-MarkBitmap 1024
    $graphics.DrawImage($mark, 78, 215, 200, 200)

    try {
        $family = New-Object System.Drawing.FontFamily 'Segoe UI'
    } catch {
        $family = New-Object System.Drawing.FontFamily 'Arial'
    }
    $titleFont = New-Object System.Drawing.Font $family, 92, ([System.Drawing.FontStyle]::Bold), ([System.Drawing.GraphicsUnit]::Pixel)
    $taglineFont = New-Object System.Drawing.Font $family, 34, ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
    $detailFont = New-Object System.Drawing.Font $family, 20, ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
    $titleBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 241, 244, 248))
    $mutedBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 152, 160, 174))
    $accentBrush = New-Object System.Drawing.SolidBrush $accent

    $graphics.DrawString('Kaelis', $titleFont, $titleBrush, 320, 224)
    $graphics.DrawString('Minecraft, at full speed.', $taglineFont, $mutedBrush, 324, 350)
    $graphics.FillRectangle($accentBrush, 324, 414, 56, 4)
    $graphics.DrawString('Native launcher for Windows, macOS, and Linux', $detailFont, $mutedBrush, 324, 446)

    $encoder = [System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object { $_.MimeType -eq 'image/jpeg' }
    $parameters = New-Object System.Drawing.Imaging.EncoderParameters 1
    $parameters.Param[0] = New-Object System.Drawing.Imaging.EncoderParameter ([System.Drawing.Imaging.Encoder]::Quality, 92)
    $bitmap.Save($path, $encoder, $parameters)

    $parameters.Dispose()
    $titleFont.Dispose(); $taglineFont.Dispose(); $detailFont.Dispose(); $family.Dispose()
    $titleBrush.Dispose(); $mutedBrush.Dispose(); $accentBrush.Dispose()
    $glow.Dispose(); $glowPath.Dispose(); $background.Dispose(); $mark.Dispose()
    $graphics.Dispose(); $bitmap.Dispose()
    Write-Host "wrote $path (1200x630)"
}

Save-SocialCard (Join-Path $root "site/assets/og-kaelis.jpg")
