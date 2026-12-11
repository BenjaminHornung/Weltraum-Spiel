param(
    [Parameter(Mandatory = $true)]
    [string] $Command,

    [string[]] $Arguments = @(),

    [string] $LogPath = "",

    [string] $WorkingDirectory = "",

    [string] $LockPath = "E:\DEV\Weltraum-Spiel\.hestia-messfenster.lock",

    [ValidateRange(8, 300)]
    [int] $CooldownSeconds = 10
)

$ErrorActionPreference = "Stop"

$lockDir = Split-Path -Parent $LockPath
if (-not (Test-Path $lockDir)) {
    New-Item -ItemType Directory -Force -Path $lockDir | Out-Null
}

function Get-HostSnapshot {
    $scheme = (& powercfg /getactivescheme 2>$null) -join " "
    $battery = Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue | Select-Object -First 1 BatteryStatus, EstimatedChargeRemaining
    $cpuLoad = (Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Measure-Object -Property LoadPercentage -Average).Average
    $powerLine = if ($battery) { "BatteryStatus=$($battery.BatteryStatus) Charge=$($battery.EstimatedChargeRemaining)%" } else { "AC/Desktop (no battery)" }
    return [ordered]@{
        utc = (Get-Date).ToUniversalTime().ToString("o")
        power = $powerLine
        scheme = $scheme.Trim()
        cpuLoadPct = $cpuLoad
    }
}

$stream = $null
$waitedMs = 0
while ($null -eq $stream) {
    try {
        $stream = [System.IO.File]::Open(
            $LockPath,
            [System.IO.FileMode]::OpenOrCreate,
            [System.IO.FileAccess]::ReadWrite,
            [System.IO.FileShare]::None
        )
    }
    catch [System.IO.IOException] {
        Start-Sleep -Milliseconds 500
        $waitedMs += 500
    }
}

try {
    $before = Get-HostSnapshot
    $infoBytes = [System.Text.Encoding]::UTF8.GetBytes("pid=$PID utc=$($before.utc) cmd=$Command`n")
    $stream.SetLength(0)
    $stream.Write($infoBytes, 0, $infoBytes.Length)
    $stream.Flush()

    $header = @(
        "# Lock acquired: $LockPath (waited ${waitedMs} ms)"
        "# Host before: utc=$($before.utc) power='$($before.power)' scheme='$($before.scheme)' cpuLoadPct=$($before.cpuLoadPct)"
        "# Command: $Command $($Arguments -join ' ')"
    )

    if ($WorkingDirectory) {
        Push-Location $WorkingDirectory
    }
    $exitCode = 0
    $captured = $null
    try {
        $prevPref = $ErrorActionPreference
        $ErrorActionPreference = "Continue"
        $captured = & $Command @Arguments 2>&1
        $exitCode = $LASTEXITCODE
        $ErrorActionPreference = $prevPref
    }
    finally {
        if ($WorkingDirectory) {
            Pop-Location
        }
    }

    $after = Get-HostSnapshot
    $footer = "# Host after: utc=$($after.utc) cpuLoadPct=$($after.cpuLoadPct) exitCode=$exitCode"

    $allLines = @()
    $allLines += $header
    if ($null -ne $captured) {
        foreach ($item in $captured) {
            $allLines += "$item"
        }
    }
    $allLines += $footer

    if ($LogPath) {
        $logDir = Split-Path -Parent $LogPath
        if ($logDir -and -not (Test-Path $logDir)) {
            New-Item -ItemType Directory -Force -Path $logDir | Out-Null
        }
        [System.IO.File]::WriteAllLines($LogPath, $allLines, [System.Text.UTF8Encoding]::new($false))
    }
    $allLines | ForEach-Object { Write-Output $_ }
    exit $exitCode
}
finally {
    if ($null -ne $stream) {
        $stream.Dispose()
    }
    if ($CooldownSeconds -gt 0) {
        Start-Sleep -Seconds $CooldownSeconds
    }
}
