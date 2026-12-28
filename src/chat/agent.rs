//! Sohbetin bağlandığı komut satırı araçları: Claude Code, Codex ve Antigravity.
//! Şifre ve anahtar buradan hiç geçmez; her araç kendi açık oturumunu kullanır.

use std::io::{Read, Write};
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
#[cfg(windows)]
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
pub(super) const TIMEOUT: Duration = Duration::from_secs(45);
const CHECK: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    #[default]
    Claude,
    Codex,
    Antigravity,
}

impl Provider {
    pub const ALL: [Provider; 3] = [Provider::Claude, Provider::Codex, Provider::Antigravity];

    pub fn name(self) -> &'static str {
        match self {
            Provider::Claude => "Claude",
            Provider::Codex => "Codex",
            Provider::Antigravity => "Antigravity",
        }
    }

    fn login(self) -> &'static [&'static str] {
        match self {
            Provider::Claude => &["auth", "login"],
            Provider::Codex | Provider::Antigravity => &["login"],
        }
    }

    fn status(self) -> &'static [&'static str] {
        match self {
            Provider::Claude => &["auth", "status"],
            Provider::Codex => &["login", "status"],
            Provider::Antigravity => &["login", "--status"],
        }
    }
}

/// Neden cevap alınamadı.
#[derive(Clone, Debug, PartialEq)]
pub enum Trouble {
    Missing,
    SignedOut,
    Limit,
    /// Araç gereken seçenekleri tanımıyor.
    Old,
    Late,
    Odd,
    Broken(String),
}

impl Trouble {
    pub fn text(&self, p: Provider) -> String {
        let name = p.name();
        match self {
            Trouble::Missing => match p {
                Provider::Claude => "Claude Code bu bilgisayarda bulunamadı. Claude uygulamasını bir kez aç, sonra yeniden dene.".into(),
                Provider::Codex => "Codex bu bilgisayarda bulunamadı. Codex uygulamasını kur, sonra yeniden dene.".into(),
                Provider::Antigravity => "Antigravity'nin komut satırı aracı (agy) bulunamadı. Uygulaması tek başına yetmiyor; kurulumu README'de.".into(),
            },
            Trouble::SignedOut if cfg!(windows) => format!("{name} hesabın bağlı değil. Bağlamak için oka basıp {name} seçeneğine yeniden bas."),
            Trouble::SignedOut => format!("{name} hesabın bağlı değil. Uçbirimde şunu çalıştır: {}", login_line(p)),
            Trouble::Limit => format!("{name} kotan doldu. Yenilenince yine konuşuruz."),
            Trouble::Old => format!("{name} sürümün eski görünüyor. Güncelle, sonra yeniden yaz."),
            Trouble::Late => "Cevap çok gecikti. İnternetini kontrol edip bir daha dene.".into(),
            Trouble::Odd => format!("{name} cevap veremedi. Biraz sonra yeniden yaz."),
            Trouble::Broken(why) => format!("{name} açılamadı: {why}"),
        }
    }
}

fn login_line(p: Provider) -> String {
    let tool = match p {
        Provider::Claude => "claude",
        Provider::Codex => "codex",
        Provider::Antigravity => "agy",
    };
    format!("{tool} {}", p.login().join(" "))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Account {
    Missing,
    SignedOut,
    Ready,
    /// Araç var ama durumunu söylemedi.
    Unknown,
}

struct Output {
    ok: bool,
    out: Vec<u8>,
    err: Vec<u8>,
}

/// Bir soruyu araçsız ve kayıtsız sorar.
pub fn ask(p: Provider, system: &str, prompt: &str) -> Result<String, Trouble> {
    let exe = exe(p).ok_or(Trouble::Missing)?;
    let dir = workdir()?;
    let mut cmd = command(p, &exe, &dir);
    match p {
        Provider::Claude => {
            cmd.args(["-p", "--model", "haiku", "--output-format", "json", "--tools", ""])
                .args(["--strict-mcp-config", "--setting-sources", ""])
                .args(["--disable-slash-commands", "--no-session-persistence"])
                .args(["--system-prompt", system]);
            claude_reply(&run(cmd, prompt, TIMEOUT)?)
        }
        Provider::Codex => {
            cmd.args(["exec", "--json", "--ephemeral", "--ignore-user-config", "--ignore-rules"])
                .args(["--skip-git-repo-check", "--sandbox", "read-only", "--color", "never", "-C"])
                .arg(&dir);
            for (key, value) in CODEX {
                cmd.args(["-c", &format!("{key}={value}")]);
            }
            cmd.arg("-");
            codex_reply(&run(cmd, &format!("{system}\n\n{prompt}"), TIMEOUT)?)
        }
        Provider::Antigravity => {
            let rules = dir.join("antigravity.json");
            std::fs::write(&rules, ANTIGRAVITY).map_err(|e| Trouble::Broken(e.to_string()))?;
            cmd.args(["-p", &format!("{system}\n\n{prompt}"), "--output-format", "json", "--sandbox"])
                .args(["--disable-slash-commands", "--print-timeout", "45s", "--settings"])
                .arg(rules);
            antigravity_reply(&run(cmd, "", TIMEOUT)?)
        }
    }
}

/// Yalnız konuşur: komut, dosya, tarayıcı ve eklenti araçları kapalıdır.
const CODEX: [(&str, &str); 13] = [
    ("approval_policy", "\"never\""),
    ("model_reasoning_effort", "\"low\""),
    ("web_search", "\"disabled\""),
    ("features.shell_tool", "false"),
    ("features.unified_exec", "false"),
    ("features.hooks", "false"),
    ("features.apps", "false"),
    ("features.plugins", "false"),
    ("features.multi_agent", "false"),
    ("features.image_generation", "false"),
    ("features.view_image", "false"),
    ("features.browser_use", "false"),
    ("features.computer_use", "false"),
];

const ANTIGRAVITY: &str = r#"{"permissions":{"deny":["command(*)","read_file(*)","write_file(*)","read_url(*)","execute_url(*)","download_url(*)","mcp(*)"]}}"#;

/// Aracın hesabı bağlı mı; yalnız durumu sorar.
pub fn account(p: Provider) -> Account {
    let Some(exe) = exe(p) else { return Account::Missing };
    let Ok(dir) = workdir() else { return Account::Unknown };
    let mut cmd = command(p, &exe, &dir);
    cmd.args(p.status());
    run(cmd, "", CHECK).map_or(Account::Unknown, |o| judge(p, &o))
}

fn judge(p: Provider, o: &Output) -> Account {
    let known = match p {
        Provider::Claude => serde_json::from_slice::<Value>(&o.out).ok().and_then(|v| v["loggedIn"].as_bool()),
        Provider::Codex | Provider::Antigravity => Some(o.ok),
    };
    match known {
        Some(true) => Account::Ready,
        Some(false) => Account::SignedOut,
        None => Account::Unknown,
    }
}

/// Aracın kendi giriş ekranını ayrı pencerede açar; girişi kullanıcı orada yapar.
#[cfg(windows)]
pub fn login(p: Provider) -> Result<(), Trouble> {
    let exe = exe(p).ok_or(Trouble::Missing)?;
    let mut cmd = command(p, &exe, &workdir()?);
    cmd.args(p.login()).creation_flags(CREATE_NEW_CONSOLE);
    cmd.spawn().map(drop).map_err(|e| Trouble::Broken(e.to_string()))
}

/// Hangi uçbirimin kurulu olduğu bilinmez; komutu kullanıcı yazar.
#[cfg(not(windows))]
pub fn login(_: Provider) -> Result<(), Trouble> {
    Err(Trouble::SignedOut)
}

/// Boş klasörde çalışır; hiçbir projenin ayarı veya notu karışmaz.
fn workdir() -> Result<PathBuf, Trouble> {
    let dir = std::env::temp_dir().join("chibit-sohbet");
    std::fs::create_dir_all(&dir).map_err(|e| Trouble::Broken(e.to_string()))?;
    Ok(dir)
}

fn command(p: Provider, exe: &Path, dir: &Path) -> Command {
    let mut cmd = Command::new(exe);
    cmd.current_dir(dir);
    for (key, _) in std::env::vars_os() {
        if foreign(p, &key.to_string_lossy().to_uppercase()) {
            cmd.env_remove(&key);
        }
    }
    cmd
}

/// Hesap yerine başka bir anahtarın kullanılmasına yol açan değişkenler.
fn foreign(p: Provider, key: &str) -> bool {
    match p {
        Provider::Claude => key != "CLAUDE_CONFIG_DIR" && (key.starts_with("CLAUDE") || key.starts_with("ANTHROPIC")),
        Provider::Codex => key != "CODEX_HOME" && (key.starts_with("CODEX_") || key.starts_with("OPENAI_")),
        Provider::Antigravity => matches!(key, "GEMINI_API_KEY" | "GOOGLE_API_KEY"),
    }
}

fn run(mut cmd: Command, input: &str, limit: Duration) -> Result<Output, Trouble> {
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let mut child = cmd.spawn().map_err(|e| Trouble::Broken(e.to_string()))?;
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());
    if let Some(mut stdin) = child.stdin.take() {
        let input = input.to_owned();
        std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    }
    let start = Instant::now();
    let ok = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(40)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Trouble::Late);
            }
        }
    };
    Ok(Output { ok, out: out.join().unwrap_or_default(), err: err.join().unwrap_or_default() })
}

fn drain<R: Read + Send + 'static>(pipe: Option<R>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut out = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut out);
        }
        out
    })
}

/// Aracın kendi hata yazısından nedeni çıkarır.
fn why(text: &str) -> Trouble {
    let low = text.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| low.contains(w));
    if has(&["limit", "quota", "credits", "429"]) {
        Trouble::Limit
    } else if has(&["unexpected argument", "unknown option", "unknown flag", "unrecognized"]) {
        Trouble::Old
    } else if has(&["log in", "login", "logged out", "sign in", "auth", "401"]) {
        Trouble::SignedOut
    } else {
        Trouble::Odd
    }
}

fn claude_reply(o: &Output) -> Result<String, Trouble> {
    let Ok(v) = serde_json::from_slice::<Value>(&o.out) else {
        return Err(why(&String::from_utf8_lossy(&o.err)));
    };
    let text = v["result"].as_str().unwrap_or_default();
    if v["is_error"].as_bool() != Some(true) && !text.is_empty() {
        return Ok(text.into());
    }
    Err(why(text))
}

/// Satır satır olay yazar; cevap son iletidir, ara iletiler söylenmez.
fn codex_reply(o: &Output) -> Result<String, Trouble> {
    let (mut said, mut trouble) = (None, None);
    for v in o.out.split(|b| *b == b'\n').filter_map(|l| serde_json::from_slice::<Value>(l).ok()) {
        let item = &v["item"];
        if v["type"] == "item.completed" && item["type"] == "agent_message" {
            said = item["text"].as_str().map(str::to_owned).or(said);
        } else if v["type"] == "turn.failed" {
            trouble = v["error"]["message"].as_str().map(str::to_owned);
        }
    }
    match (said, trouble) {
        (_, Some(text)) => Err(why(&text)),
        (Some(text), None) if o.ok && !text.trim().is_empty() => Ok(text),
        _ => Err(why(&String::from_utf8_lossy(&o.err))),
    }
}

fn antigravity_reply(o: &Output) -> Result<String, Trouble> {
    let Ok(v) = serde_json::from_slice::<Value>(&o.out) else {
        return Err(why(&String::from_utf8_lossy(&o.err)));
    };
    match v["response"].as_str() {
        Some(text) if o.ok && !text.trim().is_empty() => Ok(text.into()),
        _ => {
            let error = &v["error"];
            Err(why(error["message"].as_str().or(error.as_str()).unwrap_or_default()))
        }
    }
}

fn on_path(names: &[&str]) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|d| names.iter().map(|n| d.join(n)).find(|p| p.is_file()))
}

#[cfg(not(windows))]
fn exe(p: Provider) -> Option<PathBuf> {
    let (name, extra): (&str, &[&str]) = match p {
        Provider::Claude => ("claude", &[".local/bin/claude", ".claude/local/claude"]),
        Provider::Codex => ("codex", &[".local/bin/codex", ".npm-global/bin/codex"]),
        Provider::Antigravity => ("agy", &[".local/bin/agy"]),
    };
    // Uygulama menüsünden açılınca kabuğun PATH ekleri gelmez.
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    on_path(&[name]).or_else(|| extra.iter().map(|e| home.join(e)).find(|p| p.is_file()))
}

#[cfg(windows)]
fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

#[cfg(windows)]
fn exe(p: Provider) -> Option<PathBuf> {
    let file = |base: &str, rest: &str| var(base).map(|d| d.join(rest)).filter(|p| p.is_file());
    match p {
        // Komut satırı kurulumu PATH'e eklenmemiş olabilir.
        Provider::Claude => on_path(&["claude.exe"])
            .or_else(|| file("USERPROFILE", ".local/bin/claude.exe"))
            .or_else(claude_app),
        Provider::Codex => on_path(&["codex.exe", "codex.cmd"])
            .or_else(|| file("APPDATA", "npm/codex.cmd"))
            .or_else(codex_app),
        Provider::Antigravity => on_path(&["agy.exe"]).or_else(|| file("LOCALAPPDATA", "agy/bin/agy.exe")),
    }
}

/// Masaüstü uygulamasının indirdiği en yeni Claude Code; sürüme ve kuruluma göre yeri değişir.
#[cfg(windows)]
fn claude_app() -> Option<PathBuf> {
    let children = |dir: PathBuf| std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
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

/// Microsoft Store'dan kurulan Codex uygulamasının içindeki komut satırı aracı.
#[cfg(windows)]
fn codex_app() -> Option<PathBuf> {
    use windows::Win32::Storage::Packaging::Appx::{GetPackagePathByFullName, GetPackagesByPackageFamily};
    use windows::core::{PCWSTR, PWSTR, w};
    let family = w!("OpenAI.Codex_2p2nqsd0c76g0");
    let (mut count, mut len) = (0u32, 0u32);
    // İlk çağrı yalnız gereken yeri söyler.
    unsafe {
        let _ = GetPackagesByPackageFamily(family, &mut count, None, &mut len, None);
    }
    if count == 0 || len == 0 {
        return None;
    }
    let (mut names, mut text) = (vec![PWSTR::null(); count as usize], vec![0u16; len as usize]);
    let got = unsafe {
        GetPackagesByPackageFamily(family, &mut count, Some(names.as_mut_ptr()), &mut len, Some(PWSTR(text.as_mut_ptr())))
    };
    if got.is_err() {
        return None;
    }
    names.truncate(count as usize);
    names.iter().find_map(|name| {
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        let got = unsafe { GetPackagePathByFullName(PCWSTR(name.0), &mut len, Some(PWSTR(path.as_mut_ptr()))) };
        let end = path.iter().position(|c| *c == 0)?;
        let root = PathBuf::from(String::from_utf16(&path[..end]).ok()?);
        Some(root.join("app/resources/codex.exe")).filter(|p| got.is_ok() && p.is_file())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(ok: bool, out: &str, err: &str) -> Output {
        Output { ok, out: out.into(), err: err.into() }
    }

    #[test]
    fn claude_reply_and_errors() {
        assert_eq!(claude_reply(&output(true, r#"{"is_error":false,"result":"Selam"}"#, "")), Ok("Selam".into()));
        let fails = |text: &str| claude_reply(&output(false, &format!(r#"{{"is_error":true,"result":"{text}"}}"#), ""));
        assert_eq!(fails("Please log in"), Err(Trouble::SignedOut));
        assert_eq!(fails("usage limit reached"), Err(Trouble::Limit));
        assert_eq!(claude_reply(&output(false, "bozuk", "error: unknown option '--tools'")), Err(Trouble::Old));
    }

    #[test]
    fn codex_says_only_its_last_message() {
        let talk = concat!(
            r#"{"type":"thread.started","thread_id":"1"}"#, "\n",
            r#"{"type":"item.completed","item":{"id":"0","type":"agent_message","text":"Bakıyorum."}}"#, "\r\n",
            r#"{"type":"item.completed","item":{"id":"1","type":"tool_call","tool":"exec"}}"#, "\n",
            r#"{"type":"item.completed","item":{"id":"2","type":"agent_message","text":"[top] Hadi!"}}"#, "\n",
            r#"{"type":"turn.completed","usage":{}}"#, "\n",
        );
        assert_eq!(codex_reply(&output(true, talk, "Warning: deprecated")), Ok("[top] Hadi!".into()));
        let failed = r#"{"type":"turn.failed","error":{"message":"You've hit your usage limit."}}"#;
        assert_eq!(codex_reply(&output(false, failed, "")), Err(Trouble::Limit));
        assert_eq!(codex_reply(&output(false, "", "Not logged in. Run codex login")), Err(Trouble::SignedOut));
        assert_eq!(codex_reply(&output(false, "", "error: unexpected argument '--ephemeral' found")), Err(Trouble::Old));
    }

    #[test]
    fn antigravity_reply_and_errors() {
        assert_eq!(antigravity_reply(&output(true, r#"{"status":"SUCCESS","response":"Selam"}"#, "")), Ok("Selam".into()));
        assert_eq!(antigravity_reply(&output(false, r#"{"status":"ERROR","error":"quota exceeded"}"#, "")), Err(Trouble::Limit));
        assert_eq!(antigravity_reply(&output(false, "", "authentication required")), Err(Trouble::SignedOut));
        assert!(serde_json::from_str::<Value>(ANTIGRAVITY).is_ok());
    }

    #[test]
    fn account_state_is_read() {
        let claude = |s: &str| judge(Provider::Claude, &output(true, s, ""));
        assert_eq!(claude(r#"{"loggedIn":true}"#), Account::Ready);
        assert_eq!(claude(r#"{"loggedIn":false}"#), Account::SignedOut);
        assert_eq!(claude("eski sürüm"), Account::Unknown);
        assert_eq!(judge(Provider::Codex, &output(false, "", "Not logged in")), Account::SignedOut);
    }

    #[test]
    fn keys_from_the_environment_are_not_used() {
        assert!(foreign(Provider::Claude, "ANTHROPIC_API_KEY") && !foreign(Provider::Claude, "CLAUDE_CONFIG_DIR"));
        assert!(foreign(Provider::Codex, "OPENAI_API_KEY") && !foreign(Provider::Codex, "CODEX_HOME"));
        assert!(foreign(Provider::Antigravity, "GEMINI_API_KEY"));
        for p in Provider::ALL {
            assert!(!foreign(p, "PATH") && !foreign(p, "HOME") && !foreign(p, "USERPROFILE"));
        }
    }

    #[test]
    fn a_silent_tool_is_stopped() {
        let mut cmd = if cfg!(windows) { Command::new("ping") } else { Command::new("sleep") };
        cmd.args(if cfg!(windows) { &["-n", "20", "127.0.0.1"][..] } else { &["20"][..] });
        let start = Instant::now();
        assert_eq!(run(cmd, "", Duration::from_millis(300)).err(), Some(Trouble::Late));
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    /// Bu bilgisayardaki araçlar: cargo test --lib agent::tests::hesaplar -- --ignored --nocapture
    #[test]
    #[ignore]
    fn hesaplar() {
        for p in Provider::ALL {
            println!("{}: {:?} {:?}", p.name(), exe(p).is_some(), account(p));
        }
    }
}
