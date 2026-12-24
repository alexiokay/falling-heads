param([Parameter(Mandatory=$true)][string]$Executable, [switch]$OmitSymbols)
$ErrorActionPreference = 'Stop'
$gameRoot = Split-Path -Parent $PSScriptRoot
$sourceExe = (Resolve-Path -LiteralPath $Executable).Path
$hash = (Get-FileHash -LiteralPath $sourceExe -Algorithm SHA256).Hash
$version = (Get-Date -Format 'yyyyMMdd-HHmmss') + '-' + $hash.Substring(0,10).ToLowerInvariant()
$builds = Join-Path $gameRoot 'builds'
$release = Join-Path $builds $version
if (Test-Path -LiteralPath $release) { throw 'Release already exists; publication never overwrites an installed release.' }
New-Item -ItemType Directory -Path $release -Force | Out-Null
Copy-Item -LiteralPath $sourceExe -Destination (Join-Path $release 'FallingHeads.exe')
# Keep matching symbols beside this immutable binary. Otherwise the next build
# replaces target/debug's PDB and future panic stacks lose their source lines.
$symbols = Join-Path (Split-Path -Parent $sourceExe) 'falling_heads.pdb'
if (!$OmitSymbols -and (Test-Path -LiteralPath $symbols)) {
    Copy-Item -LiteralPath $symbols -Destination (Join-Path $release 'falling_heads.pdb')
}
. (Join-Path $PSScriptRoot 'FallingHeadsAssets.ps1')
$assetIndex = @(Copy-FallingHeadsAssets -Source (Join-Path $gameRoot 'assets') -Destination (Join-Path $release 'assets'))
$assetCount = $assetIndex.Count
if ((Get-FileHash -LiteralPath (Join-Path $release 'FallingHeads.exe') -Algorithm SHA256).Hash -ne $hash) { throw 'Copied executable failed integrity verification.' }
$runtimeDlls = [ordered]@{}
foreach ($dll in @('nvngx_dlss.dll','nvngx_dlssd.dll','nvngx_dlssnr.dll','sl.interposer.dll','sl.common.dll','sl.dlss_g.dll','sl.reflex.dll','sl.pcl.dll','nvngx_dlssg.dll','NvLowLatencyVk.dll')) {
    $sourceDll = Join-Path (Split-Path -Parent $sourceExe) $dll
    $copiedDll = Join-Path $release $dll
    Copy-Item -LiteralPath $sourceDll -Destination $copiedDll
    $dllHash = (Get-FileHash -LiteralPath $sourceDll -Algorithm SHA256).Hash
    if ((Get-FileHash -LiteralPath $copiedDll -Algorithm SHA256).Hash -ne $dllHash) { throw "Runtime DLL copy mismatch: $dll" }
    $runtimeDlls[$dll] = $dllHash
}
Copy-Item -LiteralPath (Join-Path (Split-Path -Parent $sourceExe) 'licenses') -Destination (Join-Path $release 'licenses') -Recurse
foreach ($license in @('MIT','APACHE')) {
    Copy-Item -LiteralPath (Join-Path $gameRoot "vendor/bevy_solari/LICENSE-$license") -Destination (Join-Path $release "licenses/Bevy-Solari-$license.txt")
    Copy-Item -LiteralPath (Join-Path $gameRoot "vendor/bevy_anti_alias/LICENSE-$license") -Destination (Join-Path $release "licenses/Bevy-Anti-Alias-$license.txt")
}
# The full asset audit is opt-in. The play shortcut still verifies only the
# program and native libraries to avoid hashing the artwork on every launch.
$inventory = Join-Path $release 'assets.sha256.json'
ConvertTo-Json -InputObject $assetIndex -Depth 3 | Set-Content -LiteralPath $inventory -Encoding UTF8
$inventoryHash = (Get-FileHash -LiteralPath $inventory -Algorithm SHA256).Hash
$manifest = [ordered]@{version=$version;sha256=$hash;runtimeDlls=$runtimeDlls;assetCount=$assetCount;assetIndexSha256=$inventoryHash;publishedUtc=[DateTime]::UtcNow.ToString('o')}
$staged = Join-Path $builds ('active-' + [Guid]::NewGuid().ToString('N') + '.json')
$manifest | ConvertTo-Json | Set-Content -LiteralPath $staged -Encoding UTF8
$active = Join-Path $builds 'active.json'
if (Test-Path -LiteralPath $active) {
    # A real backup path works in both Windows PowerShell and PowerShell 7;
    # some .NET bindings coerce a null path into an invalid empty string.
    # Keep a versioned pointer to the last release for an offline rollback.
    $backup = Join-Path $builds ('active-before-' + $version + '.json')
    [IO.File]::Replace($staged,$active,$backup)
} else { [IO.File]::Move($staged,$active) }
$desktop = [Environment]::GetFolderPath('Desktop')
$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut((Join-Path $desktop 'Falling Heads - Play.lnk'))
$shortcut.TargetPath = Join-Path $env:SystemRoot 'System32/WindowsPowerShell/v1.0/powershell.exe'
$shortcut.Arguments = '-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "' + (Join-Path $PSScriptRoot 'Launch-FallingHeads.ps1') + '"'
$shortcut.WorkingDirectory = $gameRoot
# Game icon (tools/Make-Icon.ps1) from a theme pack in the assets copy above;
# an installed theme's icon wins over the free pack's.
$icon = Get-ChildItem -Path (Join-Path $release 'assets/packs/*/icon/falling-heads.ico') -ErrorAction SilentlyContinue |
    Where-Object { $_.Directory.Parent.Name -ne 'field-notes' } |
    Sort-Object { $_.Directory.Parent.Name -eq 'free' }, { $_.Directory.Parent.Name } | Select-Object -First 1
$shortcut.IconLocation = if ($icon) { $icon.FullName + ',0' } else { (Join-Path $release 'FallingHeads.exe') + ',0' }
$shortcut.Description = 'Play the latest verified Falling Heads build'
$shortcut.Save()
if (Test-Path -LiteralPath (Join-Path $release 'assets/packs/field-notes/pack.json')) {
    $field = $shell.CreateShortcut((Join-Path $desktop 'Falling Heads - Field Notes.lnk'))
    $field.TargetPath = $shortcut.TargetPath
    $field.Arguments = $shortcut.Arguments + ' -FieldNotes'
    $field.WorkingDirectory = $gameRoot
    $fieldIcon = Join-Path $release 'assets/packs/field-notes/icon/falling-heads.ico'
    $field.IconLocation = if (Test-Path -LiteralPath $fieldIcon) { $fieldIcon + ',0' } else { $shortcut.IconLocation }
    $field.Description = 'Field Notes graphics and panoramas, with your existing expedition and hero'
    $field.Save()
}
$manifest | ConvertTo-Json
