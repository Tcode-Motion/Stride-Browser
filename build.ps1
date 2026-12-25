# Builds StrideBrowser.exe, StrideBrowser-Setup.exe, and StrideBrowser-Portable.zip into dist\.  Usage: .\build.ps1 [-Test]
param([switch]$Test)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$PSScriptRoot\target" }
function Invoke-Cargo { cargo @args; if ($LASTEXITCODE) { throw "cargo $args failed" } }

# Keep local folder names out of the released programs.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$HOME\.cargo" }
# vcruntime140.dll is linked in because a clean Windows does not have it. The rest (ucrt) comes with Windows 10.
$env:RUSTFLAGS = "-C target-feature=+crt-static -C link-arg=/NODEFAULTLIB:libucrt.lib -C link-arg=/DEFAULTLIB:ucrt.lib --remap-path-prefix=$cargoHome=cargo --remap-path-prefix=$PSScriptRoot=stride"
New-Item -ItemType Directory -Force dist | Out-Null
if ($Test) { Invoke-Cargo test -p stride-browser }
Invoke-Cargo build --release -p stride-browser
Copy-Item "$target\release\stride.exe" dist\StrideBrowser.exe -Force
# The installer embeds dist\StrideBrowser.exe, so it is built second.
Invoke-Cargo build --release -p madify-setup
Copy-Item "$target\release\madify-setup.exe" dist\StrideBrowser-Setup.exe -Force
# Portable: Stride Browser keeps everything in a "data" folder when one sits next to StrideBrowser.exe.
$portable = "$target\portable\StrideBrowser"
if (Test-Path "$target\portable") { Remove-Item "$target\portable" -Recurse -Force }
New-Item -ItemType Directory -Force "$portable\data" | Out-Null
Copy-Item dist\StrideBrowser.exe $portable
Copy-Item assets\portable.txt "$portable\data\README.txt"
Compress-Archive -Path $portable -DestinationPath dist\StrideBrowser-Portable.zip -Force
Get-ChildItem dist\StrideBrowser*.exe, dist\StrideBrowser*.zip | ForEach-Object { '{0,-28} {1,8:N0} KB  {2}' -f $_.Name, ($_.Length / 1KB), (Get-FileHash $_ -Algorithm SHA256).Hash }
