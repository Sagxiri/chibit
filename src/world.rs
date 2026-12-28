//! Ekranlar ve üzerinde durulabilen pencere kenarları. Yalnız konumlar okunur.

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::types::{Rect, Surface, World};
use crate::window::Id;

#[cfg(windows)]
mod win;
#[cfg(windows)]
use win as system;
#[cfg(windows)]
pub use win::{covered, fullscreen_active, view_rect};
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "linux")]
pub use linux::{covered, fullscreen_active, view_rect};

/// 96 dpi'de piksel; monitör ölçeğiyle çarpılır.
const MIN_PLATFORM_W: f32 = 160.0;
const MIN_PLATFORM_H: f32 = 100.0;
const MIN_SEGMENT: f32 = 64.0;
/// Pencere kenarının üstünde karakter için gereken boşluk.
const HEADROOM: f32 = 120.0;
const MONITOR_TTL: Duration = Duration::from_millis(1500);

/// Bir monitörün çalışma alanı ve sınırları (fiziksel piksel).
#[derive(Clone, Copy, Debug)]
struct Area {
    monitor: Rect,
    work: Rect,
    headroom: f32,
    min_segment: f32,
    dpi: f32,
}

static MONITOR_CACHE: OnceLock<Mutex<Option<(Instant, Vec<Area>)>>> = OnceLock::new();

/// Z sırasındaki bir pencere.
#[derive(Clone, Copy, Debug)]
struct WindowBox {
    id: isize,
    rect: Rect,
    /// Üst kenarında durulabilir mi; değilse yalnız arkasındakileri örter.
    platform: bool,
}

/// `[left, right)` parçalarından `[from, to)` aralığını çıkarır.
fn cut(parts: &mut Vec<(f32, f32)>, from: f32, to: f32) {
    let mut out = Vec::with_capacity(parts.len() + 1);
    for &(l, r) in parts.iter() {
        if to <= l || from >= r {
            out.push((l, r));
            continue;
        }
        if from > l {
            out.push((l, from));
        }
        if to < r {
            out.push((to, r));
        }
    }
    *parts = out;
}

/// `windows` z sırasında, en üstteki başta.
fn window_tops(windows: &[WindowBox], areas: &[Area]) -> Vec<Surface> {
    let mut surfaces = Vec::new();
    for (i, win) in windows.iter().enumerate() {
        if !win.platform {
            continue;
        }
        let y = win.rect.top;
        // Yan yana monitörlere taşan kenar tek parça sayılır.
        let mut parts: Vec<(f32, f32, f32)> = areas
            .iter()
            .filter(|a| y - a.work.top >= a.headroom && y < a.work.bottom)
            .filter(|a| !covers(&win.rect, &a.work))
            .map(|a| {
                (
                    win.rect.left.max(a.work.left),
                    win.rect.right.min(a.work.right),
                    a.min_segment,
                )
            })
            .filter(|p| p.1 > p.0)
            .collect();
        parts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut joined: Vec<(f32, f32)> = Vec::new();
        let mut min_segment = f32::MAX;
        for (l, r, min) in parts {
            min_segment = min_segment.min(min);
            match joined.last_mut() {
                Some(last) if l <= last.1 => last.1 = last.1.max(r),
                _ => joined.push((l, r)),
            }
        }
        for above in &windows[..i] {
            if above.rect.top <= y && y < above.rect.bottom {
                cut(&mut joined, above.rect.left, above.rect.right);
            }
        }
        surfaces.extend(
            joined
                .into_iter()
                .filter(|(l, r)| r - l >= min_segment)
                .map(|(left, right)| Surface {
                    id: win.id,
                    left,
                    right,
                    y,
                }),
        );
    }
    surfaces
}

fn covers(outer: &Rect, inner: &Rect) -> bool {
    outer.left <= inner.left
        && outer.top <= inner.top
        && outer.right >= inner.right
        && outer.bottom >= inner.bottom
}

fn contains(r: &Rect, x: f32, y: f32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn cached_dpi(areas: &[Area], x: f32, y: f32) -> Option<f32> {
    areas.iter().find(|a| contains(&a.monitor, x, y)).map(|a| a.dpi)
}

fn areas() -> Vec<Area> {
    let cache = MONITOR_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cache.lock()
        && let Some((at, list)) = guard.as_ref()
        && at.elapsed() < MONITOR_TTL
    {
        return list.clone();
    }
    let fresh = system::read_areas();
    if let Ok(mut guard) = cache.lock() {
        *guard = Some((Instant::now(), fresh.clone()));
    }
    fresh
}

fn stamp(windows: &[WindowBox]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for w in windows {
        let r = [w.rect.left, w.rect.top, w.rect.right, w.rect.bottom].map(|v| u64::from(v.to_bits()));
        for v in std::iter::once(w.id as u64).chain(r) {
            hash = (hash ^ v).wrapping_mul(0x0100_0000_01b3).rotate_left(23);
        }
    }
    hash
}

pub fn snapshot(ignore: &[Id]) -> World {
    let areas = areas();
    let windows = system::windows(ignore, &areas);

    let mut surfaces: Vec<Surface> = areas
        .iter()
        .map(|a| Surface {
            id: 0,
            left: a.work.left,
            right: a.work.right,
            y: a.work.bottom,
        })
        .collect();
    surfaces.extend(window_tops(&windows, &areas));

    let occluders: Vec<Rect> = windows.iter().map(|w| w.rect).collect();
    World {
        areas: areas.iter().map(|a| a.work).collect(),
        stamp: stamp(&windows),
        surfaces,
        cursor: crate::window::cursor(),
        hour: system::hour(),
        occluders,
        ..World::default()
    }
}

/// 96 dpi = 1.0
pub fn dpi_scale_at(x: f32, y: f32) -> f32 {
    if let Some(dpi) = cached_dpi(&areas(), x, y) {
        return dpi;
    }
    system::scale_at(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: f32, top: f32, right: f32, bottom: f32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    fn area(work: Rect) -> Area {
        Area {
            monitor: work,
            work,
            headroom: 120.0,
            min_segment: 64.0,
            dpi: 1.0,
        }
    }

    fn win(id: isize, r: Rect) -> WindowBox {
        WindowBox {
            id,
            rect: r,
            platform: true,
        }
    }

    fn screen() -> Vec<Area> {
        vec![area(rect(0.0, 0.0, 1920.0, 1040.0))]
    }

    fn spans(s: &[Surface], id: isize) -> Vec<(f32, f32)> {
        s.iter()
            .filter(|s| s.id == id)
            .map(|s| (s.left, s.right))
            .collect()
    }

    #[test]
    fn upper_window_splits_lower_edge() {
        let w = [
            win(1, rect(400.0, 300.0, 600.0, 700.0)),
            win(2, rect(100.0, 500.0, 1000.0, 900.0)),
        ];
        let s = window_tops(&w, &screen());
        assert_eq!(spans(&s, 1), [(400.0, 600.0)]);
        assert_eq!(spans(&s, 2), [(100.0, 400.0), (600.0, 1000.0)]);
    }

    #[test]
    fn lower_window_does_not_occlude_upper() {
        let w = [
            win(2, rect(100.0, 500.0, 1000.0, 900.0)),
            win(1, rect(400.0, 300.0, 600.0, 700.0)),
        ];
        let s = window_tops(&w, &screen());
        assert_eq!(spans(&s, 2), [(100.0, 1000.0)]);
        assert_eq!(spans(&s, 1), [(400.0, 600.0)]);
    }

    #[test]
    fn short_pieces_and_fully_hidden_are_dropped() {
        let w = [
            win(1, rect(140.0, 300.0, 960.0, 700.0)),
            win(2, rect(100.0, 500.0, 1000.0, 900.0)),
            win(3, rect(200.0, 600.0, 500.0, 650.0)),
        ];
        let s = window_tops(&w, &screen());
        assert!(spans(&s, 2).is_empty());
        assert!(spans(&s, 3).is_empty());
    }

    #[test]
    fn window_not_reaching_edge_height_does_not_occlude() {
        let w = [
            win(1, rect(0.0, 200.0, 1920.0, 400.0)),
            win(2, rect(100.0, 400.0, 900.0, 900.0)),
        ];
        assert_eq!(spans(&window_tops(&w, &screen()), 2), [(100.0, 900.0)]);
    }

    #[test]
    fn no_headroom_or_maximized_is_skipped_but_still_occludes() {
        let w = [
            win(1, rect(0.0, 0.0, 1920.0, 1040.0)),
            win(2, rect(100.0, 500.0, 900.0, 900.0)),
        ];
        assert!(window_tops(&w, &screen()).is_empty());
        let near_top = [win(3, rect(100.0, 60.0, 900.0, 600.0))];
        assert!(window_tops(&near_top, &screen()).is_empty());
    }

    #[test]
    fn non_platform_only_occludes() {
        let mut tool = win(1, rect(0.0, 400.0, 300.0, 600.0));
        tool.platform = false;
        let w = [tool, win(2, rect(100.0, 500.0, 900.0, 900.0))];
        let s = window_tops(&w, &screen());
        assert!(spans(&s, 1).is_empty());
        assert_eq!(spans(&s, 2), [(300.0, 900.0)]);
    }

    #[test]
    fn clipped_to_screen_and_joined_across_monitors() {
        let mut two = screen();
        two.push(area(rect(1920.0, 0.0, 3840.0, 1040.0)));
        let w = [win(1, rect(-50.0, 300.0, 2500.0, 700.0))];
        assert_eq!(spans(&window_tops(&w, &two), 1), [(0.0, 2500.0)]);
        assert_eq!(spans(&window_tops(&w, &screen()), 1), [(0.0, 1920.0)]);
    }

    #[test]
    fn is_open_desktop_respects_occluders() {
        let world = World {
            occluders: vec![
                rect(100.0, 100.0, 300.0, 250.0),
                rect(500.0, 400.0, 700.0, 600.0),
            ],
            ..World::default()
        };
        assert!(world.is_open_desktop(50.0, 50.0));
        assert!(!world.is_open_desktop(100.0, 100.0));
        assert!(!world.is_open_desktop(200.0, 150.0));
        assert!(world.is_open_desktop(300.0, 150.0));
        assert!(world.is_open_desktop(200.0, 250.0));
        assert!(world.is_open_desktop(400.0, 300.0));
        assert!(!world.is_open_desktop(550.0, 450.0));
    }

    /// Gerçek sistemde salt okunur deneme.
    #[test]
    fn snapshot_of_this_machine_is_sane() {
        let world = snapshot(&[]);
        assert!(!world.areas.is_empty());
        assert!(world.surfaces.iter().all(|s| s.right > s.left));
        assert!(world.surfaces.iter().filter(|s| s.id == 0).count() == world.areas.len());
        assert!(dpi_scale_at(10.0, 10.0) >= 1.0);
    }
}

#[cfg(test)]
mod olcum {
    /// Kalabalık masaüstünün eski yükü: cargo test --release --lib olcum_eski -- --ignored --nocapture
    #[test]
    #[ignore]
    #[cfg(windows)]
    fn olcum_eski() {
        use std::time::Instant;
        let ms = |n: u32, mut f: Box<dyn FnMut()>| {
            let t = Instant::now();
            (0..n).for_each(|_| f());
            t.elapsed().as_secs_f64() * 1000.0 / f64::from(n)
        };
        println!("pencere taraması {:.3} ms", ms(100, Box::new(|| drop(std::hint::black_box(super::snapshot(&[]))))));
        for count in [5, 50, 150, 300] {
            let each = ms(20, Box::new(move || {
                for i in 0..count {
                    let (x, y) = (40 + i / 10 * 95, 40 + i % 10 * 105);
                    std::hint::black_box(crate::desktop::is_open_desktop(x as f32, y as f32));
                }
            }));
            println!("{count} simge görünürlüğü {each:.3} ms (saniyede 10 kez: {:.1} ms)", each * 10.0);
        }
    }

    /// Kalabalık masaüstünün yeni yükü: cargo test --release --lib olcum_yeni -- --ignored --nocapture
    #[test]
    #[ignore]
    fn olcum_yeni() {
        use std::time::Instant;
        let ms = |n: u32, f: &mut dyn FnMut()| {
            let t = Instant::now();
            (0..n).for_each(|_| f());
            t.elapsed().as_secs_f64() * 1000.0 / f64::from(n)
        };
        println!("pencere taraması (yeni) {:.3} ms", ms(100, &mut || drop(std::hint::black_box(super::snapshot(&[])))));
        let world = super::snapshot(&[]);
        for count in [5, 50, 150, 300] {
            let each = ms(1000, &mut || {
                for i in 0..count {
                    let (x, y) = (40 + i / 10 * 95, 40 + i % 10 * 105);
                    std::hint::black_box(world.is_open_desktop(x as f32, y as f32));
                }
            });
            println!("{count} simge görünürlüğü (yeni) {each:.6} ms (saniyede 10 kez: {:.4} ms)", each * 10.0);
        }
    }
}
