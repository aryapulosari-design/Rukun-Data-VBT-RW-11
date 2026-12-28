$root = Split-Path $PSScriptRoot
if (Test-Path "$root\.local\cargo\bin\cargo.exe") {
    $env:CARGO_HOME = "$root\.local\cargo"
    $env:RUSTUP_HOME = "$root\.local\rustup"
    $env:Path = "$env:CARGO_HOME\bin;$env:Path"
}
