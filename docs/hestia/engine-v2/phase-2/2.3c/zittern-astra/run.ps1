$ErrorActionPreference='Stop'
$lockPath='C:\IFI_SourceCode\Temp\Hestia\.hestia-engine-v2-2.1-measure.lock'
while ($true) {
    try { $lock=[IO.File]::Open($lockPath,'OpenOrCreate','ReadWrite','None'); break }
    catch [IO.IOException] { if (($_.Exception.HResult -band 65535) -notin 32,33) { throw }; Start-Sleep -Seconds 3 }
}
try {
    $env:PLAYWRIGHT_BROWSERS_PATH='C:\IFI_SourceCode\Utils\ms-playwright'
    & 'C:\IFI_SourceCode\Temp\Hestia\node22-toolchain\node-v22.23.5-win-x64\node.exe' (Join-Path $PSScriptRoot 'measure.cjs') @args
    exit $LASTEXITCODE
} finally { $lock.Dispose() }
