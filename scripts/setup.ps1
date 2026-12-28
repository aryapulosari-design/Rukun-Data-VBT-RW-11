$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\env.ps1"
Push-Location $root
try {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Pasang Rust stable dengan rustup beserta MSVC Build Tools.' }
    if (-not (Test-Path '.local/node_modules/@embedded-postgres/windows-x64/native/bin/postgres.exe')) {
        npm install --prefix .local --no-fund --no-audit --ignore-scripts --save-exact @embedded-postgres/windows-x64@16.16.0-beta.19 pg@8.23.1
        if ($LASTEXITCODE) { throw 'Gagal mengunduh PostgreSQL portabel.' }
    }
    node scripts/local.mjs
    if ($LASTEXITCODE) { throw 'Gagal menyiapkan basis data.' }
    Set-Location backend
    cargo build --locked
    if ($LASTEXITCODE) { throw 'Build Rust gagal.' }
    foreach ($profileName in 'test','e2e','local') {
        $env:RD_PROFILE = $profileName
        & .\target\debug\rukundata.exe migrate
        if ($LASTEXITCODE) { throw "Migrasi $profileName gagal." }
    }
    Set-Location ..\frontend
    npm ci --no-fund --no-audit
    if ($LASTEXITCODE) { throw 'Instalasi frontend gagal.' }
} finally {
    Remove-Item Env:RD_PROFILE -ErrorAction SilentlyContinue
    Pop-Location
}
