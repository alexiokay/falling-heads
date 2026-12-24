param()
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$archive=Join-Path $root 'target/native-sdk/dlssnr-2/ngxnr.7z'
if (!(Test-Path -LiteralPath $archive -PathType Leaf)) { throw 'Stage the pinned SDK before running this offline test.' }
$qa=Join-Path $root ('target/expedition/sdk-test-'+[Guid]::NewGuid().ToString('N'))
$script=Join-Path $qa 'tools/Stage-DlssNeuralRendering.ps1'
$cache=Join-Path $qa 'target/native-sdk/dlssnr-2'
$bin=Join-Path $qa 'player'
$null=New-Item -ItemType Directory -Path (Split-Path -Parent $script)
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'Stage-DlssNeuralRendering.ps1') -Destination $script
$def=Join-Path $cache 'include/nvsdk_ngx_defs_dlssnr.h'
$helper=Join-Path $cache 'include/nvsdk_ngx_helpers_dlssnr_vk.h'
$dll=Join-Path $bin 'nvngx_dlssnr.dll'
$lic=Join-Path $bin 'licenses/NVIDIA-DLSS-Neural-Rendering.txt'
function Get-StageInfo {
    foreach ($path in @($def,$helper,$dll,$lic)) {
        $file=Get-Item -LiteralPath $path
        if (!$file.Length) {throw "Empty file $path"}
        $file.LastWriteTimeUtc.Ticks.ToString()+' '+(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
    }
}
& $script -Archive $archive -Destination $bin
$first=@(Get-StageInfo)
& $script -Archive $archive -Destination $bin
$repeat=@(Get-StageInfo)
if (($first -join ',') -ne ($repeat -join ',')) {throw 'Unchanged files were rewritten.'}
# This is a throwaway copy of the script, its cache and its destination.
# Do not alter the files used by Cargo or the real player.
[IO.File]::WriteAllText($def,'incomplete')
[IO.File]::WriteAllText($lic,'incomplete')
& $script -Archive $archive -Destination $bin
$repair=@(Get-StageInfo)
foreach ($index in 0..3) {
    if ($first[$index].Split(' ')[1] -ne $repair[$index].Split(' ')[1]) {throw 'Mismatched content after repair.'}
}
foreach ($index in @(1,2)) {
    if ($first[$index] -ne $repair[$index]) {throw 'Repaired an unrelated file.'}
}
Write-Output 'DLSS staging passed. Fresh install, unchanged rerun and selective recovery in an isolated folder.'
