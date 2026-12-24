param(
    # Native graphics crates produce large LLVM work items with ThinLTO.
    [ValidateRange(1,8)][int]$Jobs=1,
    [switch]$ThinLto,
    [switch]$LowMemory
)
$ErrorActionPreference='Stop'
if ($LowMemory -and ($ThinLto -or $Jobs -ne 1)) {throw 'Use -LowMemory with one job and no ThinLTO.'}
$root=Split-Path -Parent $PSScriptRoot
$settings=Get-Content -LiteralPath (Join-Path $PSScriptRoot 'build-environment.json') -Raw | ConvertFrom-Json
$toolchain='+'+$settings.rustc
$savedProfile=@{}
Push-Location $root
try {
    # Keep release optimisation and the PDB while avoiding an all-crate
    # ThinLTO pass. On this host the latter exhausted Windows commit even
    # with a single job. Only this process and its children see these values.
    if (-not $ThinLto) {
        $profile=@{CARGO_PROFILE_RELEASE_LTO='off';CARGO_PROFILE_RELEASE_DEBUG='1';CARGO_PROFILE_RELEASE_CODEGEN_UNITS='32'}
        foreach ($key in $profile.Keys) {
            $savedProfile[$key]=[Environment]::GetEnvironmentVariable($key,'Process')
            [Environment]::SetEnvironmentVariable($key,$profile[$key],'Process')
        }
        Write-Output 'Native player, release, optimisation level 3, 32 codegen units, limited symbols, no cross-crate LTO.'
    }
    # Use the project toolchain without changing the user's global rustup default.
    & rustc $toolchain --version
    if($LASTEXITCODE){throw 'The pinned project toolchain is missing.'}
    $dest=Join-Path $root 'target/release'
    if ($env:CARGO_TARGET_DIR) { throw 'Clear CARGO_TARGET_DIR for this local build. The publisher expects target/release.' }
    & (Join-Path $PSScriptRoot 'Stage-DlssNeuralRendering.ps1') -Destination $dest
    if ($LowMemory) {
        # Restrict the change to this binary. Cached Bevy, Avian and graphics
        # crates use the same release profile as the ordinary one-job build.
        Write-Output 'Final game crate only: 128 codegen units, no debug information. Publish with -OmitSymbols.'
        & cargo $toolchain rustc --offline --locked --release --no-default-features --jobs 1 --bin falling-heads -- -C codegen-units=128 -C debuginfo=0
    } else {
        & cargo $toolchain build --offline --locked --release --no-default-features --jobs $Jobs --bin falling-heads
    }
    if($LASTEXITCODE){throw 'Player build failed. No active build has been changed.'}
    $sdk=Join-Path $root '../../south-balcony-twin/vendor/DLSS'
    foreach ($name in @('nvngx_dlss.dll','nvngx_dlssd.dll')) {
        $source=Join-Path $sdk "lib/Windows_x86_64/rel/$name"
        $target=Join-Path $dest $name
        Copy-Item -LiteralPath $source -Destination $target -Force
        if ((Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $target).Hash) {
            throw "Runtime DLL copy mismatch: $name"
        }
    }
    & (Join-Path $PSScriptRoot 'Stage-Streamline.ps1') -Destination $dest
    Get-FileHash -LiteralPath (Join-Path $dest 'falling-heads.exe') -Algorithm SHA256
} finally {
    foreach ($key in $savedProfile.Keys) {
        [Environment]::SetEnvironmentVariable($key,$savedProfile[$key],'Process')
    }
    Pop-Location
}
