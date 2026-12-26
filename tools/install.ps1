# Installs Cafundó for the current user, without admin: %LOCALAPPDATA%\Programs\Cafundo and a Start Menu shortcut.
# The progress lives in %LOCALAPPDATA%\Cafundo and is never touched here.
#   powershell -ExecutionPolicy Bypass -File tools\install.ps1            (after tools\package.py)
#   powershell -ExecutionPolicy Bypass -File tools\install.ps1 -Remove
param([switch]$Remove)
$ErrorActionPreference = "Stop"
$root = Join-Path $env:LOCALAPPDATA "Programs\Cafundo"
$link = Join-Path ([Environment]::GetFolderPath("Programs")) "Cafund$([char]0xF3).lnk"
$parts = "Cafundo.exe", "data", "fontes", "FONTES.md"

if (Get-Process -Name "Cafundo" -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($root, [StringComparison]::OrdinalIgnoreCase) }) {
    throw "The game is open. Close it and run this again."
}
if ($Remove) {
    foreach ($p in $parts) { Remove-Item (Join-Path $root $p) -Recurse -Force -ErrorAction SilentlyContinue }
    if ((Test-Path $root) -and -not (Get-ChildItem $root -Force)) { Remove-Item $root }
    Remove-Item $link -Force -ErrorAction SilentlyContinue
    Write-Host "Removido. O progresso continua em %LOCALAPPDATA%\Cafundo."
    exit 0
}
$from = Join-Path (Split-Path -Parent $PSScriptRoot) "target\pacote"
if (-not (Test-Path (Join-Path $from "Cafundo.exe"))) { throw "Run tools\package.py first." }
New-Item -ItemType Directory -Force $root | Out-Null
foreach ($p in $parts) {
    $there = Join-Path $root $p
    if (Test-Path $there) { Remove-Item $there -Recurse -Force }
    Copy-Item (Join-Path $from $p) $there -Recurse
}
$exe = Join-Path $root "Cafundo.exe"
$s = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
$s.TargetPath = $exe
$s.WorkingDirectory = $root
$s.IconLocation = "$exe,0"
$s.Description = "Conhecimentos gerais: quanto mais rara a resposta, mais fundo o buraco"
$s.Save()
Write-Host "Instalado em $root"
