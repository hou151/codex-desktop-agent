param(
  [string]$Target = "x86_64-pc-windows-msvc",
  [string]$Configuration = "release",
  [string]$CodexAppServerBin = $env:CODEX_APP_SERVER_BIN,
  [bool]$StaticMsvcRuntime = $true,
  [bool]$FetchCodexFromNpm = $true
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$Dist = Join-Path $Root "dist"
$Stage = Join-Path $Root "build\windows\CodexDesktop"
$Exe = Join-Path $Root "target\$Target\$Configuration\codex-desktop.exe"

function Find-Codex {
  param([string]$Explicit)
  if ($Explicit -and (Test-Path $Explicit)) { return (Resolve-Path $Explicit).Path }
  $Candidates = @(
    (Join-Path $Root "packaging\vendor\x86_64-pc-windows-msvc\codex\codex.exe"),
    (Join-Path $Root "packaging\vendor\codex.exe"),
    "C:\Program Files\Codex Desktop\codex.exe"
  )
  foreach ($Pattern in $Candidates) {
    $Match = Get-ChildItem -Path $Pattern -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1
    if ($Match) { return $Match.FullName }
  }
  return $null
}

function Install-CodexFromNpm {
  if (-not $FetchCodexFromNpm) { return $null }
  $Npm = Get-Command npm -ErrorAction SilentlyContinue
  if (-not $Npm) { return $null }

  $CodexNpmRoot = Join-Path $Root "build\codex-npm"
  Remove-Item -Recurse -Force $CodexNpmRoot -ErrorAction SilentlyContinue
  New-Item -ItemType Directory -Force -Path $CodexNpmRoot | Out-Null
  & $Npm.Source install --prefix $CodexNpmRoot "@openai/codex@latest"

  $Patterns = @(
    (Join-Path $CodexNpmRoot "node_modules\@openai\codex-win32-x64\vendor\x86_64-pc-windows-msvc\codex\codex.exe"),
    (Join-Path $CodexNpmRoot "node_modules\@openai\codex-win32-x64\vendor\codex.exe"),
    (Join-Path $CodexNpmRoot "node_modules\@openai\codex-win32-x64\codex.exe"),
    (Join-Path $CodexNpmRoot "node_modules\@openai\codex\vendor\x86_64-pc-windows-msvc\codex\codex.exe"),
    (Join-Path $CodexNpmRoot "node_modules\@openai\codex\vendor\codex.exe"),
    (Join-Path $CodexNpmRoot "node_modules\@openai\codex\bin\codex.exe")
  )
  foreach ($Pattern in $Patterns) {
    $Match = Get-ChildItem -Path $Pattern -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1
    if ($Match) { return $Match.FullName }
  }
  return $null
}

New-Item -ItemType Directory -Force -Path $Dist | Out-Null
rustup target add $Target
$PreviousRustFlags = $env:RUSTFLAGS
if ($StaticMsvcRuntime -and $Target -like "*msvc*" -and ($env:RUSTFLAGS -notmatch "crt-static")) {
  $Flags = @()
  if ($env:RUSTFLAGS) { $Flags += $env:RUSTFLAGS }
  $Flags += "-C target-feature=+crt-static"
  $env:RUSTFLAGS = $Flags -join " "
}
try {
  cargo build --manifest-path (Join-Path $Root "Cargo.toml") --release --target $Target
} finally {
  $env:RUSTFLAGS = $PreviousRustFlags
}

Remove-Item -Recurse -Force $Stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $Stage | Out-Null
Copy-Item $Exe (Join-Path $Stage "codex-desktop.exe")
Copy-Item (Join-Path $Root "README.md") (Join-Path $Stage "README.md")
Copy-Item (Join-Path $Root "packaging\copyright") (Join-Path $Stage "LICENSE.txt")
$DefaultSkills = Join-Path $Root "packaging\default-skills"
if (Test-Path $DefaultSkills) {
  New-Item -ItemType Directory -Force -Path (Join-Path $Stage "default-skills") | Out-Null
  Copy-Item -Recurse (Join-Path $DefaultSkills "*") (Join-Path $Stage "default-skills")
}

$Codex = Find-Codex $CodexAppServerBin
if (-not $Codex) {
  $Codex = Install-CodexFromNpm
}
if ($Codex) {
  Copy-Item $Codex (Join-Path $Stage "codex.exe")
  $CodexDir = Split-Path -Parent $Codex
  foreach ($Helper in @("codex-command-runner.exe", "codex-windows-sandbox-setup.exe")) {
    $HelperPath = Join-Path $CodexDir $Helper
    if (Test-Path $HelperPath) {
      New-Item -ItemType Directory -Force -Path (Join-Path $Stage "bin") | Out-Null
      Copy-Item $HelperPath (Join-Path $Stage "bin\$Helper")
    }
  }
  $Rg = Join-Path (Split-Path -Parent $CodexDir) "path\rg.exe"
  if (Test-Path $Rg) {
    New-Item -ItemType Directory -Force -Path (Join-Path $Stage "bin") | Out-Null
    Copy-Item $Rg (Join-Path $Stage "bin\rg.exe")
  }
  $VendorRoot = Split-Path -Parent (Split-Path -Parent $CodexDir)
  if ((Split-Path -Leaf $VendorRoot) -eq "vendor") {
    New-Item -ItemType Directory -Force -Path (Join-Path $Stage "vendor") | Out-Null
    Copy-Item -Recurse (Join-Path $VendorRoot "*") (Join-Path $Stage "vendor")
  }
  Write-Host "Bundled codex app-server binary: $Codex"
} else {
  Write-Warning "No codex.exe found. Put codex.exe in packaging\vendor, set CODEX_APP_SERVER_BIN, or install npm so the script can fetch @openai/codex."
}

$ZipPath = Join-Path $Dist "codex-desktop_0.1.0_windows-x64.zip"
Remove-Item -Force $ZipPath -ErrorAction SilentlyContinue
Compress-Archive -Path (Join-Path $Stage "*") -DestinationPath $ZipPath
Write-Host $ZipPath

$Nsis = Get-Command makensis.exe -ErrorAction SilentlyContinue
if ($Nsis) {
  $Installer = Join-Path $Dist "codex-desktop_0.1.0_windows-x64_setup.exe"
  & $Nsis.Source "/DROOT=$Root" "/DOUT=$Installer" (Join-Path $Root "packaging\windows\codex-desktop.nsi")
  Write-Host $Installer
} else {
  Write-Warning "NSIS makensis.exe not found; generated zip only."
}
