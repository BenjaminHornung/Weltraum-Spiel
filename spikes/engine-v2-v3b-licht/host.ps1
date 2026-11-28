param([int]$GpuPid, [int]$RunnerPid, [switch]$MonitorMains)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class V3bPower
{
    [StructLayout(LayoutKind.Sequential)]
    public struct Status
    {
        public byte ACLineStatus, BatteryFlag, BatteryLifePercent, SystemStatusFlag;
        public uint BatteryLifeTime, BatteryFullLifeTime;
    }
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool GetSystemPowerStatus(out Status status);
    [DllImport("powrprof.dll")]
    public static extern uint PowerGetEffectiveOverlayScheme(out Guid scheme);
}
'@
$power = [V3bPower+Status]::new()
if ($MonitorMains) {
    $ready = $false
    while ($true) {
        if (-not [V3bPower]::GetSystemPowerStatus([ref]$power) -or $power.ACLineStatus -ne 1) {
            Write-Output 'OFF'
            exit 1
        }
        if (-not $ready) {
            Write-Output 'AC'
            $ready = $true
        }
        Start-Sleep -Milliseconds 500
    }
}
$video = @(Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,CurrentRefreshRate,CurrentHorizontalResolution,CurrentVerticalResolution)
$top = @(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process |
    Where-Object Name -NotIn '_Total','Idle' |
    Sort-Object PercentProcessorTime -Descending |
    Select-Object -First 8 Name,IDProcess,PercentProcessorTime)
$powerRead = [V3bPower]::GetSystemPowerStatus([ref]$power)
$overlay = [Guid]::Empty
$overlayCode = [V3bPower]::PowerGetEffectiveOverlayScheme([ref]$overlay)
$scheme = (& "$env:SystemRoot/System32/powercfg.exe" /getactivescheme | Out-String).Trim()
$state = @{
    powerRead=$powerRead;acLineStatus=$power.ACLineStatus;batteryFlag=$power.BatteryFlag;batteryPercent=$power.BatteryLifePercent
    activeScheme=$scheme;overlayCode=$overlayCode;overlay=$overlay.ToString()
    video=$video;top=$top
}
if ($GpuPid) {
    $state.gpu = @(Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE 'pid_${GpuPid}_%'" |
        Select-Object Name,DedicatedUsage,SharedUsage,LocalUsage,NonLocalUsage,TotalCommitted)
    $state | ConvertTo-Json -Depth 5 -Compress
    exit
}
$processes = @(Get-CimInstance Win32_Process | Where-Object Name -Match '^(chrome|msedge|node|playwright|chromium|nvidia-smi)(\.exe)?$' |
    ForEach-Object {
        $kind = if ($_.ProcessId -eq $RunnerPid) { 'current-runner' }
            elseif ($_.Name -match '^(chrome|msedge|chromium)' -and $_.CommandLine -match 'playwright_chromiumdev_profile|engine-v2-v3|--remote-debugging-(?:pipe|port)') { 'playwright-browser' }
            elseif ($_.Name -match '^(node|playwright)' -and $_.CommandLine -match 'engine-v2-v3[^"]*?[\\/]run\.mjs|[\\/]run\.mjs\b|playwright[\\/]cli\.js"?\s+test\b|[\\/](?:benchmark|bench)[^\\/ ]*\.(?:mjs|js|ts)\b') { 'benchmark-runner' }
            else { 'other' }
        [pscustomobject]@{name=$_.Name;pid=$_.ProcessId;parent=$_.ParentProcessId;kind=$kind}
    })
$state.processes = $processes
$state | ConvertTo-Json -Depth 5 -Compress
