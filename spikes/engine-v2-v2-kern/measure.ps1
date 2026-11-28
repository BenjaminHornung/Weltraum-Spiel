param(
    [Parameter(Mandatory)]
    [ValidateSet('A', 'B')]
    [string]$Phase,
    [ValidateSet('all', 'native', 'browser')]
    [string]$Runtime = 'all',
    [ValidateSet('all', 'S', 'M', 'Pile')]
    [string]$Scene = 'all',
    [ValidateSet('all', 'Voxels', 'Compound')]
    [string]$Variant = 'all',
    [ValidateSet('Rubble', 'Legacy', 'LegacyCcd')]
    [string]$PileCase = 'Rubble',
    [ValidateRange(1, 5)]
    [int]$Repeats = 1,
    [switch]$Headed,
    [ValidateRange(1, 3600)]
    [int]$Steps = 180,
    [ValidatePattern('^target(?:-[a-zA-Z0-9-]+)?$')]
    [string]$TargetDirectory = 'target',
    [Parameter(Mandatory)]
    [ValidatePattern('^[a-zA-Z0-9-]+$')]
    [string]$Output
)

$ErrorActionPreference = 'Stop'
if ($Phase -eq 'A' -and $Steps -gt 600) { throw 'Phase A erlaubt höchstens 600 Schritte.' }
if ($Scene -ne 'Pile' -and $PileCase -ne 'Rubble') { throw 'Die Fallprobe erfordert -Scene Pile.' }
if ($Headed -and $Runtime -ne 'browser') { throw 'Headed erfordert -Runtime browser.' }
if ($Scene -ne 'Pile' -and $Steps -lt 62) { throw 'Der Lauf braucht Vorlauf, Änderung und Folgeschritt.' }
$node = 'C:/IFI_SourceCode/Temp/Hestia/node22-toolchain/node-v22.23.5-win-x64/node.exe'
$exe = Join-Path $PSScriptRoot "$TargetDirectory/release/hestia-v2-kern.exe"
$browserScript = Join-Path $PSScriptRoot 'browser.mjs'
$env:PLAYWRIGHT_BROWSERS_PATH = 'C:/IFI_SourceCode/Utils/ms-playwright'
if (!$env:WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH) {
    $env:WELTRAUM_PLAYWRIGHT_EXECUTABLE_PATH =
        "$env:PLAYWRIGHT_BROWSERS_PATH/chromium_headless_shell-1255/chrome-headless-shell-win64/chrome-headless-shell.exe"
}
$temporary = Join-Path $PSScriptRoot "$TargetDirectory/monitor"
$destination = Join-Path $PSScriptRoot "$Output.json"
if (Test-Path -LiteralPath $destination) { throw "Ausgabe existiert bereits: $destination" }
New-Item -ItemType Directory -Force -Path $temporary | Out-Null
$env:TEMP = $temporary
$env:TMP = $temporary

Add-Type -AssemblyName System.Windows.Forms
Add-Type @'
using System.Runtime.InteropServices;
public static class HestiaHostTimes {
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool GetSystemTimes(out long idle, out long kernel, out long user);
}
'@

function Read-Power {
    $power = [System.Windows.Forms.SystemInformation]::PowerStatus
    return @{ line = [string]$power.PowerLineStatus; batteryFraction = $power.BatteryLifePercent }
}

function Read-Processes {
    return @(Get-CimInstance Win32_Process -Filter "Name='node.exe' OR Name='chrome.exe' OR Name='chrome-headless-shell.exe' OR Name='hestia-v2-kern.exe'")
}

function Find-OtherSpike {
    param($Processes)
    return @($Processes | Where-Object {
        $_.Name -eq 'hestia-v2-kern.exe' -or (
            ($_.CommandLine -and $_.CommandLine -match '(?i)(?:^|[\s"''\\/])spikes[\\/]|engine-v2-v\d') -or
            ($_.ExecutablePath -and $_.ExecutablePath -match '(?i)[\\/]spikes[\\/]')
        )
    } | Select-Object ProcessId, Name)
}

function Read-HostState {
    param([int]$RunProcessId = 0, [switch]$Browser)
    [long]$idle = 0
    [long]$kernel = 0
    [long]$user = 0
    if (![HestiaHostTimes]::GetSystemTimes([ref]$idle, [ref]$kernel, [ref]$user)) { throw 'GetSystemTimes fehlgeschlagen.' }
    $stats = @{}
    foreach ($process in Get-Process) {
        try {
            $stats[$process.Id] = @{ seconds = $process.TotalProcessorTime.TotalSeconds
                name = $process.ProcessName; workingSetBytes = $process.WorkingSet64 }
        } catch { continue }
    }
    $browserProcesses = @()
    if ($Browser) {
        $processes = Read-Processes
        $owned = [System.Collections.Generic.HashSet[int]]::new()
        $owned.Add($RunProcessId) | Out-Null
        do {
            $before = $owned.Count
            foreach ($process in $processes) {
                if ($owned.Contains($process.ParentProcessId)) { $owned.Add($process.ProcessId) | Out-Null }
            }
        } while ($owned.Count -gt $before)
        $browserProcesses = @($processes | Where-Object {
            $_.Name -like 'chrome*' -and $owned.Contains($_.ProcessId) -and $stats.ContainsKey([int]$_.ProcessId)
        } | ForEach-Object {
            @{ id = $_.ProcessId; name = $_.Name; workingSetBytes = $stats[[int]$_.ProcessId].workingSetBytes }
        })
    }
    return @{ time = [DateTimeOffset]::UtcNow; idle = $idle; total = $kernel + $user; processes = $stats
        runWorkingSetBytes = if ($stats.ContainsKey($RunProcessId)) { $stats[$RunProcessId].workingSetBytes }
        browserProcesses = $browserProcesses }
}

function Get-HostInterval {
    param($Before, $After, $Position)
    $total = $After.total - $Before.total
    $cpu = foreach ($entry in $After.processes.GetEnumerator()) {
        if (!$Before.processes.ContainsKey($entry.Key)) { continue }
        $original = $Before.processes[$entry.Key]
        $cpuSeconds = $entry.Value.seconds - $original.seconds
        if ($cpuSeconds -gt 0 -and $entry.Value.name -eq $original.name) {
            @{ id = $entry.Key; name = $entry.Value.name; cpuSeconds = $cpuSeconds }
        }
    }
    return @{ position = $Position; from = $Before.time.ToString('o'); to = $After.time.ToString('o')
        cpuPercent = if ($total -gt 0) { 100.0 * (1.0 - ($After.idle - $Before.idle) / $total) }
        topCpu = @($cpu | Sort-Object { $_.cpuSeconds } -Descending | Select-Object -First 6)
        runWorkingSetBytes = $After.runWorkingSetBytes; browserProcesses = $After.browserProcesses }
}

function Get-Budget {
    param($Times)
    $values = @($Times | ForEach-Object { [double]$_.totalMs })
    if (!$values.Count) { return $null }
    $sorted = @($values | Sort-Object)
    $outsideBudget = @($values | Where-Object { $_ -gt 16.7 }).Count
    $worst = $null
    if ($values.Count -ge 60) {
        $sum = 0.0
        $over = 0
        for ($index = 0; $index -lt $values.Count; $index++) {
            $sum += $values[$index]
            if ($values[$index] -gt 16.7) { $over++ }
            if ($index -ge 60) {
                $sum -= $values[$index - 60]
                if ($values[$index - 60] -gt 16.7) { $over-- }
            }
            $mean = $sum / 60.0
            if ($index -ge 59 -and ($null -eq $worst -or $mean -gt $worst.meanMs)) {
                $worst = @{ firstStep = $index - 59; lastStep = $index; meanMs = $mean; stepsOver16_7Ms = $over }
            }
        }
    }
    return @{ worstRolling60 = $worst; allStepsOver16_7Ms = $outsideBudget; maxMs = $sorted[-1]
        p50Ms = $sorted[[int][Math]::Ceiling($sorted.Count * 0.50) - 1]
        p95Ms = $sorted[[int][Math]::Ceiling($sorted.Count * 0.95) - 1] }
}

$scenes = @('S', 'M', 'Pile')
$variants = @('Voxels', 'Compound')
$pileCases = @('Rubble', 'Legacy', 'LegacyCcd')
$cases = @(foreach ($runtimeName in @('native', 'browser')) {
    if ($Runtime -ne 'all' -and $Runtime -ne $runtimeName) { continue }
    foreach ($sceneName in $scenes) {
        if ($Scene -ne 'all' -and $Scene -ne $sceneName) { continue }
        foreach ($variantName in $variants) {
            if ($Variant -ne 'all' -and $Variant -ne $variantName) { continue }
            [pscustomobject]@{ runtime = $runtimeName; scene = $sceneName; variant = $variantName }
        }
    }
})
$runs = [System.Collections.Generic.List[object]]::new()
$report = [ordered]@{
    phase = $Phase; startedAt = [DateTimeOffset]::UtcNow.ToString('o'); steps = $Steps; pileCase = $PileCase
    repeats = $Repeats; headed = [bool]$Headed
    commit = (& git rev-parse HEAD)
    cpu = @(Get-CimInstance Win32_Processor | Select-Object Name, NumberOfCores, NumberOfLogicalProcessors)
    nativeSha256 = if (Test-Path -LiteralPath $exe) { (Get-FileHash -LiteralPath $exe).Hash.ToLowerInvariant() }
    runs = $runs
}

function Save-Report {
    $report | ConvertTo-Json -Depth 32 -Compress | Set-Content -LiteralPath $destination -Encoding utf8
}

# This file remains present. FileShare.None holds the lock for this invocation.
$lock = [IO.File]::Open((Join-Path $PSScriptRoot 'target-measure.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
$failed = $false
try {
    for ($round = 0; $round -lt $Repeats; $round++) {
        for ($position = 0; $position -lt $cases.Count; $position++) {
                # Five is coprime to the supported case counts (1, 2, 3, 4, 6, 12).
                $selected = $cases[(5 * $position + $round) % $cases.Count]
                $runtimeName = $selected.runtime
                $sceneName = $selected.scene
                $variantName = $selected.variant
                $case = "$runtimeName-$sceneName-$variantName"
                $stdout = Join-Path $temporary "$Output-$case-$($round + 1).stdout.json"
                $stderr = Join-Path $temporary "$Output-$case-$($round + 1).stderr.txt"
                $intervals = [System.Collections.Generic.List[object]]::new()
                $entry = [ordered]@{ runtime = $runtimeName; scene = $sceneName; variant = $variantName
                    repeat = $round + 1; host = $intervals }
                $runs.Add($entry)
                $entry.powerBefore = Read-Power
                $baseline = Read-HostState
                Start-Sleep -Milliseconds 350
                $before = Read-HostState
                $intervals.Add((Get-HostInterval $baseline $before 'before'))
                $other = Find-OtherSpike (Read-Processes)
                if ($other.Count) {
                    $entry.blockedBy = $other
                    throw 'Ein anderer Spike-Prozess läuft. Messlauf übersprungen.'
                }
                $entry.processGuard = 'no competing spike process'
                $stepLimit = if ($Phase -eq 'A') { $Steps } elseif ($sceneName -eq 'Pile') { 1800 } else { 3600 }
                $arguments = @($scenes.IndexOf($sceneName), $variants.IndexOf($variantName), $stepLimit, $Phase, $pileCases.IndexOf($PileCase))
                $browser = $runtimeName -eq 'browser'
                if ($browser) {
                    $program = $node
                    $browserMode = if ($Headed) { 'headed' } else { 'headless' }
                    $arguments = @("`"$browserScript`"") + $arguments + $TargetDirectory + $browserMode
                } else {
                    $program = $exe
                    $arguments = @('simulate') + $arguments
                }
                $task = Start-Process -FilePath $program -ArgumentList $arguments -WorkingDirectory (Get-Location).Path `
                    -WindowStyle Hidden -RedirectStandardOutput $stdout -RedirectStandardError $stderr -PassThru
                $previous = $before
                while (!$task.WaitForExit(400)) {
                    $current = Read-HostState -RunProcessId $task.Id -Browser:$browser
                    $intervals.Add((Get-HostInterval $previous $current 'during'))
                    $previous = $current
                }
                $entry.exitCode = $task.ExitCode
                $after = Read-HostState
                $intervals.Add((Get-HostInterval $previous $after 'during-tail'))
                Start-Sleep -Milliseconds 350
                $intervals.Add((Get-HostInterval $after (Read-HostState) 'after'))
                $entry.powerAfter = Read-Power
                $entry.stderr = Get-Content -LiteralPath $stderr -Raw
                if ($task.ExitCode -eq 0) {
                    $entry.result = Get-Content -LiteralPath $stdout -Raw | ConvertFrom-Json -Depth 32
                    $entry.budget = Get-Budget $entry.result.stepTimes
                } else {
                    $failed = $true
                    $entry.stdout = Get-Content -LiteralPath $stdout -Raw
                }
                Save-Report
                Write-Output "Wdh=$($round + 1) $case exit=$($task.ExitCode) steps=$($entry.result.stepTimes.Count) maxMs=$($entry.budget.maxMs)"
        }
    }
} catch {
    $report.error = $_.Exception.Message
    $failed = $true
} finally {
    $lock.Dispose()
    Save-Report
}
if ($failed) { exit 1 }
