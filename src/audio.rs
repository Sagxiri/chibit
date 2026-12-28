//! Hoparlöre giden sesin yalnız anlık seviyesini okur; ses kaydedilmez, içeriği bilinmez.
//! Düzenli vuruş varsa müzik sayılır.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
#[cfg(windows)]
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
#[cfg(windows)]
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
#[cfg(windows)]
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
#[cfg(windows)]
use windows::core::Result;

#[derive(Default)]
struct Shared {
    music: AtomicBool,
    /// Her vuruşta artar.
    beats: AtomicU32,
}

pub struct Ear(Arc<Shared>);

impl Ear {
    /// Linux'ta ses dinlenmez; karakter yalnız menüden dans eder.
    #[cfg(not(windows))]
    pub fn start() -> Self {
        Ear(Arc::default())
    }

    #[cfg(windows)]
    pub fn start() -> Self {
        let shared = Arc::new(Shared::default());
        let out = shared.clone();
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            let start = Instant::now();
            let mut rhythm = Rhythm::default();
            let mut meter = None;
            let mut opened = Instant::now();
            while Arc::strong_count(&out) > 1 {
                // Kulaklık takılınca varsayılan aygıt değişir; arada yeniden bakılır.
                if meter.is_none() || opened.elapsed() > Duration::from_secs(10) {
                    meter = open().ok();
                    opened = Instant::now();
                }
                let level = meter
                    .as_ref()
                    .and_then(|m| unsafe { m.GetPeakValue() }.ok())
                    .unwrap_or(0.0);
                if rhythm.feed(start.elapsed().as_secs_f32(), level) {
                    out.beats.fetch_add(1, Ordering::Relaxed);
                }
                out.music.store(rhythm.music(), Ordering::Relaxed);
                // Sessizken seyrek bakmak yeter.
                let wait = if rhythm.silent() { 250 } else { 25 };
                std::thread::sleep(Duration::from_millis(wait));
            }
        });
        Ear(shared)
    }

    pub fn music(&self) -> bool {
        self.0.music.load(Ordering::Relaxed)
    }

    pub fn beats(&self) -> u32 {
        self.0.beats.load(Ordering::Relaxed)
    }
}

#[cfg(windows)]
fn open() -> Result<IAudioMeterInformation> {
    unsafe {
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        all.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)
    }
}

/// Seviye dizisinden vuruş ve müzik algısı.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Default)]
struct Rhythm {
    now: f32,
    slow: f32,
    fast: f32,
    armed: bool,
    beats: VecDeque<f32>,
    loud_until: f32,
    music: bool,
}

#[cfg_attr(not(windows), allow(dead_code))]
const WINDOW: f32 = 8.0;

#[cfg_attr(not(windows), allow(dead_code))]
impl Rhythm {
    /// Yeni bir vuruşsa `true`.
    fn feed(&mut self, now: f32, level: f32) -> bool {
        let dt = (now - self.now).clamp(0.001, 0.5);
        self.now = now;
        let level = if level.is_finite() { level.clamp(0.0, 1.0) } else { 0.0 };
        self.slow += (level - self.slow) * (dt / 0.6).min(1.0);
        self.fast += (level - self.fast) * (dt / 0.04).min(1.0);
        if level > 0.01 {
            self.loud_until = now + 2.0;
        }
        let last = self.beats.back().copied().unwrap_or(-9.0);
        let mut beat = false;
        if self.armed && self.fast > self.slow * 1.12 && self.slow > 0.01 && now - last > 0.26 {
            self.armed = false;
            self.beats.push_back(now);
            beat = true;
        } else if self.fast < self.slow * 1.02 {
            self.armed = true;
        }
        while self.beats.front().is_some_and(|t| now - t > WINDOW) {
            self.beats.pop_front();
        }
        // Konuşmada da ses yükselip alçalır ama araları düzensizdir.
        let enter = self.beats.len() >= 9 && self.unevenness() < 0.38;
        let stay = self.beats.len() >= 5 && self.unevenness() < 0.65;
        self.music = if self.music { stay } else { enter };
        beat
    }

    /// Vuruş aralıklarının göreli sapması; düzenli ritimde küçüktür.
    fn unevenness(&self) -> f32 {
        let gaps: Vec<f32> = self.beats.iter().zip(self.beats.iter().skip(1)).map(|(a, b)| b - a).collect();
        if gaps.is_empty() {
            return 9.0;
        }
        let mean = gaps.iter().sum::<f32>() / gaps.len() as f32;
        let var = gaps.iter().map(|g| (g - mean).powi(2)).sum::<f32>() / gaps.len() as f32;
        var.sqrt() / mean
    }

    fn music(&self) -> bool {
        self.music
    }

    fn silent(&self) -> bool {
        self.now > self.loud_until
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(r: &mut Rhythm, from: f32, secs: f32, level: impl Fn(f32) -> f32) -> u32 {
        (0..(secs / 0.025) as u32)
            .filter(|i| {
                let t = from + *i as f32 * 0.025;
                r.feed(t, level(t))
            })
            .count() as u32
    }

    /// Dakikada 120 vuruş.
    fn song(t: f32) -> f32 {
        0.25 + 0.5 * (-(t % 0.5) * 9.0).exp()
    }

    #[test]
    fn steady_beat_is_music_and_stops_with_it() {
        let mut r = Rhythm::default();
        let beats = play(&mut r, 0.0, 10.0, song);
        assert!((16..=22).contains(&beats), "{beats}");
        assert!(r.music());
        play(&mut r, 10.0, 6.0, |_| 0.0);
        assert!(!r.music() && r.silent());
    }

    #[test]
    fn silence_hum_and_speech_are_not_music() {
        let mut r = Rhythm::default();
        assert_eq!(play(&mut r, 0.0, 10.0, |_| 0.0), 0);
        play(&mut r, 10.0, 10.0, |_| 0.3);
        assert!(!r.music());
        // Düzensiz heceler ve duraklar.
        let marks = [0.0, 0.3, 1.4, 1.75, 2.1, 4.0, 4.4, 5.9, 6.2, 6.5, 8.3, 8.7];
        play(&mut r, 20.0, 10.0, |t| {
            let near = marks.iter().map(|m| t - 20.0 - m).filter(|d| *d >= 0.0).fold(9.0, f32::min);
            0.02 + 0.5 * (-near * 9.0).exp()
        });
        assert!(!r.music());
    }

    /// Gerçek aygıttan birkaç okuma.
    #[test]
    #[ignore]
    #[cfg(windows)]
    fn dinle() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let m = open().unwrap();
        for _ in 0..5 {
            println!("seviye {:?}", unsafe { m.GetPeakValue() });
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}
