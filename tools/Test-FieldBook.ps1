param([switch]$SkipBuild,[string]$Executable='target/debug/falling-heads.exe',[ValidateSet('field-notes','free')][string]$Pack='field-notes')
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$session=Get-Date -Format 'yyyyMMdd-HHmmss-fff'
$qa=Join-Path $root "target/expedition/review-$session"
$shots=Join-Path $root "target/expedition/shots"
$old=@{}
Push-Location $root
try {
    foreach ($name in 'BEVY_ASSET_ROOT','FALLING_HEADS_PACK','FALLING_HEADS_QUIET','APPDATA','RUSTUP_TOOLCHAIN') {
        $old[$name]=[Environment]::GetEnvironmentVariable($name,'Process')
    }
    $env:RUSTUP_TOOLCHAIN='1.99.1'
    if (-not $SkipBuild) {
        & cargo build --locked --offline -j 1
        if ($LASTEXITCODE) {throw 'Build failed'}
    }
    $null=New-Item -ItemType Directory -Force -Path $shots,"$qa/settings"
    $env:BEVY_ASSET_ROOT=$root
    if(-not (Test-Path -LiteralPath "assets/packs/$Pack/pack.json")){throw "Unknown theme $Pack"}
    $env:FALLING_HEADS_PACK=$Pack
    $env:FALLING_HEADS_QUIET='1'
    $env:APPDATA=Join-Path $qa 'settings'
    $exe=(Resolve-Path -LiteralPath $Executable).Path
    $start=[DateTime]::UtcNow
    $game=Start-Process -FilePath $exe -WorkingDirectory $root -ArgumentList @('--ui-smoke-test','--field-review') -PassThru -WindowStyle Hidden -RedirectStandardError "$qa/err.log" -RedirectStandardOutput "$qa/out.log"
    $null=$game.Handle
    if(-not $game.WaitForExit(210000)){ $game.Kill(); throw "Review timed out. Logs in $qa" }
    $game.WaitForExit()
    $frames=@(Get-ChildItem -LiteralPath $shots -File -Filter '*.png' | Where-Object LastWriteTimeUtc -ge $start)
    foreach ($frame in $frames) { Copy-Item -LiteralPath $frame.FullName -Destination $qa }
    $err=Get-Content -LiteralPath "$qa/err.log" -Raw
    Write-Output "Field review $qa"
    Write-Output "$($frames.Count) fresh frames, exit $($game.ExitCode)"
    if ($game.ExitCode -or $frames.Count -ne 28 -or $err -notmatch 'FIELD REVIEW PASSED' -or $err -match 'panicked at|Validation Error|\sERROR\s|has no mass or inertia|contains no vertices') {
        Get-Content -LiteralPath "$qa/err.log" -Tail 30
        throw 'Field review failed'
    }
    Add-Type -AssemblyName System.Drawing
    foreach ($frame in $frames) {
        $sample = [Drawing.Bitmap]::new($frame.FullName)
        try {
            $palette = [Collections.Generic.HashSet[int]]::new()
            for ($y=0; $y -lt $sample.Height; $y+=9) {
                for ($x=0; $x -lt $sample.Width; $x+=9) {
                    $null = $palette.Add($sample.GetPixel($x,$y).ToArgb())
                }
            }
            if ($palette.Count -lt 28) { throw "Blank frame or missing artwork in $($frame.Name)" }
        } finally { $sample.Dispose() }
    }
    Write-Output 'Field review passed'
} finally {
    foreach($name in $old.Keys){ [Environment]::SetEnvironmentVariable($name,$old[$name],'Process') }
    Pop-Location
}
