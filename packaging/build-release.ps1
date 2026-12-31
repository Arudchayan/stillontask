#Requires -Version 7.0
<#
.SYNOPSIS
    Stages an unsigned StillOnTask release bundle under dist/ and optionally
    compiles the per-user NSIS installer.

.DESCRIPTION
    Steps:
      1. Builds the release binaries (cargo build --release -p stillontask -p stillontask-nm)
         unless -SkipBuild is given.
      2. Builds the companion extension (npm ci, npm run build in companion/)
         unless -SkipCompanion is given, and zips .output/chrome-mv3.
      3. Stages dist/StillOnTask-<version>-windows-x64/ with the binaries, the
         companion zip, config.example.toml, README.md, PRIVACY.md, SECURITY.md,
         LICENSE and SHA256SUMS.txt.
      4. Prints every staged file's size and SHA-256.
      5. With -Nsis and makensis on PATH, compiles windows/stillon-task.nsi into
         dist/StillOnTask-<version>-windows-x64-setup.exe and writes its .sha256.

    Nothing is signed. This script only deletes/recreates its own staging folder
    inside dist/ and never touches files outside dist/.

.PARAMETER Version
    Version label used in artifact names and the installer. Defaults to the
    Cargo workspace version (falling back to yyyy.MM.dd if none is found).

.PARAMETER SkipBuild
    Reuse existing target/release binaries instead of running cargo.

.PARAMETER SkipCompanion
    Skip npm ci / npm run build and do not package the companion zip.

.PARAMETER Nsis
    Build the NSIS installer when makensis is available. If it is not on PATH,
    print instructions and exit successfully.
#>
[CmdletBinding()]
param(
    [string]$Version,
    [switch]$SkipBuild,
    [switch]$SkipCompanion,
    [switch]$Nsis
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot
$DistRoot = Join-Path $RepoRoot 'dist'
$CargoToml = Join-Path $RepoRoot 'Cargo.toml'
$CompanionDir = Join-Path $RepoRoot 'companion'
$CompanionOut = Join-Path $CompanionDir '.output\chrome-mv3'
$NsiScript = Join-Path $PSScriptRoot 'windows\stillon-task.nsi'
$Utf8NoBom = [System.Text.UTF8Encoding]::new($false)

function Get-WorkspaceVersion {
    param([Parameter(Mandatory)][string]$Path)
    $inWorkspacePackage = $false
    foreach ($line in Get-Content -LiteralPath $Path) {
        $trimmed = $line.Trim()
        if ($trimmed -match '^\[(?<name>[^\]]+)\]$') {
            $inWorkspacePackage = ($Matches['name'] -eq 'workspace.package')
            continue
        }
        if ($inWorkspacePackage -and $trimmed -match '^version\s*=\s*"(?<version>[^"]+)"') {
            return $Matches['version']
        }
    }
    return $null
}

function Invoke-Checked {
    param(
        [Parameter(Mandatory)][string]$FilePath,
        [string[]]$ArgumentList = @(),
        [Parameter(Mandatory)][string]$WorkingDirectory
    )
    Write-Host "==> $FilePath $($ArgumentList -join ' ')"
    Push-Location -LiteralPath $WorkingDirectory
    try {
        & $FilePath @ArgumentList
        $exitCode = $LASTEXITCODE
    } finally {
        Pop-Location
    }
    if ($exitCode -ne 0) {
        throw "$FilePath exited with code $exitCode"
    }
}

function Get-Sha256Lower {
    param([Parameter(Mandatory)][string]$Path)
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

if ([string]::IsNullOrWhiteSpace($Version)) {
    $Version = Get-WorkspaceVersion -Path $CargoToml
    if ([string]::IsNullOrWhiteSpace($Version)) {
        $Version = Get-Date -Format 'yyyy.MM.dd'
    }
    Write-Host "No -Version supplied; using $Version"
}
if ($Version -notmatch '^[0-9A-Za-z][0-9A-Za-z.+-]*$') {
    throw "Invalid -Version '$Version': use only letters, digits, '.', '+' and '-' (no spaces or path separators)."
}

$StageName = "StillOnTask-$Version-windows-x64"
$StageDir = Join-Path $DistRoot $StageName
$SetupName = "$StageName-setup.exe"
$SetupPath = Join-Path $DistRoot $SetupName
$CompanionZipName = "StillOnTask-Companion-$Version-chrome.zip"

# Safety rail: this script may only delete/recreate the staging folder inside dist/.
$distFull = [System.IO.Path]::GetFullPath($DistRoot)
$stageFull = [System.IO.Path]::GetFullPath($StageDir)
$distPrefix = $distFull.TrimEnd([System.IO.Path]::DirectorySeparatorChar) + [System.IO.Path]::DirectorySeparatorChar
if (-not $stageFull.StartsWith($distPrefix, [System.StringComparison]::OrdinalIgnoreCase) -or
    (Split-Path -Leaf $stageFull) -ne $StageName) {
    throw "Refusing to use a staging directory outside dist/: $stageFull"
}

if (-not (Test-Path -LiteralPath $NsiScript -PathType Leaf)) {
    throw "NSIS script not found at $NsiScript"
}

if (-not $SkipBuild) {
    Invoke-Checked -FilePath 'cargo' -ArgumentList @('build', '--release', '-p', 'stillontask', '-p', 'stillontask-nm') -WorkingDirectory $RepoRoot
}

if (-not $SkipCompanion) {
    Invoke-Checked -FilePath 'npm.cmd' -ArgumentList @('ci') -WorkingDirectory $CompanionDir
    Invoke-Checked -FilePath 'npm.cmd' -ArgumentList @('run', 'build') -WorkingDirectory $CompanionDir
}

# Files copied verbatim from the repo / build output into the staging folder.
$stagedFiles = [ordered]@{
    'stillontask.exe'     = Join-Path $RepoRoot 'target\release\stillontask.exe'
    'stillontask-nm.exe'  = Join-Path $RepoRoot 'target\release\stillontask-nm.exe'
    'config.example.toml' = Join-Path $RepoRoot 'config.example.toml'
    'README.md'           = Join-Path $RepoRoot 'README.md'
    'PRIVACY.md'          = Join-Path $RepoRoot 'PRIVACY.md'
    'SECURITY.md'         = Join-Path $RepoRoot 'SECURITY.md'
    'LICENSE'             = Join-Path $RepoRoot 'LICENSE'
}

$missing = [System.Collections.Generic.List[string]]::new()
foreach ($entry in $stagedFiles.GetEnumerator()) {
    if (-not (Test-Path -LiteralPath $entry.Value -PathType Leaf)) {
        $missing.Add("$($entry.Key) (expected $($entry.Value))")
    }
}
if (-not $SkipCompanion -and -not (Test-Path -LiteralPath (Join-Path $CompanionOut 'manifest.json') -PathType Leaf)) {
    $missing.Add("companion build output (expected $(Join-Path $CompanionOut 'manifest.json'))")
}
if ($missing.Count -gt 0) {
    throw ("Cannot stage release; missing:`n  - " + ($missing -join "`n  - ") + "`nBuild them first (or omit -SkipBuild / -SkipCompanion).")
}

if (-not (Test-Path -LiteralPath $DistRoot -PathType Container)) {
    New-Item -ItemType Directory -Path $DistRoot | Out-Null
}
if (Test-Path -LiteralPath $StageDir) {
    Remove-Item -LiteralPath $StageDir -Recurse -Force
}
New-Item -ItemType Directory -Path $StageDir | Out-Null

foreach ($entry in $stagedFiles.GetEnumerator()) {
    Copy-Item -LiteralPath $entry.Value -Destination (Join-Path $StageDir $entry.Key)
}

if ($SkipCompanion) {
    Write-Host 'Skipping companion zip (-SkipCompanion).'
} else {
    Compress-Archive -Path (Join-Path $CompanionOut '*') -DestinationPath (Join-Path $StageDir $CompanionZipName) -CompressionLevel Optimal
}

# SHA256SUMS.txt uses the sha256sum format: "<lowercase hex>  <filename>".
$sumLines = @()
$rows = foreach ($file in Get-ChildItem -LiteralPath $StageDir -File | Sort-Object Name) {
    $hash = Get-Sha256Lower -Path $file.FullName
    $sumLines += "$hash  $($file.Name)"
    [pscustomobject]@{ Name = $file.Name; Bytes = $file.Length; Sha256 = $hash }
}
$sumsPath = Join-Path $StageDir 'SHA256SUMS.txt'
[System.IO.File]::WriteAllText($sumsPath, (($sumLines -join "`n") + "`n"), $Utf8NoBom)

Write-Host ''
Write-Host "Staged $StageName ($StageDir)"
foreach ($row in $rows) {
    Write-Host ("  {0,10:N0} bytes  {1}  {2}" -f $row.Bytes, $row.Sha256, $row.Name)
}
$sumsInfo = Get-Item -LiteralPath $sumsPath
Write-Host ("  {0,10:N0} bytes  {1}  {2}" -f $sumsInfo.Length, (Get-Sha256Lower -Path $sumsPath), 'SHA256SUMS.txt')

Write-Host ''
if ($Nsis) {
    $makensis = Get-Command -Name 'makensis' -ErrorAction SilentlyContinue
    if ($null -eq $makensis) {
        Write-Warning 'makensis was not found on PATH; the NSIS installer was not built.'
        Write-Host '  Install NSIS 3 (https://nsis.sourceforge.io/Download) and re-run:'
        Write-Host "    pwsh -File packaging/build-release.ps1 -Version $Version -Nsis"
        Write-Host '  Or compile manually:'
        Write-Host "    makensis /DVERSION=$Version /DSOURCE_DIR=`"$StageDir`" /DOUT_FILE=`"$SetupPath`" /DICON_FILE=`"$(Join-Path $RepoRoot 'assets\logo\stillon-task.ico')`" `"$NsiScript`""
    } else {
        Invoke-Checked -FilePath $makensis.Source -ArgumentList @(
            "/DVERSION=$Version",
            "/DSOURCE_DIR=$StageDir",
            "/DOUT_FILE=$SetupPath",
            "/DICON_FILE=$(Join-Path $RepoRoot 'assets\logo\stillon-task.ico')",
            $NsiScript
        ) -WorkingDirectory $RepoRoot
        if (-not (Test-Path -LiteralPath $SetupPath -PathType Leaf)) {
            throw "makensis finished but did not produce $SetupPath"
        }
        $setupInfo = Get-Item -LiteralPath $SetupPath
        $setupHash = Get-Sha256Lower -Path $SetupPath
        $setupShaPath = "$SetupPath.sha256"
        [System.IO.File]::WriteAllText($setupShaPath, "$setupHash  $SetupName`n", $Utf8NoBom)
        Write-Host ''
        Write-Host "Installer written (unsigned, no code signature): $SetupPath"
        Write-Host ("  {0,10:N0} bytes  {1}  {2}" -f $setupInfo.Length, $setupHash, $SetupName)
        Write-Host "  Checksum file: $setupShaPath"
    }
} else {
    Write-Host 'NSIS installer not requested. To build it (requires NSIS 3 with makensis on PATH):'
    Write-Host "  pwsh -File packaging/build-release.ps1 -Version $Version -Nsis"
}
