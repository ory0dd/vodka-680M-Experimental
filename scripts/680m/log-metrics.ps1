#requires -Version 5.1
<#
.SYNOPSIS
Samples GPU memory (dedicated/shared), GPU load, CPU, RAM and commit once per second to a CSV
while a test runs. Read-only: uses Windows performance counters only.
Frametime/FPS is NOT measured here: capture it with PresentMon (see docs/680m/baseline-protocol.md).
Temperature, clocks and power are NOT available from these counters: log them with HWiNFO.
.PARAMETER Label   Name of the run, e.g. baseline-run1.
.PARAMETER Seconds Duration of the capture.
.PARAMETER Process Process name to track (no .exe).
.EXAMPLE
.\scripts\680m\log-metrics.ps1 -Label baseline-run1 -Seconds 180
#>
param(
    [Parameter(Mandatory)][string]$Label,
    [int]$Seconds = 180,
    [string]$Process = 'vodka',
    [string]$OutDir = $PWD
)

$csv = Join-Path $OutDir "$Label-metrics.csv"
'time,gpu_dedicated_mb,gpu_shared_mb,gpu_3d_pct,cpu_pct,cpu_perf_pct,ram_avail_mb,commit_mb,proc_ws_mb,proc_private_mb' |
    Set-Content $csv

function Sum-Counter($path) {
    try {
        $s = (Get-Counter $path -ErrorAction Stop).CounterSamples
        ($s | Measure-Object CookedValue -Sum).Sum
    } catch { $null }
}

for ($i = 0; $i -lt $Seconds; $i++) {
    $t0 = Get-Date
    $ded  = Sum-Counter '\GPU Adapter Memory(*)\Dedicated Usage'
    $shr  = Sum-Counter '\GPU Adapter Memory(*)\Shared Usage'
    $g3d  = try { ((Get-Counter '\GPU Engine(*engtype_3D)\Utilization Percentage' -ErrorAction Stop).CounterSamples |
                   Measure-Object CookedValue -Sum).Sum } catch { $null }
    $cpu  = Sum-Counter '\Processor Information(_Total)\% Processor Utility'
    $perf = Sum-Counter '\Processor Information(_Total)\% Processor Performance'
    $ram  = Sum-Counter '\Memory\Available MBytes'
    $com  = Sum-Counter '\Memory\Committed Bytes'
    $p = Get-Process -Name $Process -ErrorAction SilentlyContinue | Select-Object -First 1
    $row = @(
        (Get-Date -Format 'HH:mm:ss'),
        $(if ($null -ne $ded) { [math]::Round($ded / 1MB) }),
        $(if ($null -ne $shr) { [math]::Round($shr / 1MB) }),
        $(if ($null -ne $g3d) { [math]::Round($g3d, 1) }),
        $(if ($null -ne $cpu) { [math]::Round($cpu, 1) }),
        $(if ($null -ne $perf) { [math]::Round($perf, 1) }),
        $ram,
        $(if ($null -ne $com) { [math]::Round($com / 1MB) }),
        $(if ($p) { [math]::Round($p.WorkingSet64 / 1MB) }),
        $(if ($p) { [math]::Round($p.PrivateMemorySize64 / 1MB) })
    ) -join ','
    Add-Content $csv $row
    $wait = 1000 - ((Get-Date) - $t0).TotalMilliseconds
    if ($wait -gt 0) { Start-Sleep -Milliseconds $wait }
}
Write-Host "Saved $csv"
