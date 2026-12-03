param(
    [Parameter(Mandatory)] [string] $Repo,
    [Parameter(Mandatory)] [string] $Scratch,
    [Parameter(Mandatory)] [string] $Tools,
    [Parameter(Mandatory)] [string] $Output,
    [string] $Msvc = 'C:/Program Files/Microsoft Visual Studio/2022/Community/VC/Tools/MSVC/14.44.35207',
    [string] $Sdk = 'C:/Program Files (x86)/Windows Kits/10/Lib/10.0.26100.0',
    [ValidateSet('halle', 'turm', 'haus', 'repeat-sphere')] [string[]] $Cases = @('halle')
)

$ErrorActionPreference = 'Stop'
$base = 'c7a08a1c7ef44656f607e7792a62855f8289b341'
$repoRoot = (Resolve-Path -LiteralPath $Repo).Path
$scratchRoot = (Resolve-Path -LiteralPath $Scratch).Path
$outputRoot = (Resolve-Path -LiteralPath $Output).Path
$relativeScratch = [IO.Path]::GetRelativePath($repoRoot, $scratchRoot)
if (![IO.Path]::IsPathRooted($relativeScratch) -and $relativeScratch -notmatch '^\.\.(?:[\\/]|$)') {
    throw 'Scratch must be outside the repository'
}
$run = Join-Path $scratchRoot ('contact-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $run | Out-Null
$source = Join-Path $run 'source'
New-Item -ItemType Directory -Path $source | Out-Null
$archive = Join-Path $run 'source.tar'

function Invoke-Checked {
    param([string] $Program, [string[]] $Arguments)
    & $Program @Arguments
    if ($LASTEXITCODE) { throw "$Program exited with $LASTEXITCODE" }
}

Invoke-Checked git @('-C', $repoRoot, 'archive', '--format=tar', '-o', $archive, $base,
    'engine/hestia-core', 'apps/weltraum-browser/src/engine-v2/city/city-block.json')
Invoke-Checked tar @('-xf', $archive, '-C', $source)

$toolchain = Join-Path $Tools 'rustup/toolchains/1.97.1-x86_64-pc-windows-msvc/bin'
$cargo = Join-Path $toolchain 'cargo.exe'
$env:CARGO_HOME = Join-Path $Tools 'cargo'
$env:RUSTUP_HOME = Join-Path $Tools 'rustup'
$env:RUSTC = Join-Path $toolchain 'rustc.exe'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = "$Msvc/bin/Hostx64/x64/link.exe"
$env:LIB = "$Msvc/lib/x64;$Sdk/um/x64;$Sdk/ucrt/x64"
$env:CARGO_TARGET_DIR = Join-Path $run 'target'
$env:CARGO_PROFILE_RELEASE_LTO = 'thin'
$manifest = Join-Path $source 'engine/hestia-core/Cargo.toml'
$buildArgs = @('build', '--offline', '--locked', '--release', '--manifest-path', $manifest, '--bin', 'sprengplatz')
$exe = Join-Path $env:CARGO_TARGET_DIR 'release/sprengplatz.exe'

Invoke-Checked $cargo $buildArgs
foreach ($case in $Cases) {
    & $exe $case repeat 2> (Join-Path $outputRoot "baseline-$case.stderr.txt") |
        Set-Content -LiteralPath (Join-Path $outputRoot "baseline-$case.json")
    if ($LASTEXITCODE) { throw "Baseline $case exited with $LASTEXITCODE" }
}

Invoke-Checked git @('-C', $source, 'apply', '--check', (Join-Path $PSScriptRoot 'probe.patch'))
Invoke-Checked git @('-C', $source, 'apply', (Join-Path $PSScriptRoot 'probe.patch'))
Invoke-Checked $cargo $buildArgs
foreach ($case in $Cases) {
    $probeRaw = Join-Path $outputRoot "probe-$case.csv"
    $probeJson = Join-Path $outputRoot "probe-$case.json"
    & $exe $case repeat 2> $probeRaw | Set-Content -LiteralPath $probeJson
    if ($LASTEXITCODE) { throw "Probe $case exited with $LASTEXITCODE" }
    if ((Get-Content -LiteralPath $probeJson -Raw) -cne
        (Get-Content -LiteralPath (Join-Path $outputRoot "baseline-$case.json") -Raw)) {
        throw "Baseline and probe digests differ for $case"
    }
    $rows = Get-Content -LiteralPath $probeRaw
    if (($rows.Count -ne 66) -or
        (($rows[0..32] -join "`n") -cne ($rows[33..65] -join "`n"))) {
        throw "Replay probe counters differ for $case"
    }
    Write-Output "PASS $case, two identical counter blocks and matching baseline digest"
}
