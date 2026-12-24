param([string]$Executable = 'target/release/falling-heads.exe')
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$session = Get-Date -Format 'yyyyMMdd-HHmmss-fff'
$qa = Join-Path $root "target/expedition/player-check-$session"
$original = @{}
Push-Location $root
try {
    $exe = (Resolve-Path -LiteralPath $Executable).Path
    $binary = Get-FileHash -LiteralPath $exe -Algorithm SHA256
    $bin = Split-Path -Parent $exe
    $runtime = 'nvngx_dlss.dll','nvngx_dlssd.dll','nvngx_dlssnr.dll','sl.interposer.dll','sl.common.dll','sl.dlss_g.dll','sl.reflex.dll','sl.pcl.dll','nvngx_dlssg.dll','NvLowLatencyVk.dll'
    foreach ($dll in $runtime) {
        if (-not (Test-Path -LiteralPath (Join-Path $bin $dll) -PathType Leaf)) {
            throw "Build the complete player before testing it. Missing $dll."
        }
    }
    if (-not (Test-Path -LiteralPath (Join-Path $bin 'licenses') -PathType Container)) {
        throw 'Missing runtime licenses.'
    }
    $null = New-Item -ItemType Directory -Path $qa
    $null = New-Item -ItemType Directory -Path "$qa/settings"
    # Both direct file loads and Bevy must read from the same package.
    # Screenshots are relative to the working directory. Keep all of them here.
    . (Join-Path $PSScriptRoot 'FallingHeadsAssets.ps1')
    $inventory = @(Copy-FallingHeadsAssets -Source (Join-Path $root 'assets') -Destination (Join-Path $qa 'assets'))
    ConvertTo-Json -InputObject $inventory -Depth 3 | Set-Content -LiteralPath "$qa/assets.sha256.json" -Encoding UTF8
    foreach ($name in 'BEVY_ASSET_ROOT','FALLING_HEADS_PACK','FALLING_HEADS_PRESENTATION','FALLING_HEADS_QUIET','APPDATA','NO_COLOR') {
        $original[$name] = [Environment]::GetEnvironmentVariable($name,'Process')
    }
    $env:BEVY_ASSET_ROOT = $qa
    $env:FALLING_HEADS_PRESENTATION = 'field-notes'
    $env:FALLING_HEADS_PACK = 'field-notes'
    $env:FALLING_HEADS_QUIET = '1'
    $env:APPDATA = Join-Path $qa 'settings'
    $env:NO_COLOR = '1'
    Write-Output "Player test folder $qa"
    Write-Output "SHA256 $($binary.Hash)"
    $game = Start-Process -FilePath $exe -WorkingDirectory $qa -ArgumentList '--smoke-test' -PassThru -WindowStyle Hidden -RedirectStandardError "$qa/err.log" -RedirectStandardOutput "$qa/out.log"
    $null = $game.Handle
    if (-not $game.WaitForExit(245000)) {
        $game.Kill()
        throw "The test exceeded 245 seconds. Review logs in $qa."
    }
    $game.WaitForExit()
    $log = (Get-Content -LiteralPath "$qa/err.log" -Raw) + [Environment]::NewLine + (Get-Content -LiteralPath "$qa/out.log" -Raw)
    if ($game.ExitCode -or $log -notmatch 'SMOKE PASSED' -or $log -match 'panicked at|Validation Error|\sERROR\s|has no mass or inertia|contains no vertices') {
        Get-Content -LiteralPath "$qa/err.log" -Tail 30
        throw "Player test failed with exit code $($game.ExitCode)."
    }
    foreach ($biome in 'Plains','Forest','Desert','Mountains','Underground','Nether','End','Iceland') {
        if ($log -notmatch "SMOKE teleport $biome passed") { throw "Missing $biome landing." }
    }
    if ($log -notmatch 'SMOKE background portal and safe destination passed') { throw 'Portal check missing.' }
    $frames = 'world','nether','snow','pause','settings','energy','laser','waterfall','liquids','world-portal','dragon','night','dragon-breath'
    # The transition frame is optional. On fast GPUs the move can finish before capture.
    Add-Type -AssemblyName System.Drawing
    foreach ($name in $frames) {
        $path = Join-Path $qa "falling-heads-smoke-$name.png"
        if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing $name image." }
        $shot = [Drawing.Bitmap]::new($path)
        try {
            $colors = [Collections.Generic.HashSet[int]]::new()
            for ($y=0; $y -lt $shot.Height; $y+=9) {
                for ($x=0; $x -lt $shot.Width; $x+=9) {
                    $null = $colors.Add($shot.GetPixel($x,$y).ToArgb())
                }
            }
            if ($colors.Count -lt 28) { throw "Check the contents of $path." }
        } finally { $shot.Dispose() }
    }
    if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $binary.Hash) {
        throw 'The player changed during the test.'
    }
    Write-Output "Player passed. Eight regions, portal landing and $($frames.Count) rendered scenes."
} finally {
    foreach ($name in $original.Keys) {
        [Environment]::SetEnvironmentVariable($name,$original[$name],'Process')
    }
    Pop-Location
}
