param([Parameter(Mandatory)][string]$Email)
$dir=Join-Path (Split-Path $PSScriptRoot) '.local\mail-rd_local'
$letter=Get-ChildItem -LiteralPath $dir -Filter '*.json' | Sort-Object LastWriteTimeUtc -Descending |
    ForEach-Object { Get-Content -LiteralPath $_.FullName -Raw -Encoding UTF8 | ConvertFrom-Json } |
    Where-Object { $_.to -eq $Email } | Select-Object -First 1
if(-not $letter -or $letter.url -notmatch '^http://localhost:5173/(aktivasi|atur-ulang)#[a-f0-9]{64}$'){throw 'Tidak ada tautan lokal untuk alamat tersebut.'}
Start-Process -FilePath $letter.url
