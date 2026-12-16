<#
.SYNOPSIS
  Core Optimizer - Release, Code Signing & Setup Packager (Windows PowerShell 5.1+)
.DESCRIPTION
  Builds (or packages an existing) release binary into dist/v<version>/ with:
    - Optional Authenticode SHA-256 + RFC 3161 timestamp signing via signtool.exe
      (-AutoDevCert, -SignThumbprint, -SignPfx, or CORE_OPTIMIZER_SIGN_* env vars)
    - Signed portable single-file EXE & ZIP archive
    - Signed Inno Setup 6 multi-language installer EXE (embedding the signed app EXE)
    - SHA256SUMS.txt & transparency RELEASE_NOTES.md
.EXAMPLE
  .\packaging\build-release.ps1 -AutoDevCert
  .\packaging\build-release.ps1 -SkipBuild -AutoDevCert
  .\packaging\build-release.ps1 -SignThumbprint "AABBCC..."
#>
param(
    [switch]$SkipBuild,
    [switch]$AutoDevCert,
    [switch]$UpdateRootExe,
    [string]$SignThumbprint = "",
    [string]$SignPfx = "",
    [string]$SignPfxPassword = "",
    [string]$TimestampUrl = "http://timestamp.digicert.com",
    [string]$FallbackTimestampUrl = "http://timestamp.sectigo.com"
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

# Environment variable overrides for CI/CD or commercial certificates
if ([string]::IsNullOrWhiteSpace($SignThumbprint) -and $env:CORE_OPTIMIZER_SIGN_THUMBPRINT) {
    $SignThumbprint = $env:CORE_OPTIMIZER_SIGN_THUMBPRINT
}
if ([string]::IsNullOrWhiteSpace($SignPfx) -and $env:CORE_OPTIMIZER_SIGN_PFX) {
    $SignPfx = $env:CORE_OPTIMIZER_SIGN_PFX
}
if ([string]::IsNullOrWhiteSpace($SignPfxPassword) -and $env:CORE_OPTIMIZER_SIGN_PFX_PASSWORD) {
    $SignPfxPassword = $env:CORE_OPTIMIZER_SIGN_PFX_PASSWORD
}

if ($AutoDevCert -and [string]::IsNullOrWhiteSpace($SignThumbprint) -and [string]::IsNullOrWhiteSpace($SignPfx)) {
    $devCert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert -ErrorAction SilentlyContinue |
        Where-Object { $_.Subject -eq "CN=Core Optimizer" -and $_.NotAfter -gt (Get-Date) } |
        Sort-Object NotAfter -Descending |
        Select-Object -First 1
    if ($devCert) {
        $SignThumbprint = $devCert.Thumbprint
        Write-Host "Using local Code Signing certificate: $SignThumbprint" -ForegroundColor Cyan
    } else {
        Write-Warning "No local 'CN=Core Optimizer' Code Signing certificate found. Run .\packaging\setup-dev-cert.ps1 first."
    }
}

if (-not $SkipBuild) {
    [System.Diagnostics.Process]::GetCurrentProcess().PriorityClass = [System.Diagnostics.ProcessPriorityClass]::BelowNormal
    $env:CARGO_BUILD_JOBS = "3"
    $env:RAYON_NUM_THREADS = "3"
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
    Push-Location (Join-Path $repoRoot "rust\app")
    try {
        Write-Host "[1/4] Building release binary (low-CPU, -j 3)..." -ForegroundColor Yellow
        cargo build --release -j 3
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
        throw "Release binary not found at $srcExe or $fallbackExe. Run without -SkipBuild first."
    }
}

function Find-SignTool {
    $cmd = Get-Command signtool.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $kitsRoot = "${env:ProgramFiles(x86)}\Windows Kits\10\bin"
    if (Test-Path -LiteralPath $kitsRoot) {
        $found = Get-ChildItem -LiteralPath $kitsRoot -Filter "signtool.exe" -Recurse -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -like "*\x64\*" } |
            Sort-Object FullName -Descending |
            Select-Object -First 1
        if ($found) { return $found.FullName }
    }
    return $null
}

function Find-Iscc {
    $cmd = Get-Command iscc.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $candidates = @(
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles}\Inno Setup 6\ISCC.exe",
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
    )
    foreach ($p in $candidates) {
        if ($p -and (Test-Path -LiteralPath $p)) { return $p }
    }
    return $null
}

$script:SignedAny = $false

function Invoke-CodeSign([string]$filePath) {
    if ([string]::IsNullOrWhiteSpace($SignThumbprint) -and [string]::IsNullOrWhiteSpace($SignPfx)) {
        return
    }
    $signtool = Find-SignTool
    if (-not $signtool) {
        Write-Warning "signtool.exe not found in PATH or Windows Kits - skipping Authenticode signing for $filePath"
        return
    }
    Write-Host "  Signing $(Split-Path -Leaf $filePath)..." -ForegroundColor Green

    $baseArgs = @("sign", "/fd", "SHA256", "/d", "Core Optimizer")
    if (-not [string]::IsNullOrWhiteSpace($SignThumbprint)) {
        $baseArgs += @("/sha1", $SignThumbprint)
    } else {
        $baseArgs += @("/f", $SignPfx)
        if (-not [string]::IsNullOrWhiteSpace($SignPfxPassword)) {
            $baseArgs += @("/p", $SignPfxPassword)
        }
    }

    $signed = $false
    foreach ($ts in @($TimestampUrl, $FallbackTimestampUrl)) {
        if ([string]::IsNullOrWhiteSpace($ts)) { continue }
        $argsTry = $baseArgs + @("/tr", $ts, "/td", "SHA256", $filePath)
        & $signtool @argsTry
        if ($LASTEXITCODE -eq 0) {
            $signed = $true
            break
        }
        Write-Warning "Timestamp server $ts failed; trying fallback..."
    }

    if (-not $signed) {
        Write-Warning "Timestamp servers unreachable; signing without external timestamp..."
        $argsNoTs = $baseArgs + @($filePath)
        & $signtool @argsNoTs
        if ($LASTEXITCODE -ne 0) { throw "signtool failed for $filePath ($LASTEXITCODE)" }
    }
    $script:SignedAny = $true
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

if ($UpdateRootExe) {
    $rootExe = Join-Path $repoRoot "CoreOptimizer.exe"
    try {
        Copy-Item -LiteralPath $portableExe -Destination $rootExe -Force -ErrorAction Stop
        Write-Host "  Updated root CoreOptimizer.exe (signed=$($script:SignedAny))" -ForegroundColor Green
    } catch {
        Write-Warning "Could not update root CoreOptimizer.exe (may be running): $($_.Exception.Message)"
    }
}

$zipStage = Join-Path $outDir "_zip_stage"
New-Item -ItemType Directory -Path $zipStage -Force | Out-Null
Copy-Item -LiteralPath $portableExe -Destination (Join-Path $zipStage "CoreOptimizer.exe") -Force
foreach ($docName in @("LICENSE", "PRIVACY.md", "SECURITY.md", "SECURITY_AND_TRUST.md")) {
    $docPath = Join-Path $repoRoot $docName
    if (Test-Path -LiteralPath $docPath) {
        Copy-Item -LiteralPath $docPath -Destination (Join-Path $zipStage $docName) -Force
    }
}
$portableZip = Join-Path $outDir "CoreOptimizer-v$version-win64-portable.zip"
Compress-Archive -Path (Join-Path $zipStage "*") -DestinationPath $portableZip -CompressionLevel Optimal -Force
Remove-Item -LiteralPath $zipStage -Recurse -Force

# Inno Setup 6 Installer (embeds the already-signed portable EXE so installed app is also signed!)
$isccExe = Find-Iscc
$setupExe = Join-Path $outDir "CoreOptimizer-v$version-win64-setup.exe"
if ($isccExe) {
    Write-Host "[3/4] Building Inno Setup 6 installer..." -ForegroundColor Yellow
    $issPath = Join-Path $PSScriptRoot "CoreOptimizer.iss"
    & $isccExe "/DAppVersion=$version" "/DAppSourceExe=$portableExe" $issPath
    if ($LASTEXITCODE -ne 0) { throw "ISCC failed with exit code $LASTEXITCODE" }
    if (Test-Path -LiteralPath $setupExe) {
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
    $sigInfo = ""
    if ($art.Extension -eq ".exe") {
        $sig = Get-AuthenticodeSignature -LiteralPath $art.FullName
        $sigInfo = if ($sig.SignerCertificate) { $sig.Status.ToString() } else { "Unsigned" }
    } else {
        $sigInfo = "Archive"
    }
    $sumLines.Add("$hash  $($art.Name)")
    $tableRows.Add("| ``$($art.Name)`` | $mb MB | $sigInfo | ``$hash`` |")
}

$sumsPath = Join-Path $outDir "SHA256SUMS.txt"
[System.IO.File]::WriteAllText($sumsPath, ($sumLines -join "`n") + "`n", (New-Object System.Text.UTF8Encoding($false)))

$dateStr = Get-Date -Format "yyyy-MM-dd"
$notes = @"
# Core Optimizer v$version ($dateStr)

Pure Rust standalone Windows Performance & Health Cockpit (zero ads, zero telemetry, 100% reversible).

## Downloads & SHA-256 Verification
| File | Size | Signature | SHA-256 |
| :--- | ---: | :--- | :--- |
$($tableRows -join "`n")

### Verify Locally (PowerShell)
``````powershell
Get-FileHash .\CoreOptimizer-v$version-win64-setup.exe -Algorithm SHA256
Get-AuthenticodeSignature .\CoreOptimizer-v$version-win64-setup.exe
``````

### Transparency
- See ``SECURITY_AND_TRUST.md`` for the complete list of Windows APIs used and our reversible backup policy.
- See ``packaging/SIGNING_GUIDE.md`` for switching between local developer signing and commercial CA signing.
"@

$notesPath = Join-Path $outDir "RELEASE_NOTES.md"
[System.IO.File]::WriteAllText($notesPath, $notes, (New-Object System.Text.UTF8Encoding($false)))

Write-Host "`nPackaged release artifacts in: $outDir" -ForegroundColor Green
Get-Content -LiteralPath $sumsPath
