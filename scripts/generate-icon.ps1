# Generates the original DllDiff icon using Windows System.Drawing.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path -Parent $PSScriptRoot
$assets = Join-Path $root 'assets'
[IO.Directory]::CreateDirectory($assets) | Out-Null
$images = @()
foreach ($size in @(16,32,48,64,256)) {
    $bitmap = [Drawing.Bitmap]::new($size,$size,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [Drawing.Graphics]::FromImage($bitmap)
    $g.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.ScaleTransform($size / 64.0,$size / 64.0)
    $bg = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(34,62,96))
    $blue = [Drawing.Pen]::new([Drawing.Color]::FromArgb(104,174,255),4.0)
    $green = [Drawing.Pen]::new([Drawing.Color]::FromArgb(81,204,157),3.5)
    $blue.StartCap = $blue.EndCap = [Drawing.Drawing2D.LineCap]::Round
    $green.StartCap = $green.EndCap = [Drawing.Drawing2D.LineCap]::Round
    $path = [Drawing.Drawing2D.GraphicsPath]::new()
    $path.AddArc(0,0,18,18,180,90); $path.AddArc(46,0,18,18,270,90)
    $path.AddArc(46,46,18,18,0,90); $path.AddArc(0,46,18,18,90,90); $path.CloseFigure()
    $g.FillPath($bg,$path)
    $g.DrawLines($blue,[Drawing.PointF[]]@([Drawing.PointF]::new(16,16),[Drawing.PointF]::new(36,16),[Drawing.PointF]::new(48,27),[Drawing.PointF]::new(48,38),[Drawing.PointF]::new(36,48),[Drawing.PointF]::new(16,48),[Drawing.PointF]::new(16,16)))
    $g.DrawLine($green,27,26,27,38)
    $memory = [IO.MemoryStream]::new()
    $bitmap.Save($memory,[Drawing.Imaging.ImageFormat]::Png)
    if ($size -ne 64) { $images += [PSCustomObject]@{Size=$size; Bytes=$memory.ToArray()} }
    if ($size -eq 256) { [IO.File]::WriteAllBytes((Join-Path $assets 'icon.png'),$memory.ToArray()) }
    if ($size -eq 64) {
        $rgba = [byte[]]::new(64*64*4)
        for($y=0;$y -lt 64;$y++){for($x=0;$x -lt 64;$x++){
            $c=$bitmap.GetPixel($x,$y); $i=($y*64+$x)*4
            $rgba[$i]=$c.R; $rgba[$i+1]=$c.G; $rgba[$i+2]=$c.B; $rgba[$i+3]=$c.A
        }}
        [IO.File]::WriteAllBytes((Join-Path $assets 'icon.rgba'),$rgba)
    }
    $memory.Dispose(); $path.Dispose(); $green.Dispose(); $blue.Dispose(); $bg.Dispose(); $g.Dispose(); $bitmap.Dispose()
}
$stream=[IO.MemoryStream]::new(); $writer=[IO.BinaryWriter]::new($stream)
$writer.Write([uint16]0); $writer.Write([uint16]1); $writer.Write([uint16]$images.Count)
$offset=6+16*$images.Count
foreach($image in $images) {
    $dimension=if($image.Size -eq 256){0}else{$image.Size}
    $writer.Write([byte]$dimension); $writer.Write([byte]$dimension); $writer.Write([byte]0); $writer.Write([byte]0)
    $writer.Write([uint16]1); $writer.Write([uint16]32); $writer.Write([uint32]$image.Bytes.Length); $writer.Write([uint32]$offset)
    $offset += $image.Bytes.Length
}
foreach($image in $images){$writer.Write([byte[]]$image.Bytes)}
[IO.File]::WriteAllBytes((Join-Path $assets 'icon.ico'),$stream.ToArray())
$writer.Dispose(); $stream.Dispose()
