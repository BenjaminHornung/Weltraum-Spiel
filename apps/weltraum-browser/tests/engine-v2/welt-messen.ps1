param([Parameter(Mandatory)][string]$LockPath,
      [Parameter(Mandatory)][string]$Script,
      [Parameter(ValueFromRemainingArguments)][string[]]$Arguments)
$ErrorActionPreference = 'Stop'
$lock = $null
while ($null -eq $lock) {
    try { $lock = [IO.File]::Open($LockPath,'OpenOrCreate','ReadWrite','None') }
    catch [IO.IOException] {
        if (($_.Exception.HResult -band 65535) -ne 32) { throw }
        Start-Sleep -Seconds 2
    }
}
try {
    Add-Type -AssemblyName System.Windows.Forms
    $power = [Windows.Forms.SystemInformation]::PowerStatus.PowerLineStatus
    if ($power -ne 'Online') { throw "Netzbetrieb fehlt ($power)" }
    $load = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'").PercentProcessorTime
    $env:HESTIA_WELT_HOST = @{power="$power"; cpuBeforePercent=$load; remote=[Windows.Forms.SystemInformation]::TerminalServerSession;
        screens=@(Get-CimInstance Win32_VideoController | Select-Object Name,CurrentRefreshRate,CurrentHorizontalResolution,CurrentVerticalResolution)} | ConvertTo-Json -Compress
    & node $Script @Arguments
    if ($LASTEXITCODE) { throw "Lauf fehlgeschlagen ($LASTEXITCODE)" }
} finally {
    $lock.Dispose()
}
