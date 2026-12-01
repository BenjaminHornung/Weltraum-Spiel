param(
    [Parameter(Mandatory)][int]$RunnerPid,
    [string]$MainsLock,
    [switch]$CheckIdleMcpBrowser,
    [switch]$Admission,
    [switch]$AllowBattery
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
            if (-not $AllowBattery) {
                $power = Read-Power
                if (-not $power.read -or $power.acLineStatus -ne 1) {
                    Write-Output 'OFF'
                    exit 1
                }
            }
            if (-not $announced) {
                if ($AllowBattery) { Write-Output 'LOCKED' } else { Write-Output 'AC' }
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
        elseif ($proc.Name -match '^playwright(\.exe)?$' -or
            ($proc.Name -match '^(node|cmd|pwsh|powershell)(\.exe)?$' -and
            $proc.CommandLine -match '(?:playwright(?:-core)?(?:[\\/]test)?[\\/]cli\.js|\bplaywright(?:\.cmd)?\s+test\b)')) { 'playwright' }
        elseif ($proc.Name -eq 'sprengplatz.exe' -or
            ($proc.Name -match '^(node|pwsh|powershell)(\.exe)?$' -and
            $proc.CommandLine -match '(?:[\\/](?:measure|benchmark|bench)[\w-]*\.(?:ps1|mjs|js|ts)|(?:engine-v2|renderer)[^"\r\n]*[\\/](?:run|perf)[\w-]*\.(?:mjs|js|ps1))')) { 'benchmark' }
        elseif ($proc.Name -match '^(msedge|node)(\.exe)?$') { 'other' }
        else { continue }
    [pscustomobject]@{ name = $proc.Name; pid = $proc.ProcessId; parent = $proc.ParentProcessId
        kind = $kind; own = $owned.Contains([int]$proc.ProcessId); created = $proc.CreationDate.ToUniversalTime().ToString("o") }
}

$logical = [Environment]::ProcessorCount
$cpu = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'").PercentProcessorTime
$background = @(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process |
    Where-Object { $_.Name -notin 'Idle','_Total' -and -not $owned.Contains([int]$_.IDProcess) })
$top = @($background | Sort-Object PercentProcessorTime -Descending | Select-Object -First 8 |
    ForEach-Object { @{ name = $_.Name; pid = $_.IDProcess; percent = $_.PercentProcessorTime / $logical } })

# Interactive browser sessions may stay open between tasks. Record their loads
# at every host sample, and continue to reject all benchmark processes.
$idleMcp = @()
$idleInteractive = @()
if ($CheckIdleMcpBrowser) {
    $servers = @($all | Where-Object { $_.Name -eq 'node.exe' -and $_.CommandLine -match '[@]playwright[\\/]mcp[\\/]cli\.js' })
    $serverIds = @($servers.ProcessId)
    $installedChrome = Join-Path $env:ProgramFiles 'Google/Chrome/Application/chrome.exe'
    $installedChrome = [IO.Path]::GetFullPath($installedChrome)
    $allowedFlags = @('--user-data-dir','--remote-debugging-address','--remote-debugging-port','--no-first-run','--no-default-browser-check','--new-window')
    foreach ($root in $all | Where-Object { $_.Name -eq 'chrome.exe' -and -not $owned.Contains([int]$_.ProcessId) -and
        $_.CommandLine -and $_.CommandLine -notmatch '--type=|enable-webgpu-developer-features|force-high-performance-gpu' }) {
        $isMcp = $serverIds -contains $root.ParentProcessId
        if (-not $isMcp) {
            # The desktop launcher exits after opening its dedicated window.
            # An active automation parent, extra launch flags or a missing GPU counter disqualifies it.
            if ($root.ExecutablePath -ne $installedChrome -or $root.ParentProcessId -in $all.ProcessId) { continue }
            $switches = @([regex]::Matches($root.CommandLine,'(?:^|\s)(--[\w-]+)') | ForEach-Object { $_.Groups[1].Value })
            if ('--new-window' -notin $switches -or @($switches | Where-Object { $_ -notin $allowedFlags }).Count) { continue }
        }
        $members = [System.Collections.Generic.HashSet[int]]::new()
        [void]$members.Add([int]$root.ProcessId)
        do {
            $previous = $members.Count
            foreach ($proc in $all) {
                if ($members.Contains([int]$proc.ParentProcessId)) { [void]$members.Add([int]$proc.ProcessId) }
            }
        } while ($previous -lt $members.Count)
        $cpuRows = @($background | Where-Object { $members.Contains([int]$_.IDProcess) })
        $engineRows = @(Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine | Where-Object {
            $_.Name -match '^pid_(\d+)_' -and $members.Contains([int]$Matches[1])
        })
        $cpuShare = ($cpuRows | Measure-Object PercentProcessorTime -Sum).Sum / $logical
        $gpuLoad = ($engineRows | Measure-Object UtilizationPercentage -Sum).Sum
        $idle = $cpuRows.Count -gt 0 -and $engineRows.Count -gt 0 -and $gpuLoad -eq 0 -and $cpuShare -le 0.25
        $load = @{ pid=$root.ProcessId; cpuPercent=$cpuShare; gpuPercentSummed=$gpuLoad; gpuCounters=$engineRows.Count; idle=$idle }
        if ($isMcp) { $idleMcp += $load } else { $idleInteractive += $load }
        if ($idle) {
            foreach ($row in $processes) {
                if ($row.kind -eq 'chrome' -and $members.Contains([int]$row.pid)) {
                    $row.kind = if ($isMcp) { 'idle-mcp-browser' } else { 'idle-interactive-browser' }
                }
            }
        }
    }
}

$gpuRows = @()
$displays = @()
if (-not $Admission) {
    $gpuRows = @(foreach ($proc in $all) {
        if ($owned.Contains([int]$proc.ProcessId) -and $proc.Name -eq 'chrome.exe' -and
            $proc.CommandLine -match '(?:^|\s)--type=gpu-process(?:\s|$)') {
            Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE 'pid_$($proc.ProcessId)_%'" |
                Select-Object Name,DedicatedUsage,SharedUsage
        }
    })
    $displays = @(Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,CurrentRefreshRate,
        CurrentHorizontalResolution,CurrentVerticalResolution)
}

$backgroundCpu = $null
if ($background.Count -and -not @($background | Where-Object { $null -eq $_.PercentProcessorTime }).Count) {
    $backgroundCpu = ($background | Measure-Object -Property PercentProcessorTime -Sum).Sum / $logical
}

@{
    utc = [DateTime]::UtcNow.ToString('o')
    power = Read-Power
    totalCpuPercent = $cpu
    logicalProcessors = $logical
    backgroundCpuPercent = $backgroundCpu
    topBackground = $top
    mcpBrowserLoad = $idleMcp
    interactiveBrowserLoad = $idleInteractive
    processes = @($processes)
    gpuRows = $gpuRows
    displays = $displays
} | ConvertTo-Json -Depth 5 -Compress
