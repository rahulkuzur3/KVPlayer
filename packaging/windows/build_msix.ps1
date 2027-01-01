param(
    [string]$Version = "3.0.0",
    [string]$BinDir = "target\release"
)
$ErrorActionPreference = "Stop"

$StageDir = "target\msix-stage"
$DistDir = "dist"
New-Item -ItemType Directory -Force -Path "$StageDir\Assets" | Out-Null
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

Copy-Item "$BinDir\kvplayer.exe" "$StageDir\kvplayer.exe" -Force
Copy-Item "packaging\windows\AppxManifest.xml" "$StageDir\AppxManifest.xml" -Force
Copy-Item "icon.png" "$StageDir\Assets\StoreLogo.png" -Force
Copy-Item "icon.png" "$StageDir\Assets\Square150x150Logo.png" -Force
Copy-Item "icon.png" "$StageDir\Assets\Square44x44Logo.png" -Force

# Copy FFmpeg runtime DLLs if present alongside the binary
Get-ChildItem -Path $BinDir -Filter "*.dll" -ErrorAction SilentlyContinue | ForEach-Object {
    Copy-Item $_.FullName "$StageDir\" -Force
}

$MakeAppx = Get-Command makeappx -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (-not $MakeAppx) {
    $Found = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin" -Recurse -Filter "makeappx.exe" -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -match "\\x64\\" } |
        Sort-Object FullName -Descending |
        Select-Object -First 1
    if ($Found) {
        $MakeAppx = $Found.FullName
    }
}

if (-not $MakeAppx) {
    throw "makeappx.exe not found. Install the Windows 10/11 SDK."
}

$OutMsix = "$DistDir\KVPlayer-$Version-x64.msix"
& $MakeAppx pack /d $StageDir /p $OutMsix /o
Write-Host "Built $OutMsix (sign with signtool before Microsoft Store upload)"
