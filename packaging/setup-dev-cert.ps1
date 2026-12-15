<#
.SYNOPSIS
  Creates or locates a local SHA-256 Authenticode Developer Code Signing certificate
  for Core Optimizer in Cert:\CurrentUser\My and exports the public .cer file.
.NOTES
  - Private key stays strictly in the local Windows Certificate Store (never committed to Git).
  - Self-signed certificates are trusted locally (and on test machines where the .cer is imported).
  - For public distribution across external Windows PCs (SmartScreen + Defender trust),
    use a commercially issued certificate (Azure Trusted Signing, Certum, DigiCert, Sectigo, SignPath).
#>
param(
    [string]$Subject = "CN=Core Optimizer",
    [string]$FriendlyName = "Core Optimizer Local Code Signing",
    [int]$ValidYears = 5,
    [switch]$ForceNew,
    [switch]$TrustLocalMachine
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$certDir = Join-Path $PSScriptRoot "certs"
if (-not (Test-Path -LiteralPath $certDir)) {
    New-Item -ItemType Directory -Path $certDir -Force | Out-Null
}
$cerPath = Join-Path $certDir "CoreOptimizer-DevCodeSign.cer"

$existing = $null
if (-not $ForceNew) {
    $existing = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert -ErrorAction SilentlyContinue |
        Where-Object { $_.Subject -eq $Subject -and $_.NotAfter -gt (Get-Date).AddDays(30) } |
        Sort-Object NotAfter -Descending |
        Select-Object -First 1
}

if ($existing) {
    $cert = $existing
    Write-Host "Using existing local Code Signing certificate: $($cert.Thumbprint)" -ForegroundColor Cyan
} else {
    Write-Host "Creating RSA-4096 SHA-256 Code Signing certificate ($Subject)..." -ForegroundColor Yellow
    $cert = New-SelfSignedCertificate `
        -Type CodeSigningCert `
        -Subject $Subject `
        -FriendlyName $FriendlyName `
        -KeyAlgorithm RSA `
        -KeyLength 4096 `
        -HashAlgorithm SHA256 `
        -CertStoreLocation "Cert:\CurrentUser\My" `
        -NotAfter (Get-Date).AddYears($ValidYears)
    Write-Host "Created certificate: $($cert.Thumbprint) (Valid until $($cert.NotAfter.ToString('yyyy-MM-dd')))" -ForegroundColor Green
}

Export-Certificate -Cert $cert -FilePath $cerPath -Force | Out-Null
Write-Host "Exported public certificate (no private key): $cerPath" -ForegroundColor Green

# Always add to CurrentUser\TrustedPublisher (silent, no UAC or modal prompt)
try {
    Import-Certificate -FilePath $cerPath -CertStoreLocation "Cert:\CurrentUser\TrustedPublisher" | Out-Null
    Write-Host "Installed into Cert:\CurrentUser\TrustedPublisher" -ForegroundColor Green
} catch {
    Write-Warning "Could not add to CurrentUser\TrustedPublisher: $($_.Exception.Message)"
}

# Check elevation for silent LocalMachine Root + TrustedPublisher trust
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
$isAdmin = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if ($isAdmin) {
    Import-Certificate -FilePath $cerPath -CertStoreLocation "Cert:\LocalMachine\Root" | Out-Null
    Import-Certificate -FilePath $cerPath -CertStoreLocation "Cert:\LocalMachine\TrustedPublisher" | Out-Null
    Write-Host "Trusted silently in LocalMachine\Root & LocalMachine\TrustedPublisher (elevated)." -ForegroundColor Green
} elseif ($TrustLocalMachine) {
    Write-Host "Requesting elevation once to trust public .cer in LocalMachine\Root..." -ForegroundColor Yellow
    $cmd = "Import-Certificate -FilePath '$cerPath' -CertStoreLocation 'Cert:\LocalMachine\Root' | Out-Null; Import-Certificate -FilePath '$cerPath' -CertStoreLocation 'Cert:\LocalMachine\TrustedPublisher' | Out-Null"
    Start-Process powershell -Verb RunAs -Wait -ArgumentList @("-NoProfile", "-Command", $cmd)
    Write-Host "Trusted in LocalMachine\Root & LocalMachine\TrustedPublisher." -ForegroundColor Green
} else {
    Write-Host "Note: Run elevated (or pass -TrustLocalMachine) if you want Windows on this PC to display 'Valid' trust chain for the local dev certificate." -ForegroundColor DarkYellow
}

Write-Output "THUMBPRINT=$($cert.Thumbprint)"
Write-Output "CER_PATH=$cerPath"
