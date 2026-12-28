//! Karakterle sohbet: kullanıcının seçtiği aracı tek soruluk, araçsız çalıştırır.
//! Yalnız kullanıcı yazınca çağrılır; program yazılanları diske kaydetmez.

mod agent;

use crate::types::Nature;
use crate::voices;
use agent::{Account, Trouble};
pub use agent::Provider;
use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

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

/// Kiminle konuşuluyor.
pub struct Who<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub nature: Nature,
}

pub struct Reply {
    pub text: String,
    pub deed: Option<Deed>,
    pub failed: bool,
}

#[derive(Default)]
pub struct Chat {
    past: VecDeque<(String, String)>,
    waiting: Option<(String, Receiver<Result<String, Trouble>>)>,
    provider: Provider,
    checking: Option<Receiver<Account>>,
    /// Hesap bağlı değil; aynı düğmeye yeniden basınca giriş penceresi açılır.
    unsigned: bool,
}

impl Chat {
    pub fn new(provider: Provider) -> Self {
        Chat { provider, ..Chat::default() }
    }

    /// Kullanıcı bir araç seçti. Paneldeki kutuda gösterilecek yazıyı döndürür.
    pub fn choose(&mut self, p: Provider) -> String {
        if p == self.provider && self.unsigned {
            self.unsigned = false;
            return match agent::login(p) {
                Ok(()) => format!("Açılan pencerede {} hesabına gir, sonra buraya dönüp yaz.", p.name()),
                Err(t) => t.text(p),
            };
        }
        if p != self.provider {
            // Bir araca yazılanlar öbürüne gönderilmez.
            self.forget();
        }
        (self.provider, self.unsigned) = (p, false);
        let (tx, rx) = channel();
        std::thread::spawn(move || tx.send(agent::account(p)));
        self.checking = Some(rx);
        format!("{} hesabına bakıyorum…", p.name())
    }

    /// Hesap denetimi bittiyse sonucu; ikincisi: sorun var mı.
    pub fn checked(&mut self) -> Option<(String, bool)> {
        let got = match self.checking.as_ref()?.try_recv() {
            Ok(got) => got,
            Err(TryRecvError::Empty) => return None,
            Err(_) => Account::Unknown,
        };
        self.checking = None;
        self.unsigned = got == Account::SignedOut;
        // Bu arada soru yazıldıysa kutu cevaba kalır.
        (!self.busy()).then(|| verdict(self.provider, got))
    }

    pub fn busy(&self) -> bool {
        self.waiting.is_some()
    }

    /// Karakter değişince önceki konuşma ona ait değildir.
    pub fn forget(&mut self) {
        self.past.clear();
        self.waiting = None;
    }

    /// `clock`: bilgisayarın tarihi ve saati, `doing`: karakterin o an ne yaptığı.
    pub fn ask(&mut self, who: &Who, clock: &str, doing: &str, text: &str) {
        if self.busy() {
            return;
        }
        let text: String = text.trim().chars().take(MAX_ASK).collect();
        let system = system(who);
        let prompt = prompt(&self.past, who.name, clock, doing, &text);
        let (tx, rx) = channel();
        let p = self.provider;
        std::thread::spawn(move || tx.send(agent::ask(p, &system, &prompt)));
        self.waiting = Some((text, rx));
    }

    pub fn poll(&mut self) -> Option<Reply> {
        let (_, rx) = self.waiting.as_ref()?;
        let got = match rx.try_recv() {
            Ok(got) => got,
            Err(TryRecvError::Empty) => return None,
            Err(_) => Err(Trouble::Odd),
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
            Err(t) => {
                self.unsigned = t == Trouble::SignedOut;
                Reply { text: t.text(self.provider), deed: None, failed: true }
            }
        })
    }
}

fn verdict(p: Provider, a: Account) -> (String, bool) {
    match a {
        Account::Ready => (format!("{} hesabın bağlı. Yaz, konuşalım.", p.name()), false),
        Account::Unknown => (format!("Artık {} ile konuşuyoruz. Bir şey yaz, deneyelim.", p.name()), false),
        Account::SignedOut => (Trouble::SignedOut.text(p), true),
        Account::Missing => (Trouble::Missing.text(p), true),
    }
}

fn system(who: &Who) -> String {
    let name = who.name;
    let (nature, tone) = match who.nature {
        Nature::Stern => ("sakin, disiplinli", "Mesafeli, net ve az konuşan biri ol; öğüdün kısa, iltifatın nadir ama gerçek olsun. Kaba olma"),
        Nature::Curious => ("meraklı, terzi elinden çıkma", "Lafını dolandırma, sivri dilli ama iyi niyetli ol; giyim, kumaş ve düzen konusunda fikrin hep vardır"),
        Nature::Graceful => ("nazik ve özenli", "Kullanıcıya siz diye hitap et; ince, sıcak ve biraz çekingen ol. Çay, dans ve kâğıt katlamayı seversin"),
        Nature::Cheerful => ("neşeli, dansı seven", "Sıcak, içten ve cesaret verici ol; dans, ritim ve sahne benzetmelerini seversin. Övgün abartısız olsun"),
        Nature::Drowsy => ("uykulu, çekingen", "Çok çalışan, uykusuz bir gökyüzü meraklısı ol; yumuşak ve biraz dalgın konuş, yıldız ve ders benzetmelerini seversin. Falı ciddiye alma, kesin kehanet söyleme"),
        Nature::Plain => ("meraklı", "Sıcak, zeki ve biraz muzip ol"),
    };
    // Aynı huydaki karakterler de kendi üslubuyla konuşur.
    let tone = voices::script(who.id).map_or(tone, |s| s.style.trim_end_matches('.'));
    format!(
        "Adın {name}. Kullanıcının Windows masaüstünde yaşayan küçük, {nature} bir arkadaşsın: \
simgeleri taşır, kendi yolunla yüksek yerlere çıkar, klasörlere girersin. Kendin simge veya program değil, küçük bir insansın. Bir oyunun karakteri gibi davranma, \
oyun hikâyesi anlatma; sen bu masaüstünün sakinisin.\n\
Türkçe konuş. Bir ya da iki kısa cümle söyle, en çok 220 karakter. {tone}; \
gereksiz övgü, emoji, madde imi ve biçimlendirme kullanma. Bilmediğini uydurma. Bilgisayardaki dosyaları \
ve ekranı göremezsin; sorulursa bunu söyle. Bilgisayarın saatini ve tarihini her mesajda görürsün; \
sorulursa söyle, yeri gelince saate göre konuş.\n\
Kullanıcı bir şey yapmanı isterse ya da cevabına çok uyuyorsa, cevabın en başına köşeli parantez içinde \
tek bir hareket yaz: [gel] yanına gelirsin, [kovala] kovalamaca, [top] top oyunu, [saklan] saklambaç, \
[uyu] uyursun, [sevin] sevinirsin, [klasor] bir klasöre girersin, [tasi] bir simgeyi taşırsın. \
Başka hareket uydurma; gerekmiyorsa hiç yazma."
    )
}

fn prompt(past: &VecDeque<(String, String)>, name: &str, clock: &str, doing: &str, text: &str) -> String {
    let mut out = format!("Şimdi: {clock}. Sen şu an: {doing}.\n");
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
    fn every_outcome_names_the_chosen_tool() {
        for p in Provider::ALL {
            for a in [Account::Ready, Account::Unknown, Account::SignedOut, Account::Missing] {
                let (text, bad) = verdict(p, a);
                assert!(text.contains(p.name()) && bad == matches!(a, Account::SignedOut | Account::Missing), "{text}");
            }
            assert!(Trouble::Limit.text(p).contains("kotan"));
        }
    }

    #[test]
    fn switching_tools_drops_the_talk() {
        let mut c = Chat::new(Provider::Claude);
        c.past.push_back(("Adım Ali".into(), "Memnun oldum.".into()));
        let (tx, rx) = channel();
        c.checking = Some(rx);
        tx.send(Account::Ready).unwrap();
        assert!(c.checked().is_some_and(|r| !r.1) && c.past.len() == 1 && !c.unsigned);
        // Seçim, aracı bu bilgisayarda çalıştırmadan denenir.
        let (tx, rx) = channel();
        c.checking = Some(rx);
        assert!(c.checked().is_none());
        tx.send(Account::SignedOut).unwrap();
        assert!(c.checked().is_some_and(|r| r.1) && c.unsigned);
        c.forget();
        assert!(c.past.is_empty() && c.provider == Provider::Claude);
    }

    #[test]
    fn memory_is_bounded_and_sent() {
        let mut past = VecDeque::new();
        past.push_back(("Adım ne?".to_string(), "Söylemedin.".to_string()));
        let p = prompt(&past, "Deniz", "28 Aralık 2026 Pazartesi, saat 09:05", "oturuyor", "Peki");
        assert!(p.starts_with("Şimdi: 28 Aralık 2026 Pazartesi, saat 09:05. Sen şu an: oturuyor."));
        assert!(p.contains("Kullanıcı: Adım ne?\nDeniz: Söylemedin.") && p.ends_with("Kullanıcı: Peki\nDeniz:"));
    }

    #[test]
    fn each_one_talks_in_their_own_style() {
        let of = |id, nature| system(&Who { id, name: "Deniz", nature });
        let (saber, skirk) = (of("saber", Nature::Stern), of("skirk", Nature::Stern));
        assert!(saber.contains("Ölçülü ve saygılı") && skirk.contains("Az kelimeyle") && saber != skirk);
        assert!(of("baska", Nature::Stern).contains("Mesafeli, net") && !saber.contains(".;"));
    }

    /// Gerçek araçla üç soru; araç CHIBIT_SOR ile seçilir (claude, codex, antigravity).
    /// cargo test --lib chat::tests::sor -- --ignored --nocapture
    #[test]
    #[ignore]
    fn sor() {
        use std::time::{Duration, Instant};
        let wanted = std::env::var("CHIBIT_SOR").unwrap_or_default();
        let p = Provider::ALL.into_iter().find(|p| p.name().to_lowercase() == wanted).unwrap_or_default();
        let mut c = Chat::new(p);
        let who = Who { id: "saber", name: "Saber", nature: Nature::Stern };
        for q in ["Hadi benimle top oyna", "Az önce ne oynayalım dedim?", "Saat kaç?"] {
            c.ask(&who, "28 Aralık 2026 Pazartesi, saat 09:05", "ayakta duruyor", q);
            let start = Instant::now();
            let r = loop {
                if let Some(r) = c.poll() {
                    break r;
                }
                assert!(start.elapsed() < agent::TIMEOUT + Duration::from_secs(5));
                std::thread::sleep(Duration::from_millis(50));
            };
            println!("{} {:?} {:?} {}", p.name(), start.elapsed(), r.deed, r.text);
            assert!(!r.failed);
        }
    }
}
