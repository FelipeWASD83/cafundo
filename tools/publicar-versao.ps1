# Publishes the current version as a GitHub release, which is where the game looks for updates.
# Publishing is the owner's decision, with the commit of the version already pushed.
#   powershell -ExecutionPolicy Bypass -File tools\publicar-versao.ps1
$ErrorActionPreference = "Stop"
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $version = (Select-String -Path "Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
    if (git status --porcelain) { throw "there is work without a commit" }
    git fetch origin --quiet
    if ((git rev-parse HEAD) -ne (git rev-parse '@{u}')) { throw "the last commit is not on GitHub yet (git push)" }
    & (Join-Path $PSScriptRoot "build.ps1")
    python tools\package.py zip
    if ($LASTEXITCODE -ne 0) { throw "no package" }
    python tools\window_test.py target\pacote\Cafundo.exe
    if ($LASTEXITCODE -ne 0) { throw "the package does not open as it should" }
    $log = [IO.File]::ReadAllText((Join-Path $PWD "CHANGELOG.md"))
    $m = [regex]::Match($log, "(?ms)^## $([regex]::Escape($version)) .*?(?=^## |\z)")
    $notes = if ($m.Success) { $m.Value.Trim() } else { "Cafundo $version" }
    $file = Join-Path $env:TEMP "cafundo-notes-$version.md"
    [IO.File]::WriteAllText($file, $notes)
    gh release create "v$version" "target\Cafundo-$version.zip" --title "v$version" --notes-file $file --target (git rev-parse HEAD)
    $failed = $LASTEXITCODE -ne 0
    Remove-Item $file
    if ($failed) { throw "gh could not create the release" }
} finally {
    Pop-Location
}
