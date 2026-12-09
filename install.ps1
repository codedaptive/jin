# install.ps1 - ccjin Windows installer
#
# Downloads a prebuilt ccjin.exe from GitHub Releases, verifies it against the
# release's checksums.txt, and places it on your PATH. No build tools required.
#
# Do NOT pipe this script into the interpreter (`irm ... | iex`): that runs
# remote code before you can review it. Download it, review it, then run it.
# The TLS 1.2 line is required on Windows PowerShell 5.1. -ExecutionPolicy
# Bypass applies to that one run only and changes no system setting:
#   [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
#   irm https://raw.githubusercontent.com/codedaptive/jin/main/install.ps1 -OutFile install.ps1
#   # review install.ps1, then:
#   powershell -ExecutionPolicy Bypass -File .\install.ps1
#
# Uninstall (removes the binary and the PATH entry):
#   powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall
#
# Environment variables:
#   CCJIN_VERSION      release tag to install (default: latest)
#   CCJIN_INSTALL_DIR  directory for the binary (default: %LOCALAPPDATA%\ccjin\bin)

[CmdletBinding()]
param(
    [switch]$Uninstall,
    [string]$Version = $env:CCJIN_VERSION
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = 'codedaptive/jin'
$InstallDir = if ($env:CCJIN_INSTALL_DIR) { $env:CCJIN_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'ccjin\bin' }

function Remove-FromUserPath([string]$Dir) {
    $current = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not $current) { return }
    $kept = ($current -split ';') | Where-Object { $_ -and ($_.TrimEnd('\') -ne $Dir.TrimEnd('\')) }
    [Environment]::SetEnvironmentVariable('Path', ($kept -join ';'), 'User')
}

if ($Uninstall) {
    if (Test-Path $InstallDir) { Remove-Item -Recurse -Force $InstallDir }
    Remove-FromUserPath $InstallDir
    Write-Host "ccjin removed ($InstallDir and its PATH entry)."
    exit 0
}

# 1. Architecture: the asset is ccjin-<version>-windows-<x64|arm64>.zip.
$osArch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
switch ($osArch) {
    'X64'   { $arch = 'x64' }
    'Arm64' { $arch = 'arm64' }
    default { Write-Error "ccjin: unsupported architecture '$osArch'."; exit 1 }
}

# 2. Version: the latest release unless one is named.
if (-not $Version) {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ 'User-Agent' = 'ccjin-installer' }
    $Version = $release.tag_name
}
if (-not $Version) { Write-Error 'ccjin: could not resolve the latest version; set CCJIN_VERSION (for example v0.5.0).'; exit 1 }
if (-not $Version.StartsWith('v')) { $Version = "v$Version" }
if ($Version -notmatch '^v[0-9]+(\.[0-9]+){2}(-[0-9A-Za-z.-]+)?$') { Write-Error "ccjin: invalid version: $Version"; exit 1 }

# 3. Download the archive and checksums.txt; verify the sha256 before extracting.
$asset = "ccjin-$Version-windows-$arch.zip"
$base = "https://github.com/$Repo/releases/download/$Version"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("ccjin-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Write-Host "Installing ccjin $Version (windows-$arch)..."
    Invoke-WebRequest -Uri "$base/$asset" -OutFile (Join-Path $tmp $asset) -UseBasicParsing
    Invoke-WebRequest -Uri "$base/checksums.txt" -OutFile (Join-Path $tmp 'checksums.txt') -UseBasicParsing

    $line = Get-Content (Join-Path $tmp 'checksums.txt') | Where-Object { ($_ -split '\s+')[1] -eq $asset } | Select-Object -First 1
    if (-not $line) { Write-Error "ccjin: no checksum for $asset in checksums.txt."; exit 1 }
    $expected = ($line -split '\s+')[0].ToLowerInvariant()
    $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $tmp $asset)).Hash.ToLowerInvariant()
    if ($actual -ne $expected) { Write-Error "ccjin: checksum mismatch for $asset (expected $expected, got $actual)."; exit 1 }

    $extract = Join-Path $tmp 'x'
    Expand-Archive -Path (Join-Path $tmp $asset) -DestinationPath $extract
    $exe = Join-Path $extract 'ccjin.exe'
    if (-not (Test-Path $exe)) { Write-Error 'ccjin: the archive did not contain ccjin.exe.'; exit 1 }

    $sig = Get-AuthenticodeSignature $exe
    if ($sig.Status -ne 'Valid') { Write-Error "ccjin: ccjin.exe is not validly signed (status: $($sig.Status))."; exit 1 }

    # 4. Place the binary and add the folder to the user's PATH.
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -Force $exe (Join-Path $InstallDir 'ccjin.exe')
    Write-Host "Installed  $InstallDir\ccjin.exe"
}
finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not $userPath -or (($userPath -split ';') | ForEach-Object { $_.TrimEnd('\') }) -notcontains $InstallDir.TrimEnd('\')) {
    [Environment]::SetEnvironmentVariable('Path', ($(if ($userPath) { "$userPath;$InstallDir" } else { $InstallDir })), 'User')
    Write-Host "Added $InstallDir to your PATH. Open a new terminal to use it."
}

& (Join-Path $InstallDir 'ccjin.exe') --version
Write-Host 'Next: run `ccjin --help` in a repository that has a jin.toml.'
