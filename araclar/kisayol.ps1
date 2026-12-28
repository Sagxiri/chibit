# Baslat menusune "Chibit" kisayolu koyar ve programi acar.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$menu = [Environment]::GetFolderPath('Programs')
$link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $menu 'Chibit.lnk'))
$link.TargetPath = Join-Path $root 'chibit.exe'
$link.WorkingDirectory = $root
$link.Description = 'Chibit'
if (Test-Path "$root\karakter\chiori.ico") { $link.IconLocation = "$root\karakter\chiori.ico" }
$link.Save()
# Gezgin uzerinden acilir ki bu pencere kapaninca program kapanmasin.
explorer.exe (Join-Path $menu 'Chibit.lnk')
"Kisayol: $menu\Chibit.lnk"
