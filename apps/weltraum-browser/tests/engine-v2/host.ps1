param(
    [Parameter(Mandatory)][int]$RunnerPid,
    [string]$MainsLock
)
$ErrorActionPreference = 'Stop'

# The Windows API also distinguishes unknown power status from mains.
Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public static class HestiaPower {
    [StructLayout(LayoutKind.Sequential)]
    public struct Status {
        public byte ACLineStatus, BatteryFlag, BatteryLifePercent, SystemStatusFlag;
        public uint BatteryLifeTime, BatteryFullLifeTime;
    }
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool GetSystemPowerStatus(out Status status);
}
'@

function Read-Power {
    $power = [HestiaPower+Status]::new()
    $ok = [HestiaPower]::GetSystemPowerStatus([ref]$power)
    return @{ read = $ok; acLineStatus = $power.ACLineStatus; batteryPercent = $power.BatteryLifePercent }
}

if ($MainsLock) {
    $lock = [IO.File]::Open($MainsLock, 'OpenOrCreate', 'ReadWrite', 'None')
    try {
        $announced = $false
        while (Get-Process -Id $RunnerPid -ErrorAction SilentlyContinue) {
            $power = Read-Power
            if (-not $power.read -or $power.acLineStatus -ne 1) {
                Write-Output 'OFF'
                exit 1
            }
            if (-not $announced) {
                Write-Output 'AC'
                $announced = $true
            }
            Start-Sleep -Milliseconds 500
        }
    }
    finally { $lock.Dispose() }
    exit
}

$all = @(Get-CimInstance Win32_Process)
$owned = [System.Collections.Generic.HashSet[int]]::new()
$owned.Add($RunnerPid) | Out-Null
do {
    $count = $owned.Count
    foreach ($proc in $all) {
        if ($owned.Contains([int]$proc.ParentProcessId)) { $owned.Add([int]$proc.ProcessId) | Out-Null }
    }
} while ($count -lt $owned.Count)

$processes = foreach ($proc in $all) {
    $kind = if ($proc.Name -match '^(chrome|chrome-headless-shell|chromium)(\.exe)?$') { 'chrome' }
        elseif ($proc.Name -eq 'sprengplatz.exe' -or
            ($proc.Name -match '^(node|playwright|pwsh|powershell)(\.exe)?$' -and
            $proc.CommandLine -match '(?:playwright(?:(?:[\\/]test)?[\\/]cli\.js|(?:\.cmd)?\s+test)|[\\/](?:measure|benchmark|bench)[\w-]*\.(?:ps1|mjs|js|ts)|(?:engine-v2|renderer)[^"\r\n]*[\\/](?:run|perf)[\w-]*\.(?:mjs|js|ps1))')) { 'benchmark' }
        elseif ($proc.Name -match '^(msedge|node|playwright)(\.exe)?$') { 'other' }
        else { continue }
    [pscustomobject]@{ name = $proc.Name; pid = $proc.ProcessId; parent = $proc.ParentProcessId
        kind = $kind; own = $owned.Contains([int]$proc.ProcessId) }
}

$logical = [Environment]::ProcessorCount
$cpu = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'").PercentProcessorTime
$background = @(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process |
    Where-Object { $_.Name -notin 'Idle','_Total' -and -not $owned.Contains([int]$_.IDProcess) })
$top = @($background | Sort-Object PercentProcessorTime -Descending | Select-Object -First 8 |
    ForEach-Object { @{ name = $_.Name; pid = $_.IDProcess; percent = $_.PercentProcessorTime / $logical } })

$gpuRows = foreach ($proc in $all) {
    if ($owned.Contains([int]$proc.ProcessId) -and $proc.Name -eq 'chrome.exe' -and
        $proc.CommandLine -match '(?:^|\s)--type=gpu-process(?:\s|$)') {
        Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE 'pid_$($proc.ProcessId)_%'" |
            Select-Object Name,DedicatedUsage,SharedUsage
    }
}

@{
    utc = [DateTime]::UtcNow.ToString('o')
    power = Read-Power
    totalCpuPercent = $cpu
    logicalProcessors = $logical
    backgroundCpuPercent = ($background | Measure-Object -Property PercentProcessorTime -Sum).Sum / $logical
    topBackground = $top
    processes = @($processes)
    gpuRows = @($gpuRows)
    displays = @(Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,CurrentRefreshRate,
        CurrentHorizontalResolution,CurrentVerticalResolution)
} | ConvertTo-Json -Depth 5 -Compress
