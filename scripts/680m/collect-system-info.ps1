#requires -Version 5.1
<#
.SYNOPSIS
Read-only snapshot of the machine for the 680M baseline. Changes nothing, needs no admin.
.EXAMPLE
.\scripts\680m\collect-system-info.ps1 -Out D:\vodka-tests\system-info.txt
#>
param([string]$Out = (Join-Path $PWD 'system-info.txt'))

$ErrorActionPreference = 'Continue'
$os   = Get-CimInstance Win32_OperatingSystem
$cpu  = Get-CimInstance Win32_Processor | Select-Object -First 1
$cs   = Get-CimInstance Win32_ComputerSystem
$gpus = Get-CimInstance Win32_VideoController
$pf   = Get-CimInstance Win32_PageFileUsage
$plan = (powercfg /getactivescheme) 2>&1

$lines = @()
$lines += "Captured: $(Get-Date -Format s)"
$lines += "OS: $($os.Caption) $($os.Version) build $($os.BuildNumber)"
$lines += "Machine: $($cs.Manufacturer) $($cs.Model)"
$lines += "CPU: $($cpu.Name) ($($cpu.NumberOfCores)C/$($cpu.NumberOfLogicalProcessors)T), max $($cpu.MaxClockSpeed) MHz"
$lines += ("RAM total: {0:N1} GB" -f ($cs.TotalPhysicalMemory / 1GB))
foreach ($g in $gpus) {
    # AdapterRAM is a 32-bit field and is unreliable above 4 GB; it is NOT proof of dedicated VRAM.
    $lines += "GPU: $($g.Name) | driver $($g.DriverVersion) ($($g.DriverDate)) | AdapterRAM(unreliable) $([math]::Round($g.AdapterRAM/1MB)) MB"
}
foreach ($p in $pf) { $lines += "Pagefile: $($p.Name) allocated $($p.AllocatedBaseSize) MB, peak $($p.PeakUsage) MB" }
$lines += "Power plan: $plan"
$hags = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers' -Name HwSchMode -ErrorAction SilentlyContinue
$lines += "HAGS (HwSchMode 2=on, 1=off): $($hags.HwSchMode)"
$lines += "Reminder: also note BIOS 'UMA Frame Buffer Size' by looking only, without changing it."

$lines | Tee-Object -FilePath $Out
Write-Host "Saved to $Out"
