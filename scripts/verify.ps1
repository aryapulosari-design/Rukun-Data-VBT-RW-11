$ErrorActionPreference='Stop'
. "$PSScriptRoot\env.ps1"
Push-Location $root
try {
    node tests/contract.mjs
    if ($LASTEXITCODE) {throw 'Kontrak gagal'}
    Set-Location backend
    cargo fmt --all -- --check
    if ($LASTEXITCODE) {throw 'Format Rust gagal'}
    cargo clippy --locked --all-targets -- -D warnings
    if ($LASTEXITCODE) {throw 'Clippy gagal'}
    cargo test --locked -- --test-threads=1
    if ($LASTEXITCODE) {throw 'Tes Rust gagal'}
    Set-Location ..\frontend
    npm run lint
    if ($LASTEXITCODE) {throw 'Lint gagal'}
    npm run typecheck
    if ($LASTEXITCODE) {throw 'Pemeriksaan tipe gagal'}
    npm test -- --run
    if ($LASTEXITCODE) {throw 'Tes UI gagal'}
    npm run build
    if ($LASTEXITCODE) {throw 'Build frontend gagal'}
} finally {Pop-Location}
