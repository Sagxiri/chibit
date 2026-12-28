# Paylasilacak tek dosyalik programlari hazirlar (karakterler icinde):
#   paket\Chibit.exe ve paket\Chibit-linux-x86_64.tar.gz
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
Set-Location $root
# Derleyen kullanicinin klasor adlari programa yazilmaz.
$flags = @("$env:USERPROFILE\.cargo=cargo", "$env:USERPROFILE\.rustup=rustup", "$env:USERPROFILE=ev", "$root=proje") |
    ForEach-Object { "'--remap-path-prefix=$_'" }
$out = Join-Path $root 'paket'
New-Item -ItemType Directory -Force $out | Out-Null
rustup target add x86_64-unknown-linux-musl
foreach ($target in 'x86_64-pc-windows-gnullvm', 'x86_64-unknown-linux-musl') {
    $config = "target.$target.rustflags=[$($flags -join ',')]"
    cargo build --release --features paket --target $target --target-dir target\paket --config $config
    if ($LASTEXITCODE -ne 0) { throw "derlenemedi: $target" }
}
Copy-Item target\paket\x86_64-pc-windows-gnullvm\release\chibit.exe "$out\Chibit.exe" -Force
# Calistirma izni yalniz tar icinde korunur.
python -I araclar\linux_arsivi.py target\paket\x86_64-unknown-linux-musl\release\chibit "$out\Chibit-linux-x86_64.tar.gz"
if ($LASTEXITCODE -ne 0) { throw 'arsiv yazilamadi' }
Get-Item "$out\Chibit*" | Select-Object Name, Length
