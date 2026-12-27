# Arkadasa gonderilecek tek dosyalik paketi hazirlar: paket\Chiori.zip
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
Set-Location $root
# Derleyen kullanicinin klasor adlari exe'ye yazilmaz.
$flags = @("$env:USERPROFILE\.cargo=cargo", "$env:USERPROFILE\.rustup=rustup", "$env:USERPROFILE=ev", "$root=proje") |
    ForEach-Object { "'--remap-path-prefix=$_'" }
$config = "target.x86_64-pc-windows-gnullvm.rustflags=[$($flags -join ',')]"
cargo build --release --features paket --target-dir target\paket --config $config
if ($LASTEXITCODE -ne 0) { throw 'derlenemedi' }
$out = Join-Path $root 'paket'
New-Item -ItemType Directory -Force "$out\Chiori" | Out-Null
Copy-Item target\paket\x86_64-pc-windows-gnullvm\release\masaustu-karakter.exe "$out\Chiori\Chiori.exe" -Force
Copy-Item araclar\paket-notu.txt "$out\Chiori\BENI-OKU.txt" -Force
Compress-Archive -Path "$out\Chiori" -DestinationPath "$out\Chiori.zip" -Force
Get-Item "$out\Chiori.zip" | Select-Object FullName, Length
