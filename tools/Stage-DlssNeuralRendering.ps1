param([string]$Archive, [string]$Destination)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$cache = Join-Path $root 'target/native-sdk/dlssnr-2'
if (!$Destination) { $Destination = Join-Path $root 'target/debug' }
New-Item -ItemType Directory -Force -Path $cache,$Destination | Out-Null
if (!$Archive) {
    $Archive = Join-Path $cache 'ngxnr.7z'
    if (!(Test-Path -LiteralPath $Archive)) {
        Invoke-WebRequest 'https://d1oqksizpb0e3d.cloudfront.net/rtx-remix-ngx_sdk_dlnr%402.7z' -OutFile "$Archive.partial"
        Move-Item -LiteralPath "$Archive.partial" -Destination $Archive -Force
    }
}
if ((Get-FileHash -LiteralPath $Archive).Hash -ne '4BB8651B3AC2180F23DF1F39422C489810A13D445A94DC836C876C18C93ECEFE') {
    throw 'NVIDIA RTX Remix NGX package 2 did not match its pinned SHA-256.'
}
# Windows tar gives these files a fresh modification time on every extraction.
# bindgen watches the headers. Touching them needlessly rebuilds graphics and
# physics dependencies, even when only a game system changed. Check both the
# downloaded archive and the individual cached members against pinned hashes.
$expected = [ordered]@{
    'LICENSE.txt' = '3027F23CA5A46DD9CB8183FBD522983A86F64D7DAAC5982912BF9F214671F294'
    'include/nvsdk_ngx_defs_dlssnr.h' = '16B0FF55B136E6DD65AB8EF23B530E91F2F4FCD11F36D75E1175B9D99D7E0C5C'
    'include/nvsdk_ngx_helpers_dlssnr_vk.h' = '821F1434C8888DB742310F09CE22571F3DA4195AFDF338C8D1C07F0296D8DCE0'
    'lib/Windows_x86_64/rel/nvngx_dlssnr.dll' = '2BC19BC09A7B89DD44F73E2AC0108FCC586E2154BDD0830F242F4F040E28789F'
}
function Test-NeuralMember([string]$File, [string]$ExpectedHash) {
    if (!(Test-Path -LiteralPath $File -PathType Leaf)) { return $false }
    if ((Get-Item -LiteralPath $File -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw 'Expected a local DLSS file, not a link.'
    }
    return (Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash -eq $ExpectedHash
}
$missing = @($expected.Keys | Where-Object {
    -not (Test-NeuralMember (Join-Path $cache $_) $expected[$_])
})
if ($missing.Count) {
    & tar -xf $Archive -C $cache @missing
    if ($LASTEXITCODE) { throw 'DLSS Neural Rendering SDK extraction failed.' }
    foreach ($name in $missing) {
        if (!(Test-NeuralMember (Join-Path $cache $name) $expected[$name])) {
            throw "Unexpected DLSS Neural Rendering file after extraction: $name"
        }
    }
}
$licenses = Join-Path $Destination 'licenses'
New-Item -ItemType Directory -Force -Path $licenses | Out-Null
$targets = @{
    'lib/Windows_x86_64/rel/nvngx_dlssnr.dll' = (Join-Path $Destination 'nvngx_dlssnr.dll')
    'LICENSE.txt' = (Join-Path $licenses 'NVIDIA-DLSS-Neural-Rendering.txt')
}
foreach ($name in $targets.Keys) {
    $out = $targets[$name]
    if (!(Test-NeuralMember $out $expected[$name])) {
        Copy-Item -LiteralPath (Join-Path $cache $name) -Destination $out -Force
        if (!(Test-NeuralMember $out $expected[$name])) {
            throw "Failed to verify staged DLSS file: $name"
        }
    }
}
