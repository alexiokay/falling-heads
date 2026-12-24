# One local reading only. No administrator access, persistence or process control.
[CmdletBinding()]
param([switch]$Json,[switch]$MemoryOnly,[switch]$Devices)

$ErrorActionPreference='Stop'
function Get-LoadMemory {
    $counter=Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory -OperationTimeoutSec 6
    $os=Get-CimInstance Win32_OperatingSystem -Property TotalVisibleMemorySize -OperationTimeoutSec 6
    if (!$counter.CommitLimit -or !$os.TotalVisibleMemorySize) {throw 'The Windows memory counters are unavailable.'}
    [pscustomobject][ordered]@{
        AvailableRAMGiB=[math]::Round($counter.AvailableMBytes/1024,2)
        TotalRAMGiB=[math]::Round($os.TotalVisibleMemorySize/1MB,2)
        CommitUsedGiB=[math]::Round($counter.CommittedBytes/1GB,2)
        CommitLimitGiB=[math]::Round($counter.CommitLimit/1GB,2)
        CommitLeftGiB=[math]::Round(($counter.CommitLimit-$counter.CommittedBytes)/1GB,2)
    }
}
function Get-DeviceLoadSample {
    # Optional counters can be absent on Windows. Do not query serial
    # numbers or rely on executable names found on the current PATH.
    $files=@()
    $disks=@()
    $graphics=@()
    $engines=@()
    try {
        $files=@(Get-CimInstance Win32_PageFileUsage -Property CurrentUsage,AllocatedBaseSize,PeakUsage -OperationTimeoutSec 5 |
          ForEach-Object { [pscustomobject][ordered]@{
              UsedMB=[int64]$_.CurrentUsage
              AllocatedMB=[int64]$_.AllocatedBaseSize
              PeakMB=[int64]$_.PeakUsage
          } })
    } catch { $files=@() }
    try {
        $disks=@(Get-CimInstance Win32_PerfFormattedData_PerfDisk_PhysicalDisk -Filter "Name <> '_Total'" -OperationTimeoutSec 5 |
          ForEach-Object {
            if ($_.Name -match '^(\d+)(?:\s|$)') {
                [pscustomobject][ordered]@{
                    Disk=[int]$Matches[1]
                    Busy=[math]::Max(0,[math]::Min(100,100-[int]$_.PercentIdleTime))
                    Queue=[int64]$_.CurrentDiskQueueLength
                    MiBps=[math]::Round($_.DiskBytesPersec/1MB,1)
                }
            }
          } | Sort-Object Disk)
    } catch { $disks=@() }
    try {
        $smi=Join-Path ([Environment]::SystemDirectory) 'nvidia-smi.exe'
        if (Test-Path -LiteralPath $smi -PathType Leaf) {
            $values=& $smi '--query-gpu=index,utilization.gpu,memory.used,memory.total' '--format=csv,noheader,nounits' 2>$null
            if ($LASTEXITCODE -eq 0) {
                foreach($line in $values) {
                    if ($line -match '^\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+)\s*$') {
                        $graphics+=[pscustomobject][ordered]@{
                            GPU=[int]$Matches[1]
                            Busy=[int]$Matches[2]
                            VRAMUsedMiB=[int]$Matches[3]
                            VRAMMiB=[int]$Matches[4]
                        }
                    }
                }
            }
        }
    } catch { $graphics=@() }
    try {
        # Windows reports each engine separately. Keep the highest number
        # per process, as in Task Manager. No PID or title in the report.
        $at=Get-Date
        $counters=Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine -Filter 'UtilizationPercentage > 0' -Property Name,UtilizationPercentage -OperationTimeoutSec 6
        $seen=@{}
        foreach ($counter in ($counters | Sort-Object UtilizationPercentage -Descending)) {
            if ($counter.Name -notmatch '^pid_(\d+)_luid_.*_phys_\d+_eng_\d+_engtype_([a-zA-Z0-9_]+)$') {continue}
            $number=[int]$Matches[1]
            $kind=$Matches[2]
            if ($seen[$number]) {continue}
            $seen[$number]=$true
            try {
                $app=Get-Process -Id $number -ErrorAction Stop
                if (!$app.StartTime -or $app.StartTime -gt $at) {continue}
                $engines+=[pscustomobject][ordered]@{
                    App=$app.ProcessName
                    Engine=$kind
                    Busy=[int]$counter.UtilizationPercentage
                }
            } catch { continue }
            if ($engines.Count -ge 5) {break}
        }
    } catch { $engines=@() }
    [pscustomobject][ordered]@{PageFiles=$files;Disks=$disks;Nvidia=$graphics;Engines=$engines}
}
function Get-LoadGroup([string]$name,[string]$line) {
    switch -Regex ($name) {
        '^falling[-_]?heads$' {return 'Falling Heads'}
        '^(rustc|cargo|rust-lld|rust-analyzer|link)$' {return "$name (all projects)"}
        '^(node|python|pythonw|pwsh|powershell|uv|npm)$' {
            if ($line -match '[\\/](?:Fresh-and-Tidy[\\/]|cleaning-company[\\/]directory[\\/]|partners[.]freshandtidy[.]nl[\\/]layers[\\/]directory[\\/])|cleaning_backend\.(?:showcase|directory)_wsgi:application|test_release\.py\s+--browser') {return 'Fresh & Tidy'}
            if ($line -match '[\\/]falling-heads[\\/]') {return 'Falling Heads tools'}
            if ($line -match '[\\/]mcp-proxy[\\/]') {return 'MCP proxy'}
            if ($line -match '[\\/](?:nuxt|nuxi)[\\/]|nuxi\.mjs|nuxt\.mjs') {return 'Nuxt (all projects)'}
            if ($line -match '[\\/]playwright[\\/]') {return 'Playwright (all projects)'}
        }
        '^chrome[-_]headless[-_]shell$' {return 'Headless Chrome (all)'}
        '^vmmemWSL$' {return 'WSL incl. Docker'}
    }
    return $name
}
function Get-LoadSample {
    # Never export paths, arguments, window titles, URLs or user identities.
    $labels=@{}
    $names=@('node','python','pythonw','pwsh','powershell','uv','npm')
    $filter=($names | ForEach-Object {"Name='"+$_+".exe'"}) -join ' OR '
    $programs=Get-CimInstance Win32_Process -Property Name,ProcessId,CommandLine,CreationDate -Filter $filter -OperationTimeoutSec 6 -ErrorAction SilentlyContinue
    foreach($app in $programs) {
        $labels[[int]$app.ProcessId]=@((Get-LoadGroup ($app.Name -replace '\.exe$','') $app.CommandLine),$app.CreationDate)
    }
    $programs=$null
    # Link only currently living parents. A PID reused after the render
    # started must not change its attribution. Never read which file is open.
    $ancestry=@{}
    $tree=Get-CimInstance Win32_Process -Property Name,ProcessId,CreationDate,ParentProcessId -Filter "Name='blender.exe' OR Name='pwsh.exe' OR Name='powershell.exe' OR Name='codex.exe' OR Name='cmd.exe'" -OperationTimeoutSec 6 -ErrorAction SilentlyContinue
    foreach($part in $tree) { $ancestry[$part.ProcessId]=$part }
    foreach($render in $tree) {
        if ($render.Name -ne 'blender.exe') {continue}
        $child=$render
        for($step=0;$step -lt 4;$step++) {
            $parent=$ancestry[$child.ParentProcessId]
            if (!$parent -or $parent.CreationDate -gt $child.CreationDate) {break}
            if ($parent.Name -eq 'codex.exe') {
                $labels[[int]$render.ProcessId]=@('Blender via Codex (all)',$render.CreationDate)
                break
            }
            $child=$parent
        }
    }
    $before=@{}
    $clock=[Diagnostics.Stopwatch]::StartNew()
    foreach($app in Get-Process) {
        try {
            if($app.Id -gt 0 -and $null -ne $app.CPU) {
                $before[$app.Id]=@($app.CPU,$clock.Elapsed.TotalSeconds,$app.StartTime)
            }
        } catch { continue }
    }
    Start-Sleep -Milliseconds 1800
    $cores=[Environment]::ProcessorCount
    $totals=@{}
    foreach($app in Get-Process) {
        try {
            if(!$app.Id) {continue}
            $prev=$before[$app.Id]
            $cpu=0.0
            $seconds=$app.CPU
            $started=$app.StartTime
            if ($prev -and $started -eq $prev[2] -and $null -ne $seconds) {
                $interval=$clock.Elapsed.TotalSeconds-$prev[1]
                $cpu=[math]::Max(0.0,($seconds-$prev[0])*100.0/$interval/$cores)
            }
            $author=$labels[$app.Id]
            if ($author -and $started -and $author[1] -and [math]::Abs(($started-$author[1]).TotalSeconds) -lt 0.02) {
                $group=$author[0]
            } else { $group=Get-LoadGroup $app.ProcessName '' }
            $bytes=$app.PrivateMemorySize64
            if (!$totals.ContainsKey($group)) {
                $totals[$group]=[pscustomobject]@{App=$group;Count=0;CPU=0.0;PrivateGiB=0.0}
            }
            $row=$totals[$group]
            $row.Count++
            $row.CPU+=$cpu
            $row.PrivateGiB+=$bytes/1GB
        } catch {continue}
    }
    $busy=($totals.Values | Measure-Object CPU -Sum).Sum
    foreach($row in $totals.Values) {
        $row.CPU=[math]::Round($row.CPU,1)
        $row.PrivateGiB=[math]::Round($row.PrivateGiB,2)
    }
    [pscustomobject][ordered]@{
        Cores=$cores
        SampledCPU=[math]::Round($busy,1)
        ByCPU=@($totals.Values | Where-Object CPU -gt 0 | Sort-Object CPU -Descending | Select-Object -First 6)
        ByPrivate=@($totals.Values | Sort-Object PrivateGiB -Descending | Select-Object -First 8)
        ProjectGroups=@($totals.Values | Where-Object App -Match '^(Falling Heads|Fresh & Tidy|rustc |cargo |rust-lld |Blender via Codex)' | Sort-Object App)
    }
}
if (!$MemoryOnly) {
    if (!$Json) { Write-Output 'Sampling Windows once. This can take a few seconds...' }
    $sample=Get-LoadSample
    if ($Devices) { $usage=Get-DeviceLoadSample }
}
$memory=Get-LoadMemory
if ($Json) {
    if ($MemoryOnly) {$memory | ConvertTo-Json -Compress}
    else {
        $report=[ordered]@{Memory=$memory;Processes=$sample}
        if ($Devices) {$report['Devices']=$usage}
        $report | ConvertTo-Json -Compress -Depth 5
    }
    return
}
Write-Output ("RAM available   {0} of {1} GiB" -f $memory.AvailableRAMGiB,$memory.TotalRAMGiB)
Write-Output ("Commit used     {0} of {1} GiB    |    {2} GiB left" -f $memory.CommitUsedGiB,$memory.CommitLimitGiB,$memory.CommitLeftGiB)
Write-Output 'Windows may refuse new allocations near the commit limit even with RAM free.'
if($MemoryOnly) {return}
Write-Output ("Sampled CPU     {0}% across {1} logical processors" -f $sample.SampledCPU,$sample.Cores)
if ($Devices) {
    foreach($page in $usage.PageFiles) {
        Write-Output ("Page file       {0} of {1} MB in use, peak {2} MB" -f $page.UsedMB,$page.AllocatedMB,$page.PeakMB)
    }
    foreach($card in $usage.Nvidia) {
        Write-Output ("NVIDIA GPU {0}    {1}% busy    |    VRAM {2} of {3} MiB" -f $card.GPU,$card.Busy,$card.VRAMUsedMiB,$card.VRAMMiB)
    }
    if ($usage.Disks.Count) {
        $disk=$usage.Disks | Sort-Object Busy,MiBps -Descending | Select-Object -First 1
        Write-Output ("Busiest disk    #{0}    {1}% busy    |    {2} MiB/s    |    queue {3}" -f $disk.Disk,$disk.Busy,$disk.MiBps,$disk.Queue)
    }
    Write-Output 'These device values cover all applications. Unavailable readings are omitted.'
}
Write-Output 'Short sample. CPU is a percentage of the whole computer.'
Write-Output 'Private GiB is allocated private memory. Some of it may be off RAM.'
Write-Output 'Names with "all" include unrelated work. Protected processes may be missing.'
Write-Output ''
if ($sample.ProjectGroups.Count) {
    Write-Output 'Recognized projects, build tools and renders'
    $sample.ProjectGroups | Format-Table -AutoSize
} else { Write-Output 'No project or Rust build processes recognized in this sample.' }
if ($Devices -and $usage.Engines.Count) {
    Write-Output 'GPU by process. Busiest engine in percent. Do not add across rows.'
    $usage.Engines | Format-Table -AutoSize
}
if ($sample.ByCPU.Count) {
    Write-Output 'Highest CPU use'
    $sample.ByCPU | Format-Table -AutoSize
}
Write-Output 'Most private memory'
$sample.ByPrivate | Format-Table -AutoSize
