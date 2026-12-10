<#
.SYNOPSIS
  Core Optimizer - Release & Trust Packager (Windows PowerShell 5.1+)
.DESCRIPTION
  Builds (or packages an existing) release binary into dist/v<version>/ with:
    - Portable single-file EXE
    - Portable ZIP archive
    - Inno Setup installer EXE (if iscc.exe is installed)
    - Optional Authenticode signing via signtool.exe (-SignThumbprint or -SignPfx)
    - SHA256SUMS.txt & transparency RELEASE_NOTES.md
.EXAMPLE
  .\packaging\build-release.ps1
  .\packaging\build-release.ps1 -SkipBuild
  .\packaging\build-release.ps1 -SignThumbprint "AABBCC..."
#>
param(
    [switch]$SkipBuild,
    [string]$SignThumbprint = "",
    [string]$SignPfx = "",
    [string]$SignPfxPassword = "",
    [string]$TimestampUrl = "http://timestamp.digicert.com"
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8

$repoRoot = Split-Path -Parent $PSScriptRoot
$cargoToml = Join-Path $repoRoot "rust\app\Cargo.toml"
$cargoRaw = Get-Content -LiteralPath $cargoToml -Raw
$verMatch = [regex]::Match($cargoRaw, '(?m)^version\s*=\s*"([^"]+)"')
if (-not $verMatch.Success) {
    throw "Could not parse version from $cargoToml"
}
$version = $verMatch.Groups[1].Value
Write-Host "=== Core Optimizer Release Packager v$version ===" -ForegroundColor Cyan

if (-not $SkipBuild) {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
    Push-Location (Join-Path $repoRoot "rust\app")
    try {
        Write-Host "[1/4] Building release binary (cargo build --release)..." -ForegroundColor Yellow
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed ($LASTEXITCODE)" }
    } finally {
        Pop-Location
    }
}

$srcExe = Join-Path $repoRoot "rust\app\target\release\CoreOptimizer.exe"
if (-not (Test-Path -LiteralPath $srcExe)) {
    $fallbackExe = Join-Path $repoRoot "CoreOptimizer.exe"
    if (Test-Path -LiteralPath $fallbackExe) {
        $srcExe = $fallbackExe
    } else {
        throw "Release binary not found at $srcExe. Run without -SkipBuild first."
    }
}

function Invoke-CodeSign([string]$filePath) {
    if ([string]::IsNullOrWhiteSpace($SignThumbprint) -and [string]::IsNullOrWhiteSpace($SignPfx)) {
        return
    }
    $signtool = Get-Command signtool.exe -ErrorAction SilentlyContinue
    if (-not $signtool) {
        Write-Warning "signtool.exe not found in PATH - skipping Authenticode signing for $filePath"
        return
    }
    Write-Host "  Signing $(Split-Path -Leaf $filePath)..." -ForegroundColor Green
    if (-not [string]::IsNullOrWhiteSpace($SignThumbprint)) {
        & $signtool.Source sign /fd SHA256 /sha1 $SignThumbprint /tr $TimestampUrl /td SHA256 $filePath
    } else {
        if (-not [string]::IsNullOrWhiteSpace($SignPfxPassword)) {
            & $signtool.Source sign /fd SHA256 /f $SignPfx /p $SignPfxPassword /tr $TimestampUrl /td SHA256 $filePath
        } else {
            & $signtool.Source sign /fd SHA256 /f $SignPfx /tr $TimestampUrl /td SHA256 $filePath
        }
    }
    if ($LASTEXITCODE -ne 0) { throw "signtool failed for $filePath" }
}

$outDir = Join-Path $repoRoot "dist\v$version"
if (Test-Path -LiteralPath $outDir) {
    Remove-Item -LiteralPath $outDir -Recurse -Force
}
New-Item -ItemType Directory -Path $outDir -Force | Out-Null

Write-Host "[2/4] Packaging portable EXE and ZIP..." -ForegroundColor Yellow
$portableExe = Join-Path $outDir "CoreOptimizer-v$version-win64-portable.exe"
Copy-Item -LiteralPath $srcExe -Destination $portableExe -Force
Invoke-CodeSign $portableExe

$zipStage = Join-Path $outDir "_zip_stage"
New-Item -ItemType Directory -Path $zipStage -Force | Out-Null
Copy-Item -LiteralPath $portableExe -Destination (Join-Path $zipStage "CoreOptimizer.exe") -Force
$trustDoc = Join-Path $repoRoot "SECURITY_AND_TRUST.md"
if (Test-Path -LiteralPath $trustDoc) {
    Copy-Item -LiteralPath $trustDoc -Destination (Join-Path $zipStage "SECURITY_AND_TRUST.md") -Force
}
$portableZip = Join-Path $outDir "CoreOptimizer-v$version-win64-portable.zip"
Compress-Archive -Path (Join-Path $zipStage "*") -DestinationPath $portableZip -CompressionLevel Optimal -Force
Remove-Item -LiteralPath $zipStage -Recurse -Force

# Optional Inno Setup Installer
$iscc = Get-Command iscc.exe -ErrorAction SilentlyContinue
if (-not $iscc) {
    $stdIscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
    if (Test-Path -LiteralPath $stdIscc) { $iscc = Get-Item -LiteralPath $stdIscc }
}
$setupExe = Join-Path $outDir "CoreOptimizer-v$version-win64-setup.exe"
if ($iscc -and (Test-Path -LiteralPath (Join-Path $repoRoot "rust\app\target\release\CoreOptimizer.exe"))) {
    Write-Host "[3/4] Building Inno Setup installer..." -ForegroundColor Yellow
    $issPath = Join-Path $PSScriptRoot "CoreOptimizer.iss"
    $isccExe = if ($iscc.PSObject.Properties['Source']) { $iscc.Source } else { $iscc.FullName }
    & $isccExe "/DAppVersion=$version" $issPath
    if ($LASTEXITCODE -eq 0 -and (Test-Path -LiteralPath $setupExe)) {
        Invoke-CodeSign $setupExe
    }
} else {
    Write-Host "[3/4] Inno Setup (ISCC.exe) not found - skipped setup.exe (portable artifacts ready)." -ForegroundColor DarkGray
}

Write-Host "[4/4] Generating SHA256SUMS.txt and RELEASE_NOTES.md..." -ForegroundColor Yellow
$artifacts = Get-ChildItem -LiteralPath $outDir -File | Where-Object { $_.Extension -in ".exe", ".zip" } | Sort-Object Name
$sumLines = New-Object System.Collections.Generic.List[string]
$tableRows = New-Object System.Collections.Generic.List[string]

foreach ($art in $artifacts) {
    $hash = (Get-FileHash -LiteralPath $art.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    $mb = [math]::Round($art.Length / 1MB, 2)
    $sumLines.Add("$hash  $($art.Name)")
    $tableRows.Add("| ``$($art.Name)`` | $mb MB | ``$hash`` |")
}

$sumsPath = Join-Path $outDir "SHA256SUMS.txt"
[System.IO.File]::WriteAllText($sumsPath, ($sumLines -join "`n") + "`n", (New-Object System.Text.UTF8Encoding($false)))

$dateStr = Get-Date -Format "yyyy-MM-dd"
$notes = @"
# Core Optimizer v$version ($dateStr)

Pure Rust standalone Windows Performance & Health Cockpit (~6 MB, zero ads, zero telemetry, 100% reversible).

## Downloads & SHA-256 Verification
| File | Size | SHA-256 |
| :--- | ---: | :--- |
$($tableRows -join "`n")

### Verify Locally (PowerShell)
``````powershell
Get-FileHash .\CoreOptimizer-v$version-win64-portable.exe -Algorithm SHA256
``````

### VirusTotal & Transparency
- Upload or look up the SHA-256 hash above on https://www.virustotal.com/gui/search/<SHA256>
- See ``SECURITY_AND_TRUST.md`` for the complete list of Windows APIs used and our 100% reversible ``BackupSnapshot`` + Recycle Bin policy.
"@

$notesPath = Join-Path $outDir "RELEASE_NOTES.md"
[System.IO.File]::WriteAllText($notesPath, $notes, (New-Object System.Text.UTF8Encoding($false)))

Write-Host "`nPackaged release artifacts in: $outDir" -ForegroundColor Green
Get-Content -LiteralPath $sumsPath
