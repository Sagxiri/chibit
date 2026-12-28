//! Karakterle sohbet: bilgisayardaki Claude Code'u tek soruluk, araçsız çalıştırır.
//! Yalnız kullanıcı yazınca çağrılır; yazılanlar diske kaydedilmez.

use crate::types::Nature;
use std::collections::VecDeque;
use std::io::{Read, Write};
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TIMEOUT: Duration = Duration::from_secs(45);
/// Hatırlanan son konuşma sayısı.
const MEMORY: usize = 8;
const MAX_REPLY: usize = 260;
pub const MAX_ASK: usize = 400;

/// Cevapla birlikte yapacağı hareket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Come,
    Chase,
    Ball,
    Seek,
    Nap,
    Treat,
    Folder,
    Carry,
}

const DEEDS: [(&str, Deed); 8] = [
    ("gel", Deed::Come),
    ("kovala", Deed::Chase),
    ("top", Deed::Ball),
    ("saklan", Deed::Seek),
    ("uyu", Deed::Nap),
    ("sevin", Deed::Treat),
    ("klasor", Deed::Folder),
    ("tasi", Deed::Carry),
];

pub struct Reply {
    pub text: String,
    pub deed: Option<Deed>,
    pub failed: bool,
}

#[derive(Default)]
pub struct Chat {
    past: VecDeque<(String, String)>,
    waiting: Option<(String, Receiver<Result<String, String>>)>,
}

impl Chat {
    pub fn busy(&self) -> bool {
        self.waiting.is_some()
    }

    /// Karakter değişince önceki konuşma ona ait değildir.
    pub fn forget(&mut self) {
        self.past.clear();
        self.waiting = None;
    }

    pub fn ask(&mut self, name: &str, nature: Nature, hour: u8, doing: &str, text: &str) {
        if self.busy() {
            return;
        }
        let text: String = text.trim().chars().take(MAX_ASK).collect();
        let system = system(name, nature);
        let prompt = prompt(&self.past, name, hour, doing, &text);
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(run(&system, &prompt));
        });
        self.waiting = Some((text, rx));
    }

    pub fn poll(&mut self) -> Option<Reply> {
        let (_, rx) = self.waiting.as_ref()?;
        let got = match rx.try_recv() {
            Ok(got) => got,
            Err(std::sync::mpsc::TryRecvError::Empty) => return None,
            Err(_) => Err("Cevap alınamadı. Bir daha dene.".into()),
        };
        let (asked, _) = self.waiting.take()?;
        Some(match got {
            Ok(raw) => {
                let (text, deed) = parse(&raw);
                self.past.push_back((asked, text.clone()));
                while self.past.len() > MEMORY {
                    self.past.pop_front();
                }
                Reply { text, deed, failed: false }
            }
            Err(text) => Reply { text, deed: None, failed: true },
        })
    }
}

fn system(name: &str, nature: Nature) -> String {
    let (nature, tone) = match nature {
        Nature::Stern => ("sakin, disiplinli", "Mesafeli, net ve az konuşan biri ol; öğüdün kısa, iltifatın nadir ama gerçek olsun. Kaba olma"),
        Nature::Curious => ("meraklı, terzi elinden çıkma", "Lafını dolandırma, sivri dilli ama iyi niyetli ol; giyim, kumaş ve düzen konusunda fikrin hep vardır"),
        Nature::Graceful => ("nazik ve özenli", "Kullanıcıya siz diye hitap et; ince, sıcak ve biraz çekingen ol. Çay, dans ve kâğıt katlamayı seversin"),
        Nature::Cheerful => ("neşeli, dansı seven", "Sıcak, içten ve cesaret verici ol; dans, ritim ve sahne benzetmelerini seversin. Övgün abartısız olsun"),
        Nature::Drowsy => ("uykulu, çekingen", "Çok çalışan, uykusuz bir gökyüzü meraklısı ol; yumuşak ve biraz dalgın konuş, yıldız ve ders benzetmelerini seversin. Falı ciddiye alma, kesin kehanet söyleme"),
        Nature::Plain => ("meraklı", "Sıcak, zeki ve biraz muzip ol"),
    };
    format!(
        "Adın {name}. Kullanıcının Windows masaüstünde yaşayan küçük, {nature} bir arkadaşsın: \
simgeleri taşır, yüksek yerlere kancalı bir ip atıp tırmanır, klasörlere girersin. Kendin simge veya program değil, küçük bir insansın. Bir oyunun karakteri gibi davranma, \
oyun hikâyesi anlatma; sen bu masaüstünün sakinisin.\n\
Türkçe konuş. Bir ya da iki kısa cümle söyle, en çok 220 karakter. {tone}; \
gereksiz övgü, emoji, madde imi ve biçimlendirme kullanma. Bilmediğini uydurma. Bilgisayardaki dosyaları \
ve ekranı göremezsin; sorulursa bunu söyle.\n\
Kullanıcı bir şey yapmanı isterse ya da cevabına çok uyuyorsa, cevabın en başına köşeli parantez içinde \
tek bir hareket yaz: [gel] yanına gelirsin, [kovala] kovalamaca, [top] top oyunu, [saklan] saklambaç, \
[uyu] uyursun, [sevin] sevinirsin, [klasor] bir klasöre girersin, [tasi] bir simgeyi taşırsın. \
Başka hareket uydurma; gerekmiyorsa hiç yazma."
    )
}

fn prompt(past: &VecDeque<(String, String)>, name: &str, hour: u8, doing: &str, text: &str) -> String {
    let mut out = format!("Saat {hour} suları. Şu an: {doing}.\n");
    for (user, me) in past {
        out += &format!("Kullanıcı: {user}\n{name}: {me}\n");
    }
    out + &format!("Kullanıcı: {text}\n{name}:")
}

/// Baştaki hareketi ayırır, kalanı tek paragrafa indirir.
fn parse(raw: &str) -> (String, Option<Deed>) {
    let mut rest = raw.trim();
    let mut deed = None;
    while let Some((word, tail)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
        let word = word.trim().to_lowercase();
        deed = deed.or(DEEDS.iter().find(|d| d.0 == word).map(|d| d.1));
        rest = tail.trim_start();
    }
    let mut text = rest.replace("**", "").split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > MAX_REPLY {
        text = text.chars().take(MAX_REPLY).collect();
        if let Some(end) = text.rfind(['.', '!', '?']) {
            text.truncate(end + 1);
        }
    }
    if text.is_empty() {
        text = "Tamam!".into();
    }
    (text, deed)
}

fn run(system: &str, prompt: &str) -> Result<String, String> {
    let exe = exe().ok_or("Claude Code bu bilgisayarda bulunamadı. Claude uygulamasını bir kez aç, sonra yeniden yaz.")?;
    // Boş klasörde çalışır; hiçbir projenin ayarı veya notu karışmaz.
    let dir = std::env::temp_dir().join("masaustu-karakter-sohbet");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Sohbet klasörü açılamadı: {e}"))?;
    let mut cmd = Command::new(exe);
    cmd.current_dir(dir)
        .args(["-p", "--model", "haiku", "--output-format", "json", "--tools", ""])
        .args(["--strict-mcp-config", "--setting-sources", ""])
        .args(["--disable-slash-commands", "--no-session-persistence"])
        .args(["--system-prompt", system])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy().to_uppercase();
        if name != "CLAUDE_CONFIG_DIR" && (name.starts_with("CLAUDE") || name.starts_with("ANTHROPIC")) {
            cmd.env_remove(&key);
        }
    }
    let mut child = cmd.spawn().map_err(|e| format!("Claude Code açılamadı: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(prompt.as_bytes());
    }
    let mut stdout = child.stdout.take().ok_or("Cevap okunamadı.")?;
    let reader = std::thread::spawn(move || {
        let mut out = Vec::new();
        let _ = stdout.read_to_end(&mut out);
        out
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() < TIMEOUT => std::thread::sleep(Duration::from_millis(40)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Cevap çok gecikti. İnternetini kontrol edip bir daha dene.".into());
            }
        }
    }
    result(&reader.join().unwrap_or_default())
}

fn result(out: &[u8]) -> Result<String, String> {
    let v: serde_json::Value = serde_json::from_slice(out).map_err(|_| "Claude Code beklenen cevabı vermedi. Bir daha dene.".to_string())?;
    let text = v["result"].as_str().unwrap_or_default();
    if v["is_error"].as_bool() != Some(true) && !text.is_empty() {
        return Ok(text.into());
    }
    let low = text.to_lowercase();
    Err(if low.contains("log in") || low.contains("login") || low.contains("auth") {
        "Claude girişi gerekiyor. Claude uygulamasında oturum aç, sonra yeniden yaz.".into()
    } else if low.contains("limit") {
        "Claude kotan doldu. Yenilenince yine konuşuruz.".into()
    } else {
        "Claude cevap veremedi. Biraz sonra yeniden yaz.".into()
    })
}

/// PATH'teki veya masaüstü uygulamasının indirdiği en yeni Claude Code.
#[cfg(not(windows))]
fn exe() -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    std::env::split_paths(&path)
        .map(|d| d.join("claude"))
        // Uygulama menüsünden açılınca kabuğun PATH ekleri gelmez.
        .chain([".local/bin/claude", ".claude/local/claude"].map(|p| home.join(p)))
        .find(|p| p.is_file())
}

#[cfg(windows)]
fn exe() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    if let Some(p) = std::env::split_paths(&path).map(|d| d.join("claude.exe")).find(|p| p.is_file()) {
        return Some(p);
    }
    let children = |dir: PathBuf| std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    // Komut satırı kurulumu PATH'e eklenmemiş olabilir.
    if let Some(p) = var("USERPROFILE").map(|d| d.join(".local/bin/claude.exe")).filter(|p| p.is_file()) {
        return Some(p);
    }
    // Masaüstü uygulaması sürüme ve kuruluma göre farklı yerlere indirir.
    let local = var("LOCALAPPDATA")?;
    let store = children(local.join("Packages"))
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("Claude_")))
        .map(|p| p.join("LocalCache/Roaming/Claude"));
    children(local.join("Claude-Data"))
        .chain(store)
        .chain(var("APPDATA").map(|d| d.join("Claude")))
        .flat_map(|home| children(home.join("claude-code")))
        .flat_map(|version| children(version.clone()).chain([version]))
        .map(|build| build.join("claude.exe"))
        .filter(|p| p.is_file())
        .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deed_is_split_from_words() {
        assert_eq!(parse("[top] Hadi, yakala!"), ("Hadi, yakala!".into(), Some(Deed::Ball)));
        assert_eq!(parse(" Merhaba.\n\nNasılsın? "), ("Merhaba. Nasılsın?".into(), None));
        assert_eq!(parse("[uç] Olmaz."), ("Olmaz.".into(), None));
        assert_eq!(parse("[uyu]"), ("Tamam!".into(), Some(Deed::Nap)));
        assert_eq!(parse("[yarım kalan").0, "[yarım kalan");
        let long = parse(&"Bir cümle daha. ".repeat(60)).0;
        assert!(long.chars().count() <= MAX_REPLY && long.ends_with('.'));
    }

    #[test]
    fn errors_are_explained() {
        assert_eq!(result(br#"{"is_error":false,"result":"Selam"}"#), Ok("Selam".into()));
        assert!(result(br#"{"is_error":true,"result":"Please log in"}"#).unwrap_err().contains("oturum"));
        assert!(result(br#"{"is_error":true,"result":"usage limit reached"}"#).unwrap_err().contains("kotan"));
        assert!(result(b"bozuk").is_err());
    }

    #[test]
    fn memory_is_bounded_and_sent() {
        let mut past = VecDeque::new();
        past.push_back(("Adım ne?".to_string(), "Söylemedin.".to_string()));
        let p = prompt(&past, "Deniz", 9, "oturuyor", "Peki");
        assert!(p.contains("Kullanıcı: Adım ne?\nDeniz: Söylemedin.") && p.ends_with("Kullanıcı: Peki\nDeniz:"));
    }

    /// Gerçek ajanla bir soru: cargo test --lib chat::tests::sor -- --ignored --nocapture
    #[test]
    #[ignore]
    fn sor() {
        let mut c = Chat::default();
        for q in ["Hadi benimle top oyna", "Az önce ne oynayalım dedim?"] {
            c.ask("Deniz", Nature::Plain, 15, "ayakta duruyor", q);
            let start = Instant::now();
            let r = loop {
                if let Some(r) = c.poll() {
                    break r;
                }
                assert!(start.elapsed() < TIMEOUT + Duration::from_secs(5));
                std::thread::sleep(Duration::from_millis(50));
            };
            println!("{:?} {:?} {}", start.elapsed(), r.deed, r.text);
            assert!(!r.failed);
        }
    }
}
