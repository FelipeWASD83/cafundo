# The program for other people: nothing of Visual C++ to install and no path of this computer inside.
#   powershell -ExecutionPolicy Bypass -File tools\build.ps1
$ErrorActionPreference = "Stop"
Push-Location (Split-Path -Parent $PSScriptRoot)
$before = $env:CARGO_ENCODED_RUSTFLAGS
try {
    $flags = @("-Ctarget-feature=+crt-static", "--remap-path-prefix=$PWD=cafundo", "--remap-path-prefix=$HOME=home")
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
    cargo build --release -p cafundo --bin cafundo
    if ($LASTEXITCODE -ne 0) { throw "did not compile" }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $before
    Pop-Location
}
