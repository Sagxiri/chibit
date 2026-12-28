//! Tek kopya, hata penceresi, açılışta başlama ve ayar klasörü.

use std::path::PathBuf;

/// Bilgisayar açılışında verilen seçenek: gizli başlar, tepside bekler.
pub const IN_TRAY: &str = "--tepsi";

#[cfg(windows)]
mod win {
    use super::*;
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    use windows::core::{HSTRING, w};

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const RUN_NAME: &str = "MasaustuKarakterV2";

    /// Bu ilk kopyaysa `true`. Tutamak süreç boyunca açık kalır.
    pub fn claim() -> Result<bool, String> {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            CreateMutexW(None, false, w!("Local\\MasaustuKarakterV2")).map_err(|e| e.to_string())?;
            Ok(GetLastError() != ERROR_ALREADY_EXISTS)
        }
    }

    pub fn complain(text: &str) {
        unsafe {
            MessageBoxW(None, &HSTRING::from(text), w!("Masaüstü Karakter"), MB_OK | MB_ICONERROR);
        }
    }

    pub fn autostart_enabled() -> bool {
        winreg::HKCU
            .open_subkey(RUN_KEY)
            .and_then(|k| k.get_value::<String, _>(RUN_NAME))
            .is_ok()
    }

    pub fn set_autostart(on: bool) -> std::io::Result<()> {
        let (key, _) = winreg::HKCU.create_subkey(RUN_KEY)?;
        if on {
            key.set_value(RUN_NAME, &format!("\"{}\" {IN_TRAY}", std::env::current_exe()?.display()))
        } else {
            key.delete_value(RUN_NAME)
        }
    }

    pub fn data_dir() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("MasaustuKarakterV2"))
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::path::Path;

    /// XDG klasörü: `name` ortam değişkeni, yoksa ev klasöründeki `or`.
    fn xdg(name: &str, or: &str) -> Option<PathBuf> {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(or)))
    }

    /// Bu ilk kopyaysa `true`.
    pub fn claim() -> Result<bool, String> {
        crate::window::listen()
    }

    pub fn complain(text: &str) {
        eprintln!("{text}");
        // Uygulama menüsünden açıldıysa uçbirim yoktur.
        let _ = std::process::Command::new("notify-send").args(["Masaüstü Karakter", text]).status();
    }

    fn entry() -> Option<PathBuf> {
        Some(xdg("XDG_CONFIG_HOME", ".config")?.join("autostart/masaustu-karakter.desktop"))
    }

    pub fn autostart_enabled() -> bool {
        entry().is_some_and(|p| p.is_file())
    }

    pub fn set_autostart(on: bool) -> std::io::Result<()> {
        let path = entry().ok_or(std::io::ErrorKind::NotFound)?;
        if !on {
            return std::fs::remove_file(path);
        }
        std::fs::create_dir_all(path.parent().unwrap_or(Path::new("/")))?;
        std::fs::write(path, desktop_entry(&std::env::current_exe()?))
    }

    fn desktop_entry(exe: &Path) -> String {
        // Tırnak içinde bu dört harf kaçırılır, yüzde iki kez yazılır.
        let mut quoted = String::new();
        for c in exe.to_string_lossy().chars() {
            match c {
                '"' | '`' | '$' => quoted.extend(["\\\\".to_string(), c.to_string()]),
                '\\' => quoted.push_str("\\\\\\\\"),
                '%' => quoted.push_str("%%"),
                c => quoted.push(c),
            }
        }
        format!("[Desktop Entry]\nType=Application\nName=Masaüstü Karakter\nExec=\"{quoted}\" {IN_TRAY}\n")
    }

    pub fn data_dir() -> Option<PathBuf> {
        Some(xdg("XDG_DATA_HOME", ".local/share")?.join("masaustu-karakter"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn autostart_entry_quotes_the_path() {
            let t = desktop_entry(Path::new("/home/a b/%karakter"));
            assert!(t.contains("Exec=\"/home/a b/%%karakter\" --tepsi\n"), "{t}");
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
pub use win::*;
