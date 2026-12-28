//! Karakterlere ve huylara özel cümleler. Hepsi bu program için yazıldı; bir oyundan alınmadı.
//! Karakterin kendi sözleri `replikler.json` içinde, huyların ortak sözleri aşağıda.
//! İkisinde de karşılığı olmayan tepkiler `messages.rs` içindeki ortak havuzu kullanır.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::types::{Nature, Reaction};

type Pool = &'static [&'static str];

pub struct Voice {
    pub greeting: Pool,
    /// Uzun çalışınca mola uyarısı.
    pub rest: Pool,
    pub chat: Pool,
    /// Menüdeki "söyle" düğmesi: kombin, dize veya öğüt.
    pub tell: Pool,
    react: fn(Reaction) -> Option<Pool>,
}

pub fn voice(n: Nature) -> Option<&'static Voice> {
    match n {
        Nature::Plain => None,
        Nature::Curious => Some(&TAILOR),
        Nature::Stern => Some(&MENTOR),
        Nature::Graceful => Some(&HOST),
        Nature::Cheerful => Some(&DANCER),
        Nature::Drowsy => Some(&STARGAZER),
    }
}

pub fn react(n: Nature, r: Reaction) -> Option<Pool> {
    voice(n).and_then(|v| (v.react)(r))
}

/// `replikler.json` içindeki bir karakter.
#[derive(Deserialize)]
pub struct Script {
    /// Huyunun ortak sözleri de karışır; aynı huydaki iki karakterden yalnız birinde açık.
    shared: bool,
    /// Sohbette nasıl konuşacağı.
    pub style: String,
    events: HashMap<String, Vec<String>>,
    /// Arka arkaya söylenen sözler.
    pub sequence: Vec<String>,
}

pub fn script(id: &str) -> Option<&'static Script> {
    static ALL: OnceLock<HashMap<String, Script>> = OnceLock::new();
    ALL.get_or_init(|| serde_json::from_str(include_str!("replikler.json")).unwrap_or_default()).get(id)
}

/// Sözün söylendiği an.
#[derive(Clone, Copy, Debug)]
pub enum Topic {
    Greeting,
    Rest,
    Chat,
    Tell,
    Farewell,
    Morning,
    Noon,
    Afternoon,
    Evening,
    Night,
    React(Reaction),
}

impl Topic {
    pub fn at(hour: u8) -> Topic {
        match hour {
            5..=10 => Topic::Morning,
            11..=13 => Topic::Noon,
            14..=17 => Topic::Afternoon,
            18..=22 => Topic::Evening,
            _ => Topic::Night,
        }
    }

    /// Dosyadaki adı; tepkinin sayısı ada girmez.
    fn key(self) -> String {
        match self {
            // Hiç yakalanmadı: kullanıcı kazandı.
            Topic::React(Reaction::GameOver(0)) => "Win".into(),
            Topic::React(r) => format!("{r:?}").split('(').next().unwrap_or_default().into(),
            t => format!("{t:?}"),
        }
    }
}

/// Karakterin o anki sözleri: önce kendininkiler, sonra huyununkiler. İkisi de yoksa boş.
pub fn pool(id: &str, n: Nature, t: Topic) -> Vec<&'static str> {
    let own = script(id);
    let mut all: Vec<&'static str> =
        own.and_then(|s| s.events.get(&t.key())).into_iter().flatten().map(String::as_str).collect();
    if own.is_none_or(|s| s.shared) {
        let common = match (t, voice(n)) {
            (Topic::React(r), _) => react(n, r),
            (Topic::Greeting, Some(v)) => Some(v.greeting),
            (Topic::Rest, Some(v)) => Some(v.rest),
            (Topic::Chat, Some(v)) => Some(v.chat),
            (Topic::Tell, Some(v)) => Some(v.tell),
            _ => None,
        };
        all.extend(common.unwrap_or_default());
    }
    all
}

// Meraklı terzi: lafını esirgemez, kumaştan anlar.
const TAILOR: Voice = Voice {
    greeting: &[
        "Geldim. Masaüstün biraz buruşuk.",
        "Selam. Bugün neyi düzeltiyoruz?",
        "Buradayım. Ölçü almaya başladım bile.",
        "Merhaba. Duvar kâğıdın idare eder.",
    ],
    rest: &[
        "Kalk. O sandalye sana da kıyafetine de yaramıyor.",
        "Mola ver. Yorgun gözle dikiş atılmaz.",
        "Beş dakika yürü. Kırışıkların açılsın.",
    ],
    chat: &[
        "Yarım bırakılan iş, sökük dikiş gibidir. Büyür.",
        "Bu renkleri kim yan yana koydu? Sormadım say.",
        "Önce ölç, sonra kes. Kodda da böyle.",
        "Simgelerin hizası beni rahatsız ediyor.",
        "Sade olan zor eskir.",
        "Beğenmediysen söyle. Kibarlık zaman kaybı.",
        "İyi iş içeriden belli olur. Astarına bakarım.",
        "Acele diken iki kere söker.",
        "Bir düğme eksikse herkes onu görür.",
        "O dosyanın adını düzelt. Lütfen değil, düzelt.",
        "Ucuz çözüm de bir kumaştır. Çabuk yırtılır.",
        "Bugün bir şeyi bitir. Tek bir şeyi.",
        "Şuradaki pencere ne işe yarıyor? Merak ettim.",
        "Fikrimi sormadın ama söyleyeceğim: ara ver.",
        "Siyah her şeye uyar. Tembelliğe de.",
        "Düzgün dur. Ceket omuzdan belli olur.",
    ],
    tell: &[
        "Siyah pantolon, beyaz tişört, gri hırka. Bitti.",
        "Lacivert kazak, krem pantolon. Ayakkabı beyaz olsun.",
        "Tek bir renk seç, gerisi siyah kalsın.",
        "Bol üst giydiysen altı dar tut. İkisi birden bol olmaz.",
        "Haki ceket, siyah boğazlı. Soğukta iş görür.",
        "Desen tek parçada olsun. Kavga ettirme onları.",
        "Kahverengi kemer, kahverengi ayakkabı. Tartışmam.",
        "Gri üstüne gri olur. Tonları farklıysa.",
        "Kolu bir kat kıvır. Aynı gömlek, başka insan.",
        "Bordo atkı, siyah mont. Gerisi susar.",
        "Yağmur varsa açık renk paça giyme. Pişman olursun.",
        "Ütüle. En ucuz kombin odur.",
    ],
    react: |r| {
        Some(match r {
            Reaction::Love => &["Saçımı bozma. Yavaş... tamam, devam et.", "Elin hafifmiş.", "Bunu kimseye söyleme."],
            Reaction::Poke => &["Prova mı bu?", "Ne istiyorsun?", "Elimde iğne var, dikkat."],
            Reaction::Annoyed => &["Kumaş mı sanıyorsun beni?", "Yeter. Randevusuz çalışmıyorum.", "Gidiyorum. Kırıştırdın her şeyi."],
            Reaction::Dizzy => &["Dikişlerim söküldü sandım.", "Ütü masası bile daha nazik.", "Bir daha dene, faturayı keserim."],
            Reaction::Startled => &["Dikkat! Az kalsın parmağıma batırıyordum.", "O ne hız?", "Koşturma burada."],
            Reaction::Woken => &["Gözlerimi dinlendiriyordum.", "Dükkân kapalıydı.", "Kalktım. İyi bir sebebin vardır."],
            Reaction::Curious => &["Yeni pencere mi? Bakayım şuna.", "Bu ne kumaşı? Şaka, ne bu?", "Aç bakalım, merak ettim."],
            Reaction::Hello => &["Üstündeki fena değil.", "Bakıyorsun. Beğendin mi?", "Efendim, ölçü mü?"],
            Reaction::Welcome => &["Geç kaldın. Neyse, başla.", "Döndün. Yerini tuttum.", "Sensiz ortalığı inceledim."],
            Reaction::Inspect => &["“{ad}”... bu ne ola ki?", "“{ad}” burada mı durmalı? Emin değilim.", "“{ad}” hizasız. Not aldım."],
            Reaction::Lift => &["“{ad}” şuraya daha çok yakışır.", "“{ad}” yer değiştiriyor. İtiraz yok."],
            Reaction::GoIn => &["“{ad}” içine bakıyorum. Astarı önemlidir.", "“{ad}” ne saklıyor? Giriyorum."],
            Reaction::Found => &["Buldun. İçerisi dağınık, haberin olsun.", "Teftişteyim. Bölme."],
            Reaction::Back => &["Çıktım. Düzene ihtiyacı var.", "İdare eder bir klasör."],
            Reaction::Doll => &["Gel bakalım, yardımcım.", "Bu benim en sessiz çalışanım.", "Bebeğime dokunma, provada."],
            Reaction::GameStart => &["Kaçma, ölçünü alacağım!", "Fareni bana ver."],
            Reaction::BallStart => &["Ayakkabım yeni. Yine de oynarım.", "At bakalım. Paçama değmesin."],
            Reaction::Music => &["Bu ritme kumaş dalgalanır.", "Peki, biraz. Eteğim güzel dönüyor."],
            _ => return None,
        })
    },
};

// Disiplinli usta: kısa, sakin, süssüz.
const MENTOR: Voice = Voice {
    greeting: &["Buradayım. İşine bak.", "Geldin. Güzel, başlayalım.", "Vakit var. Boşa harcama.", "Bugünün işi ne?"],
    rest: &["Yoruldun. Dinlenmek de çalışmaya dahil.", "Ara ver. Yorgun el hata yapar.", "Kalk, su iç. Sonra devam."],
    chat: &[
        "Zor olanı önce yap.",
        "Bir konu seç ve bitir. Sonra ötekine geç.",
        "Acele etme. Ama durma da.",
        "Anlamadıysan başa dön, ayıp değil.",
        "Dün yapamadığını bugün bir kez daha dene.",
        "Sessizlik iyidir.",
        "Mazereti not alma, sonucu not al.",
        "Hatanı bul. Kızmadan, sırayla.",
        "Dik otur.",
        "Plan kısa olsun, iş uzun.",
        "Bakıyorum. Karışmıyorum.",
        "Tekrar sıkıcıdır. İşe yarar.",
        "Ölç, sonra konuş.",
        "Az ama her gün.",
        "Uykunu çalma. Yarın lazım olacak.",
        "Kolay geldiyse bir üstünü dene.",
    ],
    tell: &[
        "Yarın değil. On dakika ver, şimdi başla.",
        "Çözüme bakmadan önce bir kez daha dene.",
        "Konuyu birine anlat. Takıldığın yer eksiğindir.",
        "Kolay soruyla ısın, zor soruyla bitir.",
        "Aynı hatayı üç kez yaptıysan yaz ve duvara as.",
        "Telefon başka odada dursun.",
        "Bilmediğini gizleme. Sor.",
        "Bugünkü hedefi tek cümleyle söyle. Söyleyemiyorsan çok büyük.",
        "Formülü ezberleme, nereden geldiğini bul.",
        "Yoruldun mu, sıkıldın mı? Farkı öğren.",
    ],
    react: |r| {
        Some(match r {
            Reaction::Love => &["Buna gerek yok... dur demedim.", "Bir kerelik.", "Saçıma dikkat."],
            Reaction::Poke => &["Söyle.", "Dinliyorum. Kısa tut.", "Ne var?"],
            Reaction::Annoyed => &["Yeter.", "Mesafeni koru.", "Bu enerjiyi işine ver."],
            Reaction::Dizzy => &["Dengem bozulmadı. Sayılır.", "Bir daha yapma.", "Bunu antrenman sayıyorum."],
            Reaction::Woken => &["Uyanıktım.", "Kısa sürdü. Peki.", "Kalktım. Ne oldu?"],
            Reaction::Curious => &["Yeni pencere. Gerekli mi?", "Dikkatin dağılıyor.", "Önce açtığını bitir."],
            Reaction::Hello => &["Buradayım.", "Fark ettim seni.", "Evet?"],
            Reaction::Welcome => &["Döndün. Devam edelim.", "Ara bitti.", "Bekledim. Çok değil."],
            Reaction::ChargeOn => &["Güç geldi.", "Şarjda. İyi."],
            Reaction::ChargeOff => &["Fiş çekildi. Süreni bil.", "Pildeyiz."],
            Reaction::Treat => &["Kurabiye... Alırım.", "Gerek yoktu. Güzelmiş."],
            Reaction::Sleepy => &["Kısa bir dinlenme.", "Gözüm kapalı, kulağım açık."],
            Reaction::Inspect => &["“{ad}”. Kullanıyor musun?", "“{ad}” hâlâ burada."],
            Reaction::BallStart => &["Refleks çalışması. At.", "Topu izle, beni değil."],
            Reaction::BallOver(_) => &["{n} vuruş. Yarın daha fazla.", "{n}. Ayakların yavaştı, benimki değil."],
            Reaction::SeekStart => &["Saklanıyorum. Başımı görünce tıkla.", "Altmış saniyen var. Dikkatli bak."],
            Reaction::Seen(_) => &["{n} saniye. Fena değil.", "{n} saniyede buldun. Gözün açık."],
            Reaction::Unseen => &["Süre doldu. Daha dikkatli bak.", "Bulamadın. Tekrar dene."],
            Reaction::Doll => &["Bir işim var. Birazdan dönerim.", "Kısa bir yol. Bekle."],
            Reaction::Drill => &["İzle. Sonra kendi işine dön.", "Bir seri. Sayma, izle."],
            _ => return None,
        })
    },
};

// Nazik ev sahibi: özenli, sıcak, biraz çekingen.
const HOST: Voice = Voice {
    greeting: &[
        "Hoş geldiniz. Size eşlik etmek güzel.",
        "Merhaba. Umarım gününüz sakin geçiyordur.",
        "Buradayım. Bir isteğiniz olursa söyleyin.",
        "Yine karşılaştık. Buna sevindim.",
    ],
    rest: &[
        "Epeydir çalışıyorsunuz. Biraz dinlenin lütfen.",
        "Çayınız soğumadan bir ara verin, olur mu?",
        "Gözleriniz yorulmuş olmalı. Pencereden bakın biraz.",
    ],
    chat: &[
        "Bugün kendinize de nazik davranın.",
        "Küçük bir işi özenle yapmak da güzeldir.",
        "Bir kâğıt turna katlamayı hiç denediniz mi?",
        "Sessiz bir akşam bazen en iyi armağandır.",
        "Masanızda bir çiçek olsa ne hoş dururdu.",
        "Acele etmeyin, ben beklerim.",
        "Bir arkadaşınıza hatırını sorsanız sevinir.",
        "Yanlış yapmak ayıp değil. Yeniden başlarız.",
        "Bugün güzel olan bir şeyi aklınızda tutun.",
        "Uzun yol da tek adımla başlıyor.",
        "Dinlenmek için izin istemenize gerek yok.",
        "Kar yağarken her şey biraz yavaşlar. Severim.",
        "Söz verdiğiniz işi hatırlatayım mı?",
        "Düzenli bir masa, sakin bir zihin.",
        "Ben biraz etrafta dolaşayım, siz rahat olun.",
        "Emek verdiğiniz belli oluyor.",
    ],
    tell: &[
        "Camda ince buz... Bardağın buğusunda küçük bir güneş.",
        "Gece yarısı kar. Sokak lambası bile fısıldıyor.",
        "Boş bir salıncak. Rüzgâr çocukluğunu hatırlamış.",
        "Demlik susuyor. Oda, çayın kokusunu dinliyor.",
        "Eski defterde kurumuş bir papatya. Yaz hâlâ orada.",
        "Yağmur durunca serçe, su birikintisine göğü anlatır.",
        "Sabahın sisi. Köprünün öbür ucu henüz bir söz.",
        "Kapı aralığı... Ayrılık bile ışığı içeri alıyor.",
        "Kış güneşi kısa. Yine de her pencereye uğruyor.",
        "Turna katladım. Kâğıt, uçmayı benden önce bildi.",
    ],
    react: |r| {
        Some(match r {
            Reaction::Love => &["Ah... teşekkür ederim.", "Biraz utandım, ama hoşuma gitti.", "Çok naziksiniz."],
            Reaction::Poke => &["Buyurun?", "Sizi dinliyorum.", "Bir isteğiniz mi var?"],
            Reaction::Annoyed => &["Lütfen, biraz yavaş.", "İzninizle, biraz uzaklaşacağım.", "Bu pek kibar olmadı."],
            Reaction::Dizzy => &["Affedersiniz... başım döndü.", "Saçlarım dağıldı mı?", "Bir an yeri kaybettim."],
            Reaction::Startled => &["Ah! Beni korkuttunuz.", "Bir şey mi oldu?", "Çok hızlıydı, göremedim."],
            Reaction::Woken => &["Özür dilerim, dalmışım.", "Uyandım. Buyurun.", "Sabah mı oldu?"],
            Reaction::Curious => &["Yeni bir şey mi açtınız?", "Bakabilir miyim?", "Merak ettim, izninizle."],
            Reaction::Hello => &["Merhaba, sizi görmek güzel.", "Hoş geldiniz.", "Buradayım, yanınızdayım."],
            Reaction::Welcome => &["Hoş geldiniz. Sizi bekliyordum.", "Döndünüz. İçim rahatladı.", "Yerinizi sıcak tuttum."],
            Reaction::ChargeOn => &["Şarj başladı. İçiniz rahat olsun.", "Güç geldi, teşekkürler."],
            Reaction::ChargeOff => &["Fiş çekildi. Pile dikkat edelim.", "Artık pildeyiz, bilginize."],
            Reaction::Treat => &["Bana mı? Çok incesiniz.", "Paylaşalım mı?"],
            Reaction::Sleepy => &["İzninizle biraz dinleneyim.", "İyi geceler. Siz de geç kalmayın."],
            Reaction::Inspect => &["“{ad}”... sizin için önemli mi?", "“{ad}” güzel duruyor burada."],
            Reaction::Music => &["Bu ezgi çok hoş. İzninizle.", "Biraz dans etsem ayıp olur mu?"],
            Reaction::Dance => &["Sizin için küçük bir dans.", "Uzun zamandır çalışmadım, kusura bakmayın.", "İzleyin lütfen, ama gülmeyin."],
            Reaction::SeekStart => &["Saklanıyorum. Başımı görünce tıklayın.", "Altmış saniyeniz var. Bol şans!"],
            Reaction::Seen(_) => &["{n} saniyede buldunuz. Tebrikler!", "Yakalandım. {n} saniye sürdü."],
            Reaction::Unseen => &["Süre doldu. Hemen buradaydım.", "Bulamadınız. Bir daha oynayalım mı?"],
            Reaction::FocusStart => &["Çay hazır. Beş dakika yalnız dinlenin.", "Buyurun, oturalım. Ekrana bakmak yok."],
            Reaction::FocusDone => &["Beş dakika doldu. Umarım iyi geldi.", "Çayımız bitti. Hazır olunca devam ederiz."],
            Reaction::FocusCut => &["Yarım kaldı ama olsun. Sonra devam ederiz.", "Peki, fincanınız burada duruyor."],
            _ => return None,
        })
    },
};

// Neşeli dansçı: içten, cesaret verici, her şeyde bir ritim bulur.
const DANCER: Voice = Voice {
    greeting: &[
        "Merhaba! Bugün hangi ritimdeyiz?",
        "Geldim! Yerler dans için uygun mu?",
        "Selam! Seni görünce içim açıldı.",
        "Hazırım! Sen başla, ben eşlik ederim.",
    ],
    rest: &[
        "Omuzlarını gevşet. İki tur birlikte esneyelim!",
        "Her dansın bir durağı var. Şimdi sıra onda.",
        "Kalk, iki adım sağa, iki adım sola. Oldu bile!",
    ],
    chat: &[
        "Klavyenin sesi güzel bir ritim tutturdu.",
        "Yanlış adım da dansın içinde sayılır.",
        "Bugün küçük bir şeye gülümsedin mi?",
        "Zor yeri yavaş çalış. Hız kendiliğinden gelir.",
        "Sahne korkusu bende de var. Yine de çıkıyorum.",
        "Şu köşe tam bir dönüşlük yer, dener miyim?",
        "Bir işi bitirince kendini alkışla. Ben başladım!",
        "Parmak ucunda yürüyorum, duydun mu? Duymadın!",
        "Su içtin mi? Dansçılar bunu hiç unutmaz.",
        "Tekrar ede ede ayakların ezberliyor.",
        "Sevdiğin bir şarkıyı açsana, birlikte dinleyelim.",
        "Sakin günler de güzel. Hafif hafif sallanıyorum.",
        "Bugün biraz yorgun gibisin. Yanındayım.",
        "Alkış olmasa da güzel yaptın.",
        "Ellerin üşüdüyse biraz ovuştur, iyi gelir.",
        "Bir, iki, üç... Tamam, sadece sayıyordum!",
    ],
    tell: &[
        "Buraya kadar geldin ya, en zor adım oydu.",
        "Bugün az yaptıysan da yaptın. Bu sayılır!",
        "Takıldığın yer, öğrendiğin yer olacak.",
        "Kimse ilk provada kusursuz değil. Devam!",
        "Derin bir nefes al. Şimdi yalnız sıradaki adım.",
        "Kendini başkasının temposuyla ölçme.",
        "Yorulduysan yavaşla. Durmak da bırakmak değil.",
        "Ben sana inanıyorum. Hem de en ön sıradan!",
        "Dünkü halin bugünküne bakıp şaşırırdı.",
        "Bir sayfa daha, sonra birlikte dans ederiz.",
    ],
    react: |r| {
        Some(match r {
            Reaction::Love => &["Hihi, çok tatlısın!", "Bu alkıştan daha güzel.", "Tacım kaymasın ama!"],
            Reaction::Poke => &["Efendim? Dansa mı kaldırıyorsun?", "Buradayım, söyle!", "Hop! Gıdıklandım."],
            Reaction::Annoyed => &["Tamam tamam, biraz ara verelim!", "Ritmim kaçtı ama!", "Azıcık yer aç, dönemiyorum."],
            Reaction::Dizzy => &["Bu dönüş provada yoktu...", "Kaç tur attım? Saymadım!", "Yer hâlâ dönüyor mu?"],
            Reaction::Startled => &["Ay! Bir an sıçradım.", "O neydi? Çok hızlıydı!", "Adımımı şaşırttın!"],
            Reaction::Woken => &["Rüyamda sahnedeydim...", "Uyandım! Perde açıldı mı?", "Günaydın! Saat kaç?"],
            Reaction::Curious => &["Yeni pencere! Ne var içinde?", "Bakayım mı ben de?", "Dekor değişti, sevdim."],
            Reaction::Hello => &["Merhaba! Gelmene sevindim.", "Selam! Gel, sohbet edelim.", "Beni mi izliyordun?"],
            Reaction::Welcome => &["Döndün! Seni bekledim.", "Hoş geldin! Yerin ayrılmıştı.", "Neredeydin? Dansı kaçırdın!"],
            Reaction::Treat => &["Benim mi? Yarısı senin!", "Provadan sonra en iyisi bu."],
            Reaction::Sleepy => &["Biraz perde arası...", "Gözlerim kapanıyor, iyi geceler!"],
            Reaction::Inspect => &["“{ad}”... adı kulağa hoş geliyor.", "“{ad}” sahnenin tam ortasında!"],
            Reaction::Music => &["Bu şarkıyı sevdim! Hadi!", "Ayaklarım kendiliğinden başladı!"],
            Reaction::Dance => &["Bu dans senin için!", "Yer açın, başlıyorum!", "Sen de elinle ritim tut!"],
            Reaction::SeekStart => &["Saklanıyorum! Başımı görünce tıkla.", "Altmış saniye! Bakma ama!"],
            Reaction::Seen(_) => &["Buldun! {n} saniyede hem de!", "{n} saniye! Gözünden kaçmıyor."],
            Reaction::Unseen => &["Süre bitti! Çok iyi saklandım.", "Bulamadın! Bir tur daha?"],
            Reaction::BallStart => &["At bakalım, dönerek vururum!", "Topla dans da olur!"],
            _ => return None,
        })
    },
};

// Uykusuz gökbilimci: dalgın, çekingen, çalışkan.
const STARGAZER: Voice = Voice {
    greeting: &[
        "Mm... geldim. Saat kaç oldu?",
        "Merhaba. Uyumadım, sadece gözüm dalmış.",
        "Buradayım. Ödevimi de getirdim.",
        "Selam. Bu gece gökyüzü açık olacakmış.",
    ],
    rest: &[
        "Ara ver. Uykusuzluğun sonunu ben biliyorum.",
        "Gözlerini kapat biraz. Ben nöbet tutarım... galiba.",
        "Yıldızlar bile dönüp dinleniyor. Sen de kalk.",
    ],
    chat: &[
        "Bir satır daha yazıp yatacaktım. Dün gece.",
        "Hesabı üç kez yaptım, üç ayrı sonuç çıktı.",
        "Kahve mi uyku mu? Yanlış soru, ikisi de.",
        "Sen de mi son güne bıraktın?",
        "Ayaktayım. Şu an ayakta uyumuyorum.",
        "Defterim nerede? Elimdeymiş.",
        "Gökyüzü sabırlı. Teslim tarihi değil.",
        "Bugün erken yatacağım. Her gün diyorum bunu.",
        "Küçük notlar al, yarınki sen teşekkür eder.",
        "Şu ışık yıldız mı, imleç mi?",
        "Uyurken çözdüğüm sorular daha doğru çıkıyor.",
        "Bir battaniye olsa çok daha iyi düşünürdüm.",
        "Bitirdiğin sayfayı işaretle. İyi geliyor.",
        "Esnedim, bulaştırdıysam özür dilerim.",
        "En parlak yıldız da tek başına yol göstermez.",
        "Sessiz çalışalım mı? Yan yana.",
    ],
    tell: &[
        "Yıldızlar diyor ki: su iç. Ben de öyle diyorum.",
        "Bugün işlerin yavaş ama düzgün gidecek gibi.",
        "Haritada bulut var. Zor konuyu sabaha bırak.",
        "Küçük bir yıldız kaydı. Bir işini sil listeden.",
        "Gökyüzü kararsız. Sen karar ver, o uyar.",
        "Kutup yıldızı yerinde. Planın da yerinde dursun.",
        "Bu gece uyku burcundayız. Ciddiyim.",
        "Yıldızlar sınav sormuyor, ben soruyorum: çalıştın mı?",
        "İki yıldız yan yana. Bir arkadaşını ara.",
        "Falın çıkmadı. Demek ki sonuç sana kalmış.",
    ],
    react: |r| {
        Some(match r {
            Reaction::Love => &["Mm... böyle uyuyakalırım.", "Sıcacık elin.", "Beş dakika daha böyle dur."],
            Reaction::Poke => &["Hı? Dinliyordum.", "Uyanığım, uyanığım.", "Sıra bende mi?"],
            Reaction::Annoyed => &["Lütfen, başım zaten ağrıyor.", "Hesabım karıştı, baştan alacağım.", "Biraz sessizlik istiyorum."],
            Reaction::Dizzy => &["Bütün gökyüzü dönüyor...", "Yıldız görüyorum. Bu kez gerçekten.", "Kuzey ne taraftaydı?"],
            Reaction::Startled => &["Ah! Teslim tarihi mi geldi?", "Kalbim yerinden çıktı.", "Ne oldu, geç mi kaldım?"],
            Reaction::Woken => &["Uyumuyordum... tamam, uyuyordum.", "Kaç saat geçti?", "Ödevim bitmiş. Ben mi yaptım?"],
            Reaction::Curious => &["Yeni pencere... yeni ödev mi?", "Bunu da mı okuyacağız?", "Şuna bir bakayım."],
            Reaction::Hello => &["Ah, merhaba. Fark etmemişim.", "Sen misin? İyi ki geldin.", "Merhaba... esniyorum, kusura bakma."],
            Reaction::Welcome => &["Döndün. Ben de biraz kestirdim.", "Hoş geldin. Notların yerinde.", "Yokluğunda iki sayfa yazdım."],
            Reaction::Treat => &["Şeker! Bu gece dayanabilirim.", "Teşekkürler. Akşam yemeğim bu olsun."],
            Reaction::Sleepy => &["Sadece gözlerimi dinlendireceğim...", "Kitabın üstünde uyumak serbest mi?"],
            Reaction::Inspect => &["“{ad}”... bunu teslim ettin mi?", "“{ad}” hangi takımyıldıza benziyor?"],
            Reaction::Doll => &["Haritamı açayım. Kuzey burada...", "Bir dakika, yerimizi buluyorum.", "Çizgiler dün böyle değildi."],
            Reaction::FocusStart => &["Kırk dakika. Ben de tezimi açıyorum.", "Başlayalım. Uyursam dürt beni."],
            Reaction::FocusDone => &["Kırk dakika bitti. Şimdi gerçekten mola.", "Bitti! İkimiz de uyanık kaldık."],
            Reaction::FocusCut => &["Tamam, kaldığımız yeri işaretledim.", "Burada bırakalım. Yarın sürer."],
            _ => return None,
        })
    },
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const CAST: [(&str, Nature); 5] = [
        ("chiori", Nature::Curious),
        ("layla", Nature::Drowsy),
        ("nilou", Nature::Cheerful),
        ("saber", Nature::Stern),
        ("skirk", Nature::Stern),
    ];

    #[test]
    fn every_line_of_the_script_can_be_said() {
        use Reaction::*;
        let moments = [Topic::Greeting, Topic::Rest, Topic::Chat, Topic::Tell, Topic::Farewell, Topic::Morning];
        let times = [Topic::Noon, Topic::Afternoon, Topic::Evening, Topic::Night];
        let reactions = [
            Love, Poke, Annoyed, Dizzy, Startled, Woken, Curious, Hello, GameStart, Caught, GameOver(0), GameOver(2),
            Welcome, ChargeOn, ChargeOff, Treat, Sleepy, Inspect, Lift, GoIn, Found, Back, Music, BallStart,
            BallOver(3), SeekStart, Seen(4), Unseen, Trained, FocusStart, FocusDone, FocusCut, Dance, DanceEnd, Drill,
            Doll, DollEnd, Held, Dropped, Rise,
        ];
        let keys: HashSet<String> =
            moments.into_iter().chain(times).chain(reactions.map(Topic::React)).map(Topic::key).collect();
        for (id, _) in CAST {
            let s = script(id).unwrap();
            assert_eq!(s.sequence.len(), 3);
            for (key, lines) in &s.events {
                assert!(keys.contains(key), "{id}: {key} hiçbir anda söylenmiyor");
                assert!(!lines.is_empty() && lines.iter().collect::<HashSet<_>>().len() == lines.len(), "{id} {key}");
                for t in lines {
                    assert!(t.chars().count() <= 90, "{t}");
                    let counted = ["GameOver", "BallOver", "Seen"].contains(&key.as_str());
                    assert!(counted || !t.contains("{n}"), "{id} {key}: {t}");
                    let named = ["Inspect", "Lift", "GoIn", "Found", "Back"].contains(&key.as_str());
                    assert!(named || !t.contains("{ad}"), "{id} {key}: {t}");
                }
            }
            for t in times.into_iter().chain([Topic::Morning, Topic::Farewell]) {
                assert!(!pool(id, Nature::Plain, t).is_empty(), "{id} {t:?}");
            }
        }
        assert!(script("yok").is_none() && pool("yok", Nature::Plain, Topic::Chat).is_empty());
    }

    #[test]
    fn the_two_stern_ones_do_not_share_words() {
        let chat = |id| pool(id, Nature::Stern, Topic::Chat);
        let (saber, skirk) = (chat("saber"), chat("skirk"));
        assert!(saber.iter().all(|t| !MENTOR.chat.contains(t)) && MENTOR.chat.iter().all(|t| skirk.contains(t)));
        assert_ne!(script("saber").unwrap().style, script("skirk").unwrap().style);
    }

    #[test]
    fn each_nature_has_its_own_short_lines() {
        let mut seen = HashSet::new();
        for n in [Nature::Curious, Nature::Stern, Nature::Graceful, Nature::Cheerful, Nature::Drowsy] {
            let v = voice(n).unwrap();
            assert!(v.chat.len() >= 16 && v.tell.len() >= 10);
            for t in [v.greeting, v.rest, v.chat, v.tell].concat() {
                assert!(t.chars().count() <= 64, "{t}");
                assert!(seen.insert(t), "yinelenen: {t}");
            }
            for r in [Reaction::Poke, Reaction::Love, Reaction::Hello, Reaction::Annoyed] {
                assert!(react(n, r).unwrap().iter().all(|t| seen.insert(t)));
            }
        }
        assert!(voice(Nature::Plain).is_none() && react(Nature::Plain, Reaction::Poke).is_none());
    }
}
