param([ValidateSet('local','e2e')] [string]$ProfileName='local')
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\env.ps1"
Push-Location $root
try {
    node scripts/local.mjs
    if ($LASTEXITCODE) { throw 'PostgreSQL gagal dimulai.' }
    $env:RD_PROFILE=$ProfileName
    $binary=Join-Path $root 'backend\target\debug\rukundata.exe'
    if (-not (Test-Path $binary)) { throw 'Jalankan scripts/setup.ps1 terlebih dahulu.' }
    $api=Start-Process -FilePath $binary -ArgumentList 'serve' -WindowStyle Hidden -WorkingDirectory (Join-Path $root 'backend') -PassThru
    Start-Sleep -Seconds 2
    if($api.HasExited) { throw 'API gagal dimulai. Periksa port 5150 dan konfigurasi lokal.' }
    Set-Location frontend
    npm run dev
} finally {
    if($api -and -not $api.HasExited){$api.Kill()}
    Remove-Item Env:RD_PROFILE -ErrorAction SilentlyContinue
    Pop-Location
}
