param(
    [Parameter(Mandatory)]
    [ValidateSet('native', 'wasm-scalar', 'wasm-simd', 'city-scalar', 'city-simd', 'test', 'fmt')]
    [string]$Mode
)

$ErrorActionPreference = 'Stop'
$env:RUSTUP_HOME = 'C:/IFI_SourceCode/Utils/Rust/rustup-home'
$env:CARGO_HOME = 'C:/IFI_SourceCode/Utils/Rust/cargo-home'
$env:RUSTC = "$env:CARGO_HOME/bin/rustc.exe"
$msvc = 'C:/IFI_SourceCode/Utils/VSBuildTools2022/VC/Tools/MSVC/14.44.35207'
$wdk = 'C:/IFI_SourceCode/Utils/WDK/Lib/10.0.26100.0'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = "$msvc/bin/Hostx64/x64/link.exe"
$env:LIB = "$msvc/lib/x64;$wdk/um/x64;$wdk/ucrt/x64"
$cargo = "$env:CARGO_HOME/bin/cargo.exe"
$manifest = Join-Path $PSScriptRoot 'Cargo.toml'
$env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot 'target'

switch ($Mode) {
    native { & $cargo build --manifest-path $manifest --locked --release --bin sprengplatz }
    test { & $cargo test --manifest-path $manifest --locked --release --lib -- --nocapture }
    fmt { & $cargo fmt --manifest-path $manifest }
    default {
        $variant = $Mode.Substring(5)
        $env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot "target-$variant"
        $env:RUSTFLAGS = '-C target-feature=-simd128'
        if ($variant -eq 'simd') {
            $env:RUSTFLAGS = '-C target-feature=+simd128'
        }
        & $cargo build --manifest-path $manifest --locked --release --lib --target wasm32-unknown-unknown
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        $release = Join-Path $env:CARGO_TARGET_DIR 'wasm32-unknown-unknown/release'
        $bindgen = "$env:CARGO_HOME/bin/wasm-bindgen.exe"
        $version = & $bindgen --version
        if ($LASTEXITCODE -ne 0 -or $version -ne 'wasm-bindgen 0.2.130') { throw 'wasm-bindgen-cli 0.2.130 required' }
        $staging = Join-Path $release 'web'
        & $bindgen "$release/hestia_core.wasm" --target web --no-typescript --out-dir $staging
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        $output = if ($Mode.StartsWith('city-')) {
            Join-Path $PSScriptRoot "../../apps/weltraum-browser/src/engine-v2/city/$variant"
        } else {
            Join-Path $PSScriptRoot "../../apps/weltraum-browser/public/engine-v2/$variant"
        }
        New-Item -ItemType Directory -Force $output | Out-Null
        foreach ($file in @('hestia_core.js', 'hestia_core_bg.wasm')) {
            Copy-Item -LiteralPath (Join-Path $staging $file) -Destination $output
        }
        Get-FileHash -Algorithm SHA256 (Join-Path $output 'hestia_core_bg.wasm')
    }
}
exit $LASTEXITCODE
