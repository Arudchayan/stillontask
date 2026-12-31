<#
.SYNOPSIS
Per-user uninstall of the StillOnTask native messaging host registration.

.DESCRIPTION
Removes the host manifest and only those HKCU native-messaging host keys whose
default value points at that manifest (Chrome, Edge, Brave). Keys pointing
somewhere else are left untouched. No administrator rights are needed.

With -WhatIf (alias -DryRun) the operations are printed and nothing is changed.

.PARAMETER ManifestDir
Directory containing com.stillontask.host.json. Default:
%LOCALAPPDATA%\StillOnTask\native-host (pass the same directory that was given
to install-host.ps1 -ManifestDir).

.PARAMETER WhatIf
Dry-run mode; also accepted as -DryRun.
#>
param(
    [string]$ManifestDir,
    [Alias('DryRun')]
    [switch]$WhatIf
)

$ErrorActionPreference = 'Stop'

$ManifestFileName = 'com.stillontask.host.json'
$RegistrySubKeys = @(
    'Software\Google\Chrome\NativeMessagingHosts\com.stillontask.host',
    'Software\Microsoft\Edge\NativeMessagingHosts\com.stillontask.host',
    'Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.stillontask.host'
)

if ([string]::IsNullOrWhiteSpace($ManifestDir)) {
    $ManifestDir = Join-Path $env:LOCALAPPDATA 'StillOnTask\native-host'
}
$ManifestPath = Join-Path ([IO.Path]::GetFullPath($ManifestDir)) $ManifestFileName

foreach ($subKey in $RegistrySubKeys) {
    $keyPath = "HKCU:\$subKey"
    $item = Get-Item -LiteralPath $keyPath -ErrorAction SilentlyContinue
    if ($null -eq $item) {
        Write-Output "not present: HKCU\$subKey"
        continue
    }
    $value = [string]$item.GetValue('')
    if (-not [StringComparer]::OrdinalIgnoreCase.Equals($value, $ManifestPath)) {
        Write-Output "left untouched: HKCU\$subKey (points to '$value')"
        continue
    }
    if ($WhatIf) {
        Write-Output "[dry-run] would remove HKCU\$subKey (points to $ManifestPath)"
        continue
    }
    Remove-Item -LiteralPath $keyPath -Force
    Write-Output "removed HKCU\$subKey"
}

if (Test-Path -LiteralPath $ManifestPath -PathType Leaf) {
    if ($WhatIf) {
        Write-Output "[dry-run] would delete $ManifestPath"
    }
    else {
        Remove-Item -LiteralPath $ManifestPath -Force
        Write-Output "deleted $ManifestPath"
    }
}
else {
    Write-Output "manifest not present: $ManifestPath"
}

if ($WhatIf) {
    Write-Output '[dry-run] no registry keys or files were changed'
}
