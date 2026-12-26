$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    rustc src/lib.rs --edition 2021 --crate-name rainbow_rush --crate-type cdylib --target wasm32-unknown-unknown -O -C strip=symbols -C link-arg=--max-memory=33554432 -o stage/game.wasm
    if ($LASTEXITCODE) { throw 'WASM build failed' }
} finally { Pop-Location }
