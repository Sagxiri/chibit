# Baslat menusune "Masaustu Karakter" kisayolu koyar ve programi acar.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$menu = [Environment]::GetFolderPath('Programs')
$link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $menu 'Masaustu Karakter.lnk'))
$link.TargetPath = Join-Path $root 'masaustu-karakter.exe'
$link.WorkingDirectory = $root
$link.Description = 'Masaustu karakteri'
if (Test-Path "$root\karakter\chiori.ico") { $link.IconLocation = "$root\karakter\chiori.ico" }
$link.Save()
# Gezgin uzerinden acilir ki bu pencere kapaninca program kapanmasin.
explorer.exe (Join-Path $menu 'Masaustu Karakter.lnk')
"Kisayol: $menu\Masaustu Karakter.lnk"
