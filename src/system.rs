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
    const RUN_NAME: &str = "Chibit";
    /// 0.4.0'daki ad; ayarlar ve açılış kaydı yeni ada taşınır.
    const OLD_NAME: &str = "MasaustuKarakterV2";

    /// Bu ilk kopyaysa `true`. Tutamak süreç boyunca açık kalır.
    pub fn claim() -> Result<bool, String> {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            CreateMutexW(None, false, w!("Local\\Chibit")).map_err(|e| e.to_string())?;
            Ok(GetLastError() != ERROR_ALREADY_EXISTS)
        }
    }

    pub fn complain(text: &str) {
        unsafe {
            MessageBoxW(None, &HSTRING::from(text), w!("Chibit"), MB_OK | MB_ICONERROR);
        }
    }

    pub fn autostart_enabled() -> bool {
        let has = |name| winreg::HKCU.open_subkey(RUN_KEY).and_then(|k| k.get_value::<String, _>(name)).is_ok();
        if has(OLD_NAME)
            && set_autostart(true).is_ok()
            && let Ok((key, _)) = winreg::HKCU.create_subkey(RUN_KEY)
        {
            let _ = key.delete_value(OLD_NAME);
        }
        has(RUN_NAME)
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
        Some(adopt(&PathBuf::from(std::env::var_os("LOCALAPPDATA")?)))
    }

    /// Eski adlı ayar klasörü varsa yeni ada geçer.
    fn adopt(base: &std::path::Path) -> PathBuf {
        let (old, new) = (base.join(OLD_NAME), base.join("Chibit"));
        if !new.exists() && old.is_dir() {
            let _ = std::fs::rename(&old, &new);
        }
        new
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn settings_move_to_the_new_name_once() {
            let base = std::env::temp_dir().join(format!("chibit-tasima-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&base);
            std::fs::create_dir_all(base.join(OLD_NAME)).unwrap();
            std::fs::write(base.join(OLD_NAME).join("ayarlar.json"), "eski").unwrap();
            let read = |d: PathBuf| std::fs::read_to_string(d.join("ayarlar.json")).unwrap();
            assert_eq!(read(adopt(&base)), "eski");
            assert!(!base.join(OLD_NAME).exists());
            // Yenisi varken eskisi üstüne yazılmaz.
            std::fs::write(base.join("Chibit").join("ayarlar.json"), "yeni").unwrap();
            std::fs::create_dir_all(base.join(OLD_NAME)).unwrap();
            assert_eq!(read(adopt(&base)), "yeni");
            std::fs::remove_dir_all(&base).unwrap();
        }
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
        let _ = std::process::Command::new("notify-send").args(["Chibit", text]).status();
    }

    fn entry() -> Option<PathBuf> {
        Some(xdg("XDG_CONFIG_HOME", ".config")?.join("autostart/chibit.desktop"))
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
        format!("[Desktop Entry]\nType=Application\nName=Chibit\nExec=\"{quoted}\" {IN_TRAY}\n")
    }

    pub fn data_dir() -> Option<PathBuf> {
        Some(xdg("XDG_DATA_HOME", ".local/share")?.join("chibit"))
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
