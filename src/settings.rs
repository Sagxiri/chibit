//! Exe yanındaki `ayarlar.json`.

use std::fs;
use std::io::Write;
use std::path::Path;

use crate::chat::Provider;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const FILE: &str = "ayarlar.json";
const BROKEN: &str = "ayarlar.bozuk.json";
const MAX_SIZE: u8 = 2;
const MAX_PER_HOUR: f32 = 6.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// `karakter` altındaki klasörün adı.
    pub character: String,
    pub quiet: bool,
    /// 0 küçük, 1 orta, 2 büyük.
    pub size: u8,
    /// Masaüstü simgelerinin yerini değiştirebilir.
    pub touch_icons: bool,
    /// Sohbetin bağlandığı araç: claude, codex veya antigravity.
    pub chat: Provider,
    /// 0: kendiliğinden mesaj yok.
    pub messages_per_hour: f32,
    pub exam_dates: Vec<Exam>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Exam {
    pub name: String,
    /// YYYY-MM-DD
    pub date: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            character: "chiori".into(),
            quiet: false,
            size: 1,
            touch_icons: true,
            chat: Provider::default(),
            messages_per_hour: 1.5,
            exam_dates: Vec::new(),
        }
    }
}

impl Settings {
    pub fn load(dir: &Path) -> Self {
        let path = dir.join(FILE);
        let Ok(bytes) = fs::read(&path) else {
            return Settings::default();
        };
        // Not Defteri dosyanın başına BOM koyabiliyor.
        let body = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
        match serde_json::from_slice::<Value>(body) {
            Ok(v) if v.is_object() => Self::from_value(&v),
            _ => {
                // Elle yazılanlar sonraki kayıtta kaybolmasın.
                let _ = fs::copy(&path, dir.join(BROKEN));
                Settings::default()
            }
        }
    }

    // Alan alan okunur: tek bir hatalı değer diğerlerini silmesin.
    fn from_value(v: &Value) -> Self {
        let d = Settings::default();
        Settings {
            character: v["character"]
                .as_str()
                .map_or(d.character, str::to_owned),
            quiet: v["quiet"].as_bool().unwrap_or(d.quiet),
            size: v["size"]
                .as_u64()
                .map_or(d.size, |n| n.min(MAX_SIZE as u64) as u8),
            touch_icons: v["touch_icons"].as_bool().unwrap_or(d.touch_icons),
            chat: Provider::deserialize(&v["chat"]).unwrap_or(d.chat),
            messages_per_hour: v["messages_per_hour"]
                .as_f64()
                .map_or(d.messages_per_hour, |n| {
                    n.clamp(0.0, MAX_PER_HOUR as f64) as f32
                }),
            exam_dates: v["exam_dates"].as_array().map_or(d.exam_dates, |list| {
                list.iter()
                    .filter_map(|e| Exam::deserialize(e).ok())
                    .collect()
            }),
        }
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Ayarlar hazırlanamadı: {e}"))?;
        let tmp = dir.join(format!("{FILE}.tmp"));
        let write = || -> std::io::Result<()> {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
            drop(f);
            fs::rename(&tmp, dir.join(FILE))
        };
        write().map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("Ayarlar kaydedilemedi: {e}")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("karakter-ayar-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn missing_file_gives_default() {
        let d = dir("yok");
        assert_eq!(Settings::load(&d), Settings::default());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn broken_file_gives_default_and_keeps_copy() {
        let d = dir("bozuk");
        fs::write(d.join(FILE), "{ \"quiet\": tru").unwrap();
        assert_eq!(Settings::load(&d), Settings::default());
        assert_eq!(
            fs::read_to_string(d.join(BROKEN)).unwrap(),
            "{ \"quiet\": tru"
        );
        fs::write(d.join(FILE), "[1,2]").unwrap();
        assert_eq!(Settings::load(&d), Settings::default());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn partial_and_wrong_fields_fall_back_one_by_one() {
        let d = dir("eksik");
        fs::write(
            d.join(FILE),
            "\u{feff}{\"quiet\":true,\"size\":\"büyük\",\"exam_dates\":[5,{\"name\":\"Devre\",\"date\":\"2027-01-12\"}]}",
        )
        .unwrap();
        let s = Settings::load(&d);
        assert!(s.quiet);
        assert_eq!(s.character, "chiori");
        assert_eq!(s.size, 1);
        assert_eq!(s.messages_per_hour, 1.5);
        assert_eq!(s.exam_dates.len(), 1);
        assert_eq!(s.exam_dates[0].name, "Devre");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn values_are_clamped() {
        let d = dir("sinir");
        fs::write(d.join(FILE), r#"{"size":200,"messages_per_hour":900}"#).unwrap();
        let s = Settings::load(&d);
        assert_eq!((s.size, s.messages_per_hour), (2, 6.0));
        fs::write(d.join(FILE), r#"{"messages_per_hour":-4}"#).unwrap();
        assert_eq!(Settings::load(&d).messages_per_hour, 0.0);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn save_replaces_and_round_trips() {
        let d = dir("kayit");
        let mut s = Settings::default();
        s.save(&d).unwrap();
        s.quiet = true;
        s.character = "chiori".into();
        s.exam_dates.push(Exam {
            name: "İşaretler".into(),
            date: "2027-01-20".into(),
        });
        s.save(&d).unwrap();
        assert_eq!(Settings::load(&d), s);
        assert!(!d.join("ayarlar.json.tmp").exists());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn save_reports_error() {
        let d = dir("hata").join("olmayan");
        assert!(Settings::default().save(&d).is_err());
    }
}
