param(
    [Parameter(Mandatory)]
    [ValidateSet('native', 'wasm', 'reference-test')]
    [string]$Mode,
    [ValidatePattern('^target(?:-[a-zA-Z0-9-]+)?$')]
    [string]$TargetDirectory = 'target'
)

$ErrorActionPreference = 'Stop'
$env:RUSTUP_HOME = 'C:/IFI_SourceCode/Utils/Rust/rustup-home'
$env:CARGO_HOME = 'C:/IFI_SourceCode/Utils/Rust/cargo-home'
$env:RUSTC = "$env:CARGO_HOME/bin/rustc.exe"
$env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot $TargetDirectory
$msvc = 'C:/IFI_SourceCode/Utils/VSBuildTools2022/VC/Tools/MSVC/14.44.35207'
$wdk = 'C:/IFI_SourceCode/Utils/WDK/Lib/10.0.26100.0'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = "$msvc/bin/Hostx64/x64/link.exe"
$env:LIB = "$msvc/lib/x64;$wdk/um/x64;$wdk/ucrt/x64"
$cargo = "$env:CARGO_HOME/bin/cargo.exe"
$manifest = Join-Path $PSScriptRoot 'Cargo.toml'

switch ($Mode) {
    native { & $cargo build --manifest-path $manifest --locked --release --bin hestia-v2-kern }
    wasm {
        & $cargo build --manifest-path $manifest --locked --release --lib --target wasm32-unknown-unknown
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        $release = Join-Path $env:CARGO_TARGET_DIR 'wasm32-unknown-unknown/release'
        $bindgen = "$env:CARGO_HOME/bin/wasm-bindgen.exe"
        $version = & $bindgen --version
        if ($LASTEXITCODE -ne 0 -or $version -ne 'wasm-bindgen 0.2.130') { throw 'wasm-bindgen-cli 0.2.130 required' }
        & $bindgen "$release/hestia_v2_core.wasm" --target web --out-dir "$release/web" --out-name kern
    }
    reference-test { & $cargo test --manifest-path $manifest --locked --release --lib releasing_a_face }
}
exit $LASTEXITCODE
