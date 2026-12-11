# install.ps1 - ccjin Windows installer
#
# Downloads a prebuilt ccjin.exe from GitHub Releases, verifies it against the
# release's checksums.txt (whose minisign signature it checks first, against an
# embedded key) and places it on your PATH. No build tools required.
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
    # Remove only what install placed: ccjin.exe, the folder if that leaves it empty, and the
    # PATH entry only once the folder is gone.
    $exePath = Join-Path $InstallDir 'ccjin.exe'
    if (Test-Path $exePath) { Remove-Item -Force $exePath }
    if ((Test-Path $InstallDir) -and -not (Get-ChildItem -Force $InstallDir | Select-Object -First 1)) {
        Remove-Item -Force $InstallDir
    }
    if (-not (Test-Path $InstallDir)) {
        Remove-FromUserPath $InstallDir
        Write-Host "ccjin removed ($exePath, the empty folder and its PATH entry)."
    } else {
        Write-Host "ccjin.exe removed from $InstallDir; the folder holds other files, so it and its PATH entry were left."
    }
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

# The release public key, embedded byte-identical to distribution/minisign.pub (line 2), so a
# compromised download host cannot substitute a key. Key id BC4D1E6ABCB5B788.
$MinisignPubKeyB64 = 'RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12'

function Test-MinisignSignature([string]$ChecksumsFile, [string]$SigFile, [string]$WorkDir) {
    # Verification uses the minisign binary (.NET has no Ed25519 on Windows PowerShell 5.1). When it
    # is missing, a hash-pinned minisign 0.12 release is downloaded for this run: it only supplies the
    # verifier; the trust anchor is the embedded key above. If no verifier can be had, install aborts.
    if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
        Write-Host '  minisign not found; fetching a hash-pinned copy...'
        try {
            $msUrl = 'https://github.com/jedisct1/minisign/releases/download/0.12/minisign-0.12-win64.zip'
            $msSha256 = '37B600344E20C19314B2E82813DB2BFDCC408B77B876F7727889DBD46D539479'
            $msZip = Join-Path $WorkDir 'minisign-win64.zip'
            $msDir = Join-Path $WorkDir 'minisign-bin'
            Invoke-WebRequest -Uri $msUrl -OutFile $msZip -UseBasicParsing
            $got = (Get-FileHash -Path $msZip -Algorithm SHA256).Hash
            if ($got -ne $msSha256) { throw "minisign archive SHA-256 mismatch (expected $msSha256, got $got)" }
            Expand-Archive -Path $msZip -DestinationPath $msDir -Force
            # The archive carries aarch64 and x86_64 builds; take the one for this machine.
            $msArch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -or $env:PROCESSOR_ARCHITEW6432 -eq 'ARM64') { 'aarch64' } else { 'x86_64' }
            $msExe = Get-ChildItem -Path $msDir -Recurse -Filter minisign.exe | Where-Object { $_.FullName -like "*$msArch*" } | Select-Object -First 1
            if (-not $msExe) { $msExe = Get-ChildItem -Path $msDir -Recurse -Filter minisign.exe | Select-Object -First 1 }
            if ($msExe) { $env:Path = "$($msExe.DirectoryName);$env:Path" }
        } catch {
            Write-Host "  minisign bootstrap failed: $($_.Exception.Message)"
        }
    }
    if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
        Write-Error 'ccjin: release signature verification needs minisign and it could not be fetched. Install it (winget install minisign, scoop install minisign, or choco install minisign) and run this again.'
        exit 1
    }
    $pubKey = Join-Path $WorkDir 'minisign.pub'
    [IO.File]::WriteAllText($pubKey, "untrusted comment: minisign public key BC4D1E6ABCB5B788`n$MinisignPubKeyB64`n", [Text.Encoding]::ASCII)
    # Windows PowerShell 5.1 turns a native command's stderr line into a terminating error under
    # 'Stop', even on success; run the call under 'Continue' and judge by the exit code alone.
    $savedPreference = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $result = & minisign -V -p $pubKey -m $ChecksumsFile -x $SigFile 2>&1
    $verifyExit = $LASTEXITCODE
    $ErrorActionPreference = $savedPreference
    if ($verifyExit -ne 0) {
        Write-Error "ccjin: signature verification FAILED for checksums.txt; do not proceed. $result"
        exit 1
    }
}

# 3. Download the archive, checksums.txt and its signature; verify both before extracting.
$asset = "ccjin-$Version-windows-$arch.zip"
$base = "https://github.com/$Repo/releases/download/$Version"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("ccjin-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Write-Host "Installing ccjin $Version (windows-$arch)..."
    Invoke-WebRequest -Uri "$base/$asset" -OutFile (Join-Path $tmp $asset) -UseBasicParsing
    Invoke-WebRequest -Uri "$base/checksums.txt" -OutFile (Join-Path $tmp 'checksums.txt') -UseBasicParsing

    Invoke-WebRequest -Uri "$base/checksums.txt.minisig" -OutFile (Join-Path $tmp 'checksums.txt.minisig') -UseBasicParsing
    Test-MinisignSignature (Join-Path $tmp 'checksums.txt') (Join-Path $tmp 'checksums.txt.minisig') $tmp

    $line = Get-Content (Join-Path $tmp 'checksums.txt') | Where-Object { ($_ -split '\s+')[1] -eq $asset } | Select-Object -First 1
    if (-not $line) { Write-Error "ccjin: no checksum for $asset in checksums.txt."; exit 1 }
    $expected = ($line -split '\s+')[0].ToLowerInvariant()
    $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $tmp $asset)).Hash.ToLowerInvariant()
    if ($actual -ne $expected) { Write-Error "ccjin: checksum mismatch for $asset (expected $expected, got $actual)."; exit 1 }

    # Refuse any archive member that is absolute or climbs out with '..', as install.sh does.
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [IO.Compression.ZipFile]::OpenRead((Join-Path $tmp $asset))
    try {
        foreach ($entry in $zip.Entries) {
            $name = $entry.FullName
            $parts = $name -split '[\\/]'
            if ($name -match '^[\\/]' -or $name -match '^[A-Za-z]:' -or $parts -contains '..') {
                Write-Error "ccjin: archive rejected: unsafe member path '$name'."
                exit 1
            }
        }
    }
    finally { $zip.Dispose() }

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
Write-Host 'Next: in your git repository, run `ccjin init` (where a jin.toml is already committed: `ccjin run`).'
