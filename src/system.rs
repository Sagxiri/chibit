//! Tek kopya, hata penceresi, açılışta başlama ve ayar klasörü.

use std::path::PathBuf;

/// Bu seçenekle açılırsa gizli başlar, tepside bekler. 0.6.0'a kadar açılış kaydı bunu verirdi.
pub const IN_TRAY: &str = "--tepsi";

#[cfg(windows)]
mod win {
    use super::*;
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    use windows::core::{HSTRING, w};
    use winreg::enums::{KEY_QUERY_VALUE, KEY_SET_VALUE};

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const RUN_NAME: &str = "Chibit";
    /// Windows 11'in tepsi simgeleri; her programın kaydını Windows açar.
    const TRAY_KEY: &str = r"Control Panel\NotifyIconSettings";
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
        let entry = winreg::HKCU.open_subkey(RUN_KEY).and_then(|k| k.get_value::<String, _>(RUN_NAME));
        if entry.as_ref().is_ok_and(|e| e.ends_with(IN_TRAY)) {
            let _ = set_autostart(true);
        }
        entry.is_ok()
    }

    pub fn set_autostart(on: bool) -> std::io::Result<()> {
        let (key, _) = winreg::HKCU.create_subkey(RUN_KEY)?;
        if on {
            key.set_value(RUN_NAME, &format!("\"{}\"", std::env::current_exe()?.display()))
        } else {
            key.delete_value(RUN_NAME)
        }
    }

    /// Bu programın tepsi kayıtları; eski Windows'ta ve simge hiç görünmediyse boş.
    fn tray_entries() -> Vec<winreg::RegKey> {
        let Ok(exe) = std::env::current_exe() else { return Vec::new() };
        let exe = exe.to_string_lossy().to_lowercase();
        let Ok(all) = winreg::HKCU.open_subkey(TRAY_KEY) else { return Vec::new() };
        all.enum_keys()
            .flatten()
            .filter_map(|name| all.open_subkey_with_flags(name, KEY_QUERY_VALUE | KEY_SET_VALUE).ok())
            .filter(|k| k.get_value::<String, _>("ExecutablePath").is_ok_and(|p| same_program(&p, &exe)))
            .collect()
    }

    /// Windows bazı klasörlerin yerine başa `{...}` biçiminde bir numara yazar.
    fn same_program(entry: &str, exe: &str) -> bool {
        let entry = entry.to_lowercase();
        match entry.strip_prefix('{').and_then(|e| e.split_once('}')) {
            Some((_, rest)) => rest.len() > 1 && exe.ends_with(rest),
            None => entry == exe,
        }
    }

    /// Simge saatin yanında hep görünüyor mu; Windows bunu ayarlatmıyorsa boş.
    pub fn pinned() -> Option<bool> {
        let entries = tray_entries();
        (!entries.is_empty()).then(|| entries.iter().any(|k| k.get_value::<u32, _>("IsPromoted").is_ok_and(|v| v == 1)))
    }

    pub fn set_pinned(on: bool) -> std::io::Result<()> {
        tray_entries().iter().try_for_each(|k| k.set_value("IsPromoted", &u32::from(on)))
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
        fn tray_entry_is_matched_to_this_program_only() {
            let exe = r"c:\program files\chibit\chibit.exe";
            assert!(same_program(r"C:\Program Files\Chibit\Chibit.exe", exe));
            assert!(same_program(r"{6D809377-6AF0-444B-8957-A3773F02200E}\Chibit\Chibit.exe", exe));
            assert!(!same_program(r"C:\Baska\Chibit.exe", exe) && !same_program("{6D80}", exe) && !same_program("", exe));
        }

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
        let Some(path) = entry() else { return false };
        let text = std::fs::read_to_string(&path);
        if text.as_ref().is_ok_and(|t| t.contains(IN_TRAY)) {
            let _ = set_autostart(true);
        }
        text.is_ok()
    }

    /// Tepsi simgesinin yerini masaüstü ortamı belirler.
    pub fn pinned() -> Option<bool> {
        None
    }

    pub fn set_pinned(_: bool) -> std::io::Result<()> {
        Err(std::io::ErrorKind::Unsupported.into())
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
        format!("[Desktop Entry]\nType=Application\nName=Chibit\nExec=\"{quoted}\"\n")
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
            assert!(t.contains("Exec=\"/home/a b/%%karakter\"\n"), "{t}");
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
pub use win::*;
