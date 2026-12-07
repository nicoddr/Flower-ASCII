$ErrorActionPreference = "Stop"

# Add Cargo to the session PATH if needed
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if (Test-Path $cargoBin) {
    $env:PATH = "$cargoBin;$env:PATH"
}

$root = $PSScriptRoot
Push-Location $root
try {
    Write-Host "[1/3] Building Rust engines to WebAssembly (wasm32-unknown-unknown)..." -ForegroundColor Cyan
    & cargo build --workspace --target wasm32-unknown-unknown --release
    if ($LASTEXITCODE -ne 0) { throw "WASM build failed." }

    # 1. Root page: Pastel Flower Bouquet
    $bouquetSrc = Join-Path $root "target\wasm32-unknown-unknown\release\bouquet_wasm.wasm"
    $bouquetDst = Join-Path $root "bouquet.wasm"
    Copy-Item -Path $bouquetSrc -Destination $bouquetDst -Force
    $bouquetKb = [Math]::Round((Get-Item $bouquetDst).Length / 1024, 1)
    Write-Host "[2/3] Copied binaries: bouquet.wasm ($bouquetKb KB)" -ForegroundColor Green

    $bBytes = [System.IO.File]::ReadAllBytes($bouquetDst)
    $bB64   = [System.Convert]::ToBase64String($bBytes)
    [System.IO.File]::WriteAllText(
        (Join-Path $root "wasm_fallback.js"),
        "// Auto-generated from bouquet.wasm (Rust/WebAssembly) for file:// compatibility`nwindow.__BOUQUET_WASM_B64__ = `"$bB64`";`n",
        [System.Text.UTF8Encoding]::new($false)
    )

    # 2. Separate page (/cat/): Cozy Grey British Shorthair Cat
    $catSrc = Join-Path $root "target\wasm32-unknown-unknown\release\cozy_cat_wasm.wasm"
    $catDst = Join-Path $root "cat\scene.wasm"
    Copy-Item -Path $catSrc -Destination $catDst -Force
    $catKb = [Math]::Round((Get-Item $catDst).Length / 1024, 1)
    Write-Host "      Copied binaries: cat/scene.wasm ($catKb KB)" -ForegroundColor Green

    $cBytes = [System.IO.File]::ReadAllBytes($catDst)
    $cB64   = [System.Convert]::ToBase64String($cBytes)
    [System.IO.File]::WriteAllText(
        (Join-Path $root "cat\wasm_fallback.js"),
        "// Auto-generated from scene.wasm (Rust/WebAssembly) for file:// compatibility`nwindow.__SCENE_WASM_B64__ = `"$cB64`";`n",
        [System.Text.UTF8Encoding]::new($false)
    )

    Write-Host "[3/3] Generated file:// fallbacks for / and /cat/" -ForegroundColor Green
}
finally {
    Pop-Location
}
