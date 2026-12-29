$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$chrome = Join-Path $env:ProgramFiles 'Google\Chrome\Application\chrome.exe'
if (!(Test-Path -LiteralPath $chrome)) { throw 'Pasang Chrome atau gunakan scripts/start.ps1 dan buka http://localhost:5173/ dengan browser pribadi.' }
function Get-RukunDataReadiness {
    try {
        Invoke-WebRequest -Uri 'http://localhost:5173/api/health/ready' -UseBasicParsing -TimeoutSec 3 -MaximumRedirection 0
    } catch { return $null }
}
$health = Get-RukunDataReadiness
if (!$health) {
    Write-Output 'Menyiapkan RukunData lokal...'
    $server = Start-Process powershell.exe -WindowStyle Hidden -WorkingDirectory $root -ArgumentList '-NoProfile -File "scripts\start.ps1"' -PassThru
    for ($i=0; $i -lt 60 -and !$health -and !$server.HasExited; $i++) {
        Start-Sleep -Seconds 1
        $health = Get-RukunDataReadiness
    }
}
if (!$health -or $health.StatusCode -ne 200 -or $health.Headers['x-rukundata-e2e'] -or $health.Headers['x-powered-by'] -ne 'loco.rs') {
    throw 'Server lokal belum siap. Periksa scripts/start.ps1 dan pastikan profil pengujian sudah ditutup.'
}
$profile = Join-Path $root '.local\akses-pribadi\browser'
Start-Process -FilePath $chrome -ArgumentList @("--user-data-dir=`"$profile`"", '--no-first-run', '--no-default-browser-check', 'http://localhost:5173/')
