param([switch]$CompareSource)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$resolve=Join-Path $PSScriptRoot 'Launch-FallingHeads.ps1'
$current=Join-Path $root 'builds/active.json'
$initial=(Get-FileHash -LiteralPath $current -Algorithm SHA256).Hash
$manifest=Get-Content -LiteralPath $current -Raw -Encoding UTF8 | ConvertFrom-Json
if ($manifest.version -notmatch '^\d{8}-\d{6}-[a-f0-9]{10}$') {throw 'Expected an installed version from the local publisher.'}
$folder=Join-Path $root ('builds/'+$manifest.version)
$game=Join-Path $folder 'FallingHeads.exe'
$desktop=[Environment]::GetFolderPath('Desktop')
$com=New-Object -ComObject WScript.Shell
$hostExe=Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
foreach ($name in 'Play','Field Notes') {
    $path=Join-Path $desktop "Falling Heads - $name.lnk"
    if (-not (Test-Path -LiteralPath $path)) {throw "Missing shortcut $name"}
    $link=$com.CreateShortcut($path)
    $arguments='-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "' + $resolve + '"'
    $mode=@()
    if ($name -eq 'Field Notes') { $mode=@('-FieldNotes'); $arguments+=' -FieldNotes' }
    if ($link.TargetPath -ne $hostExe -or $link.WorkingDirectory -ne $root -or $link.Arguments -ne $arguments) {
        throw "Unexpected launcher configuration for $name"
    }
    $icon=$link.IconLocation -replace ',\s*-?\d+$',''
    if (-not $icon.StartsWith($folder+'\',[StringComparison]::OrdinalIgnoreCase) -or -not (Test-Path -LiteralPath $icon)) {
        throw "Shortcut icon for $name does not match the installation."
    }
    $selected=& $hostExe -NoProfile -File $resolve -ResolveOnly @mode
    if ($LASTEXITCODE -or $selected -ne $game) {throw "Unexpected release for $name"}
}
$runtime=@($manifest.runtimeDlls.PSObject.Properties.Name)
if ($runtime.Count -ne 10) { throw 'Expected a full set of ten verified native libraries.' }
$expected=@{}
if ($manifest.assetIndexSha256) {
    $index=Join-Path $folder 'assets.sha256.json'
    if ((Get-FileHash -LiteralPath $index -Algorithm SHA256).Hash -ne $manifest.assetIndexSha256) {
        throw 'Asset inventory hash has changed.'
    }
    foreach ($row in (Get-Content -LiteralPath $index -Raw -Encoding UTF8 | ConvertFrom-Json)) {
        if ($row.sha256 -notmatch '^[a-f0-9]{64}$' -or $expected.ContainsKey($row.path)) {throw 'Invalid asset entry.'}
        $expected[$row.path]=$row.sha256
    }
    if ($expected.Count -ne $manifest.assetCount) {throw 'Inventory count differs from the active release.'}
} elseif (-not $CompareSource) {throw 'Older installation. Use -CompareSource to compare with the current project assets.'}
$assets=Join-Path $folder 'assets'
$source=Join-Path $root 'assets'
. (Join-Path $PSScriptRoot 'FallingHeadsAssets.ps1')
$files=@(Get-FallingHeadsAssetFiles -Source $assets)
$legacyFiles=0
if ($expected.Count) {
    $all=@(Get-ChildItem -LiteralPath $assets -File -Recurse -Force).Count
    if ($all -ne $manifest.assetCount -or $files.Count -ne $manifest.assetCount) {throw 'Installed asset count differs from the active release.'}
} else {
    $legacyFiles=@(Get-ChildItem -LiteralPath $assets -File -Recurse -Force).Count-$files.Count
    if ($legacyFiles) {Write-Warning "Legacy build includes $legacyFiles extra non-game files. Only runtime assets and credits are compared."}
}
if ($CompareSource -and @(Get-FallingHeadsAssetFiles -Source $source).Count -ne $files.Count) {
    throw 'Project and installation have different asset counts.'
}
foreach ($file in $files) {
    $relative=$file.FullName.Substring($assets.Length+1)
    $hash=(Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash
    if ($expected.Count -and $expected[$relative] -ne $hash) {throw "Unexpected or modified asset $relative"}
    if ($CompareSource) {
        $other=Join-Path $source $relative
        if ((Get-FileHash -LiteralPath $other -Algorithm SHA256).Hash -ne $hash) {throw "Source differs from installation for $relative"}
    }
}
if ((Get-FileHash -LiteralPath $current -Algorithm SHA256).Hash -ne $initial) {throw 'Active build changed during inspection.'}
[PSCustomObject]@{Version=$manifest.version;SHA256=$manifest.sha256;Shortcuts=2;NativeLibraries=$runtime.Count;Assets=$files.Count;Indexed=$expected.Count;LegacyExtras=$legacyFiles;MatchesSource=$CompareSource.IsPresent}
