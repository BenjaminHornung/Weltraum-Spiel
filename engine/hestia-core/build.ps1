param(
    [Parameter(Mandatory)]
    [ValidateSet('native', 'wasm-scalar', 'wasm-simd', 'wasm-threaded-scalar', 'wasm-threaded-simd', 'wasm-all', 'test', 'fmt')]
    [string]$Mode,
    [string]$OutputRoot = (Join-Path $PSScriptRoot '../../apps/weltraum-browser/public/engine-v2'),
    [switch]$StressTest
)

$ErrorActionPreference = 'Stop'
if ($StressTest) {
    if ($Mode -notin 'wasm-threaded-scalar','wasm-threaded-simd') { throw 'StressTest requires a threaded WASM mode' }
    $OutputRoot = Join-Path $PSScriptRoot 'target-e8-stress'
}
if (-not $env:RUSTUP_HOME) { $env:RUSTUP_HOME = 'C:/IFI_SourceCode/Utils/Rust/rustup-home' }
if (-not $env:CARGO_HOME) { $env:CARGO_HOME = 'C:/IFI_SourceCode/Utils/Rust/cargo-home' }
$env:RUSTC = "$env:CARGO_HOME/bin/rustc.exe"
$msvc = 'C:/IFI_SourceCode/Utils/VSBuildTools2022/VC/Tools/MSVC/14.44.35207'
$wdk = 'C:/IFI_SourceCode/Utils/WDK/Lib/10.0.26100.0'
if (-not $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER) {
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = "$msvc/bin/Hostx64/x64/link.exe"
}
if (-not $env:LIB) { $env:LIB = "$msvc/lib/x64;$wdk/um/x64;$wdk/ucrt/x64" }
$cargo = "$env:CARGO_HOME/bin/cargo.exe"
$manifest = Join-Path $PSScriptRoot 'Cargo.toml'
$env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot 'target'

switch ($Mode) {
    native { & $cargo build --manifest-path $manifest --locked --release --bin sprengplatz }
    test { & $cargo test --manifest-path $manifest --locked --release --lib -- --nocapture }
    fmt { & $cargo fmt --manifest-path $manifest }
    default {
        $variants = if ($Mode -eq 'wasm-all') { 'scalar','simd','threaded-scalar','threaded-simd' } else { $Mode.Substring(5) }
        $bindgen = if ($env:HESTIA_WASM_BINDGEN) { $env:HESTIA_WASM_BINDGEN } else { "$env:CARGO_HOME/bin/wasm-bindgen.exe" }
        $version = & $bindgen --version
        if ($LASTEXITCODE -ne 0 -or $version -ne 'wasm-bindgen 0.2.130') { throw 'wasm-bindgen-cli 0.2.130 required' }
        foreach ($variant in $variants) {
            $env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot "target-$variant"
            $flag = if ($variant.EndsWith('simd')) { '+simd128' } else { '-simd128' }
            $toolchain = @()
            $features = @()
            if ($variant.StartsWith('threaded-')) {
                Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
                $toolchain = @('+nightly-2026-11-01')
                New-Item -ItemType Directory -Force $env:CARGO_TARGET_DIR | Out-Null
                $config = Join-Path $env:CARGO_TARGET_DIR 'threads.toml'
                $template = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '.cargo/threads.toml'))
                [IO.File]::WriteAllText($config, $template.Replace('-simd128', $flag))
                $enabled = if ($StressTest) { 'threads,threads-stress-test' } else { 'threads' }
                $features = @('--config', $config, '--features', $enabled)
            } else {
                $env:RUSTFLAGS = "-C target-feature=$flag"
            }
            & $cargo @toolchain build --manifest-path $manifest --locked --release --lib --target wasm32-unknown-unknown @features
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            $release = Join-Path $env:CARGO_TARGET_DIR 'wasm32-unknown-unknown/release'
            $staging = Join-Path $release 'web'
            & $bindgen "$release/hestia_core.wasm" --target web --no-typescript --out-dir $staging
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            $output = Join-Path $OutputRoot $variant
            New-Item -ItemType Directory -Force $output | Out-Null
            foreach ($file in @('hestia_core.js', 'hestia_core_bg.wasm')) {
                Copy-Item -LiteralPath (Join-Path $staging $file) -Destination $output
            }
            if ($variant.StartsWith('threaded-')) {
                Copy-Item -LiteralPath (Join-Path $staging 'snippets') -Destination $output -Recurse -Force
            }
            Get-FileHash -Algorithm SHA256 (Join-Path $output 'hestia_core_bg.wasm')
        }
    }
}
exit $LASTEXITCODE
