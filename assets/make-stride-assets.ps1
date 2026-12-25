# Generates Stride Browser icon & logo assets directly from the supplied
# "Glowing Swift Wing App Icon.png" without redrawing or distorting the artwork.
param(
    [string]$Source = "$PSScriptRoot\..\Glowing Swift Wing App Icon.png"
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

if (-not (Test-Path $Source)) {
    throw "Logo source not found: $Source"
}

$raw = [Drawing.Bitmap]::FromFile((Resolve-Path $Source).Path)
$w = $raw.Width
$h = $raw.Height
$n = [Math]::Min($w, $h)

# Center-crop to square if ever non-square, and clip outer black corners cleanly
# with a rounded-square mask matching the supplied app icon silhouette.
$master = New-Object Drawing.Bitmap $n, $n, ([Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g = [Drawing.Graphics]::FromImage($master)
$g.SmoothingMode = 'AntiAlias'
$g.InterpolationMode = 'HighQualityBicubic'
$g.PixelOffsetMode = 'HighQuality'
$g.Clear([Drawing.Color]::Transparent)

# Trim outer solid black padding (~5.5% margin detected around the rounded icon border)
$pad = [int]($n * 0.055)
$srcSize = $n - 2 * $pad
$srcX = [int](($w - $srcSize) / 2)
$srcY = [int](($h - $srcSize) / 2)

# Rounded rectangle clip matching the icon's native corner radius
$r = [float]($n * 0.215)
$d = 2.0 * $r
$path = New-Object Drawing.Drawing2D.GraphicsPath
$path.AddArc(0, 0, $d, $d, 180, 90)
$path.AddArc($n - $d, 0, $d, $d, 270, 90)
$path.AddArc($n - $d, $n - $d, $d, $d, 0, 90)
$path.AddArc(0, $n - $d, $d, $d, 90, 90)
$path.CloseFigure()
$g.SetClip($path)
$g.DrawImage($raw, [Drawing.Rectangle]::new(0, 0, $n, $n), [Drawing.Rectangle]::new($srcX, $srcY, $srcSize, $srcSize), [Drawing.GraphicsUnit]::Pixel)
$g.ResetClip()
$path.Dispose()
$g.Dispose()
$raw.Dispose()

function Resize-Icon([Drawing.Bitmap]$img, [int]$size) {
    $cur = $img
    $owned = $false
    while ($cur.Width -gt $size) {
        $next = [Math]::Max($size, [int]($cur.Width / 2))
        $bmp = New-Object Drawing.Bitmap $next, $next, ([Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $gr = [Drawing.Graphics]::FromImage($bmp)
        $gr.InterpolationMode = 'HighQualityBicubic'
        $gr.PixelOffsetMode = 'HighQuality'
        $gr.CompositingMode = 'SourceCopy'
        $gr.DrawImage($cur, [Drawing.Rectangle]::new(0, 0, $next, $next))
        $gr.Dispose()
        if ($owned) { $cur.Dispose() }
        $cur = $bmp
        $owned = $true
    }
    if (-not $owned) {
        return New-Object Drawing.Bitmap $cur
    }
    return $cur
}

$icon512 = Resize-Icon $master 512
$icon512.Save("$PSScriptRoot\icon.png", [Drawing.Imaging.ImageFormat]::Png)
$icon512.Dispose()

$logo256 = Resize-Icon $master 256
$logo256.Save("$PSScriptRoot\logo.png", [Drawing.Imaging.ImageFormat]::Png)
$logo256.Dispose()

# Build multi-resolution PNG-compressed Windows .ico
$sizes = 16, 20, 24, 32, 40, 48, 64, 128, 256
$pngs = foreach ($s in $sizes) {
    $bmp = Resize-Icon $master $s
    $ms = New-Object IO.MemoryStream
    $bmp.Save($ms, [Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    , $ms.ToArray()
}
$master.Dispose()

$out = New-Object IO.MemoryStream
$bw = New-Object IO.BinaryWriter $out
$bw.Write([uint16]0)
$bw.Write([uint16]1)
$bw.Write([uint16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $dim = [byte]($sizes[$i] % 256)
    $bw.Write($dim)
    $bw.Write($dim)
    $bw.Write([uint16]0)
    $bw.Write([uint16]1)
    $bw.Write([uint16]32)
    $bw.Write([uint32]$pngs[$i].Length)
    $bw.Write([uint32]$offset)
    $offset += $pngs[$i].Length
}
foreach ($p in $pngs) {
    $bw.Write([byte[]]$p)
}
[IO.File]::WriteAllBytes("$PSScriptRoot\stride.ico", $out.ToArray())
$bw.Dispose()
$out.Dispose()

Get-Item "$PSScriptRoot\icon.png", "$PSScriptRoot\logo.png", "$PSScriptRoot\stride.ico" |
    Select-Object Name, Length | Format-Table -AutoSize
