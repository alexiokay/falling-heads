# Read assets one directory at a time. Never walk into version control, links,
# editor metadata, prompts or shell scripts when creating a runnable copy.
function Get-FallingHeadsAssetFiles {
    param([Parameter(Mandatory=$true)][string]$Source)
    $first = Get-Item -LiteralPath $Source -Force
    if (-not $first.PSIsContainer -or ($first.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Expected a local asset directory.'
    }
    $queue = [Collections.Generic.Stack[string]]::new()
    $queue.Push($first.FullName)
    $art = @('.png','.webp','.jpg','.jpeg','.ico','.ttf','.otf','.glb','.gltf','.ogg','.oga','.wav','.mp3','.flac','.ron','.wesl','.wgsl','.ktx2','.basis','.meta')
    while ($queue.Count) {
        $dir = $queue.Pop()
        foreach ($entry in Get-ChildItem -LiteralPath $dir -Force) {
            if ($entry.Name.StartsWith('.') -or $entry.Name -in 'desktop.ini','Thumbs.db','prompts.txt','convert_mp3_to_ogg.bat') {continue}
            if ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) {throw "Linked entry in assets: $($entry.Name)"}
            if ($entry.PSIsContainer) {
                if ($entry.Name -eq 'node_modules') {continue}
                $queue.Push($entry.FullName)
                continue
            }
            # The bundled free pack uses Ogg Vorbis in the player. Keep the
            # source recordings on disk for authors. Custom packs are untouched.
            if ($entry.Extension -eq '.mp3' -and $entry.FullName.StartsWith(
                (Join-Path $first.FullName 'packs\free\audio\'),[StringComparison]::OrdinalIgnoreCase)) {
                if ($entry.Name -eq 'spiders_web.mp3' -or
                    (Test-Path -LiteralPath ([IO.Path]::ChangeExtension($entry.FullName,'.ogg')) -PathType Leaf)) {continue}
                throw "Review an unpaired MP3 in the free pack: $($entry.Name)"
            }
            $credits = $entry.Name -match '(?i)(licen[cs]e|credits|readme|notice|ofl|attribution|copyright).*\.(txt|md)$' -or
                ($entry.Directory.Name -eq 'licenses' -and $entry.Extension -in '.txt','.md')
            $definition = $entry.Name -match '^(pack|source|rift-source)\.json$'
            if ($entry.Extension -notin $art -and -not $credits -and -not $definition) {
                throw "Review this new asset format before publication: $($entry.FullName)"
            }
            $entry
        }
    }
}

function Copy-FallingHeadsAssets {
    param(
        [Parameter(Mandatory=$true)][string]$Source,
        [Parameter(Mandatory=$true)][string]$Destination
    )
    $origin = (Get-Item -LiteralPath $Source).FullName
    if (Test-Path -LiteralPath $Destination) {throw "Expected a new assets folder: $Destination"}
    $files = @(Get-FallingHeadsAssetFiles -Source $origin | Sort-Object FullName)
    if (-not $files.Count) {throw 'No game assets found.'}
    $copyRoot = [IO.Directory]::CreateDirectory($Destination).FullName
    foreach ($entry in $files) {
        $part = $entry.FullName.Substring($origin.Length+1)
        $target = [IO.Path]::Combine($copyRoot,$part)
        $null = [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target))
        [IO.File]::Copy($entry.FullName,$target,$false)
        $hash = (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash
        if ($hash -ne (Get-FileHash -LiteralPath $entry.FullName -Algorithm SHA256).Hash) {throw "Asset copy mismatch: $part"}
        [ordered]@{path=$part;sha256=$hash}
    }
}
