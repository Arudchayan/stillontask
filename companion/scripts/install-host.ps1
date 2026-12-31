<#
.SYNOPSIS
Per-user install of the StillOnTask native messaging host.

.DESCRIPTION
Writes com.stillontask.host.json (Chromium native-host manifest) and registers
its path under HKCU for Chrome, Edge and Brave. No administrator rights are
needed and nothing outside the current user's profile is touched.

With -WhatIf (alias -DryRun) the manifest is written to a temporary directory
(or to -ManifestDir when given), the registry operations are printed, and the
registry is not modified.

.PARAMETER HostExe
Path to stillontask-nm.exe. Default:
%LOCALAPPDATA%\Programs\StillOnTask\stillontask-nm.exe

.PARAMETER ManifestDir
Directory for the host manifest. Default:
%LOCALAPPDATA%\StillOnTask\native-host

.PARAMETER WhatIf
Dry-run mode; also accepted as -DryRun.
#>
param(
    [string]$HostExe = (Join-Path $env:LOCALAPPDATA 'Programs\StillOnTask\stillontask-nm.exe'),
    [string]$ManifestDir,
    [Alias('DryRun')]
    [switch]$WhatIf
)

$ErrorActionPreference = 'Stop'

$HostName = 'com.stillontask.host'
$ManifestFileName = 'com.stillontask.host.json'
$Description = 'StillOnTask companion bridge'
# Pinned Chromium extension origin (scripts/extension-id.mjs, checked by build).
$AllowedOrigin = 'chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/'
$RegistrySubKeys = @(
    'Software\Google\Chrome\NativeMessagingHosts\com.stillontask.host',
    'Software\Microsoft\Edge\NativeMessagingHosts\com.stillontask.host',
    'Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.stillontask.host'
)

if (-not [IO.Path]::IsPathRooted($HostExe)) {
    $HostExe = Join-Path (Get-Location).ProviderPath $HostExe
}
$HostExe = [IO.Path]::GetFullPath($HostExe)

$explicitManifestDir = -not [string]::IsNullOrWhiteSpace($ManifestDir)
if (-not $explicitManifestDir) {
    if ($WhatIf) {
        $ManifestDir = Join-Path ([IO.Path]::GetTempPath()) ('StillOnTask-host-dryrun-' + [Guid]::NewGuid().ToString('N'))
    }
    else {
        $ManifestDir = Join-Path $env:LOCALAPPDATA 'StillOnTask\native-host'
    }
}
$ManifestPath = Join-Path ([IO.Path]::GetFullPath($ManifestDir)) $ManifestFileName

if (-not (Test-Path -LiteralPath $HostExe -PathType Leaf)) {
    if ($WhatIf) {
        Write-Warning "host executable not found (dry run continues): $HostExe"
    }
    else {
        throw "Host executable not found: $HostExe. Build it with 'cargo build --release -p stillontask-nm' or pass -HostExe."
    }
}

$manifest = [ordered]@{
    name            = $HostName
    description     = $Description
    path            = $HostExe
    type            = 'stdio'
    allowed_origins = @($AllowedOrigin)
}
$json = ($manifest | ConvertTo-Json -Depth 4) + [Environment]::NewLine

New-Item -ItemType Directory -Path $ManifestDir -Force | Out-Null
[IO.File]::WriteAllText($ManifestPath, $json, [Text.UTF8Encoding]::new($false))
if ($WhatIf) {
    Write-Output "[dry-run] wrote host manifest $ManifestPath"
}
else {
    Write-Output "wrote host manifest $ManifestPath"
}

foreach ($subKey in $RegistrySubKeys) {
    if ($WhatIf) {
        Write-Output "[dry-run] would set HKCU\$subKey (default) = $ManifestPath"
        continue
    }
    $keyPath = "HKCU:\$subKey"
    New-Item -Path $keyPath -Force | Out-Null
    Set-Item -LiteralPath $keyPath -Value $ManifestPath
    Write-Output "registered HKCU\$subKey = $ManifestPath"
}

if ($WhatIf) {
    Write-Output '[dry-run] registry was not modified'
}
