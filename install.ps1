# Download and review this file before running it. Never pipe it into PowerShell.
# Run .\install.ps1 to install or upgrade cjin.exe, or .\install.ps1 -Uninstall to remove it.
# CJIN_VERSION pins a tag. CJIN_INSTALL_DIR overrides %LOCALAPPDATA%\cjin\bin.
[CmdletBinding()]
param(
    [switch]$Uninstall,
    [string]$Version = $env:CJIN_VERSION
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$Repo = 'codedaptive/jin'
if (-not $Version) { $Version = $env:CCJIN_VERSION }
$InstallDir = $env:CJIN_INSTALL_DIR
if (-not $InstallDir) { $InstallDir = $env:CCJIN_INSTALL_DIR }
if (-not $InstallDir) { $InstallDir = Join-Path $env:LOCALAPPDATA 'cjin\bin' }

function Remove-FromUserPath([string]$Dir) {
    $current = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not $current) { return }
    $kept = ($current -split ';') | Where-Object { $_ -and ($_.TrimEnd('\') -ne $Dir.TrimEnd('\')) }
    [Environment]::SetEnvironmentVariable('Path', ($kept -join ';'), 'User')
}
if ($Uninstall) {
    $exePath = Join-Path $InstallDir 'cjin.exe'
    if (Test-Path $exePath) { Remove-Item -Force $exePath }
    if ((Test-Path $InstallDir) -and -not (Get-ChildItem -Force $InstallDir | Select-Object -First 1)) {
        Remove-Item -Force $InstallDir
    }
    if (-not (Test-Path $InstallDir)) {
        Remove-FromUserPath $InstallDir
        Write-Host "cjin removed ($exePath, the empty folder and its PATH entry)."
    } else {
        Write-Host "cjin.exe removed from $InstallDir; the folder holds other files, so it and its PATH entry were left."
    }
    exit 0
}

$osArch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
switch ($osArch) {
    'X64'   { $arch = 'x64' }
    'Arm64' { $arch = 'arm64' }
    default { Write-Error "cjin: unsupported architecture '$osArch'."; exit 1 }
}
if (-not $Version) {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ 'User-Agent' = 'cjin-installer' }
    $Version = $release.tag_name
}
if (-not $Version) { Write-Error 'cjin: could not resolve the latest version; set CJIN_VERSION (for example v2.0.0).'; exit 1 }
if (-not $Version.StartsWith('v')) { $Version = "v$Version" }
if ($Version -notmatch '^v[0-9]+(\.[0-9]+){2}(-[0-9A-Za-z.-]+)?$') { Write-Error "cjin: invalid version: $Version"; exit 1 }

# The release key matches distribution/minisign.pub. Pin the fallback verifier by SHA-256.
$MinisignPubKeyB64 = 'RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12'
function Test-MinisignSignature([string]$ChecksumsFile, [string]$SigFile, [string]$WorkDir) {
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
            $msArch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -or $env:PROCESSOR_ARCHITEW6432 -eq 'ARM64') { 'aarch64' } else { 'x86_64' }
            $msExe = Get-ChildItem -Path $msDir -Recurse -Filter minisign.exe | Where-Object { $_.FullName -like "*$msArch*" } | Select-Object -First 1
            if (-not $msExe) { $msExe = Get-ChildItem -Path $msDir -Recurse -Filter minisign.exe | Select-Object -First 1 }
            if ($msExe) { $env:Path = "$($msExe.DirectoryName);$env:Path" }
        } catch {
            Write-Host "  minisign bootstrap failed: $($_.Exception.Message)"
        }
    }
    if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
        Write-Error 'cjin: release signature verification needs minisign and it could not be fetched. Install it (winget install minisign, scoop install minisign, or choco install minisign) and run this again.'
        exit 1
    }
    $pubKey = Join-Path $WorkDir 'minisign.pub'
    [IO.File]::WriteAllText($pubKey, "untrusted comment: minisign public key BC4D1E6ABCB5B788`n$MinisignPubKeyB64`n", [Text.Encoding]::ASCII)
    # Windows PowerShell 5.1 may treat successful native stderr output as a terminating error.
    $savedPreference = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $result = & minisign -V -p $pubKey -m $ChecksumsFile -x $SigFile 2>&1
    $verifyExit = $LASTEXITCODE
    $ErrorActionPreference = $savedPreference
    if ($verifyExit -ne 0) {
        Write-Error "cjin: signature verification FAILED for checksums.txt; do not proceed. $result"
        exit 1
    }
}

$asset = "cjin-$Version-windows-$arch.zip"
$base = "https://github.com/$Repo/releases/download/$Version"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("cjin-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Write-Host "Installing cjin $Version (windows-$arch)..."
    foreach ($name in @($asset, 'checksums.txt', 'checksums.txt.minisig')) {
        Invoke-WebRequest -Uri "$base/$name" -OutFile (Join-Path $tmp $name) -UseBasicParsing
    }
    Test-MinisignSignature (Join-Path $tmp 'checksums.txt') (Join-Path $tmp 'checksums.txt.minisig') $tmp
    $line = Get-Content (Join-Path $tmp 'checksums.txt') | Where-Object { ($_ -split '\s+')[1] -eq $asset } | Select-Object -First 1
    if (-not $line) { Write-Error "cjin: no checksum for $asset in checksums.txt."; exit 1 }
    $expected = ($line -split '\s+')[0].ToLowerInvariant()
    $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $tmp $asset)).Hash.ToLowerInvariant()
    if ($actual -ne $expected) { Write-Error "cjin: checksum mismatch for $asset (expected $expected, got $actual)."; exit 1 }

    # Reject absolute paths and parent traversal before extraction.
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [IO.Compression.ZipFile]::OpenRead((Join-Path $tmp $asset))
    try {
        foreach ($entry in $zip.Entries) {
            $name = $entry.FullName
            $parts = $name -split '[\\/]'
            if ($name -match '^[\\/]' -or $name -match '^[A-Za-z]:' -or $parts -contains '..') {
                Write-Error "cjin: archive rejected: unsafe member path '$name'."
                exit 1
            }
        }
    }
    finally { $zip.Dispose() }
    $extract = Join-Path $tmp 'x'
    Expand-Archive -Path (Join-Path $tmp $asset) -DestinationPath $extract
    $exe = Join-Path $extract 'cjin.exe'
    if (-not (Test-Path $exe)) { Write-Error 'cjin: the archive did not contain cjin.exe.'; exit 1 }
    $sig = Get-AuthenticodeSignature $exe
    if ($sig.Status -ne 'Valid') { Write-Error "cjin: cjin.exe is not validly signed (status: $($sig.Status))."; exit 1 }
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -Force $exe (Join-Path $InstallDir 'cjin.exe')
    Write-Host "Installed  $InstallDir\cjin.exe"
}
finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not $userPath -or (($userPath -split ';') | ForEach-Object { $_.TrimEnd('\') }) -notcontains $InstallDir.TrimEnd('\')) {
    [Environment]::SetEnvironmentVariable('Path', ($(if ($userPath) { "$userPath;$InstallDir" } else { $InstallDir })), 'User')
    Write-Host "Added $InstallDir to your PATH. Open a new terminal to use it."
}
& (Join-Path $InstallDir 'cjin.exe') --version
Write-Host 'Next, review jin.toml in a trusted repository and run cjin prove --record.'
