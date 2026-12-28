//! X11'in pencere ve ekran listesi. Wayland'e özgü pencereler buradan görünmez.

use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt as _, MapState, Window};

use super::*;
use crate::x11::{self, X};

fn meet(a: &Rect, b: &Rect) -> Rect {
    Rect {
        left: a.left.max(b.left),
        top: a.top.max(b.top),
        right: a.right.min(b.right),
        bottom: a.bottom.min(b.bottom),
    }
}

fn boxed(x: i32, y: i32, w: u32, h: u32) -> Rect {
    Rect { left: x as f32, top: y as f32, right: (x + w as i32) as f32, bottom: (y + h as i32) as f32 }
}

pub(super) fn read_areas() -> Vec<Area> {
    let Some(x) = x11::get() else { return Vec::new() };
    let mut monitors: Vec<Rect> = x
        .conn
        .randr_get_monitors(x.root, true)
        .ok()
        .and_then(|c| c.reply().ok())
        .map(|r| r.monitors.iter().map(|m| boxed(m.x.into(), m.y.into(), m.width.into(), m.height.into())).collect())
        .unwrap_or_default();
    if monitors.is_empty()
        && let Some(g) = x.conn.get_geometry(x.root).ok().and_then(|c| c.reply().ok())
    {
        monitors.push(boxed(0, 0, g.width.into(), g.height.into()));
    }
    // Her çalışma alanı için dört sayı; görev çubukları çıkarılmış hali.
    let all = x.numbers(x.root, x.atoms._NET_WORKAREA, AtomEnum::CARDINAL);
    let at = x.numbers(x.root, x.atoms._NET_CURRENT_DESKTOP, AtomEnum::CARDINAL).first().map_or(0, |d| *d as usize * 4);
    let free = all.get(at..at + 4).or(all.get(..4)).map(|v| boxed(v[0] as i32, v[1] as i32, v[2], v[3]));
    monitors
        .into_iter()
        .map(|monitor| {
            let work = free.map(|f| meet(&monitor, &f)).filter(|w| {
                w.right - w.left > (monitor.right - monitor.left) * 0.5 && w.bottom - w.top > (monitor.bottom - monitor.top) * 0.5
            });
            Area {
                monitor,
                work: work.unwrap_or(monitor),
                headroom: HEADROOM * x.scale,
                min_segment: MIN_SEGMENT * x.scale,
                dpi: x.scale,
            }
        })
        .collect()
}

struct Seen {
    id: Window,
    rect: Rect,
    kinds: Vec<Atom>,
    states: Vec<Atom>,
}

/// Ekranda görünen pencereler. Sorular topluca gönderilir, cevaplar sonra okunur;
/// yoksa her pencere için defalarca beklenirdi.
fn look(x: &X, list: &[Window]) -> Vec<Seen> {
    let a = &x.atoms;
    let current = x.numbers(x.root, a._NET_CURRENT_DESKTOP, AtomEnum::CARDINAL).first().copied();
    let asked: Vec<_> = list
        .iter()
        .filter_map(|&id| {
            let ask = |name: Atom, kind: AtomEnum| x.conn.get_property(false, id, name, kind, 0, 64).ok();
            Some((
                id,
                x.conn.get_window_attributes(id).ok()?,
                x.conn.get_geometry(id).ok()?,
                x.conn.translate_coordinates(id, x.root, 0, 0).ok()?,
                ask(a._NET_WM_WINDOW_TYPE, AtomEnum::ATOM)?,
                ask(a._NET_WM_STATE, AtomEnum::ATOM)?,
                ask(a._NET_WM_DESKTOP, AtomEnum::CARDINAL)?,
                ask(a._NET_FRAME_EXTENTS, AtomEnum::CARDINAL)?,
                ask(a._GTK_FRAME_EXTENTS, AtomEnum::CARDINAL)?,
            ))
        })
        .collect();
    asked
        .into_iter()
        .filter_map(|(id, attributes, size, place, kinds, states, desk, frame, shadow)| {
            // Hepsi okunur; pencere arada kapandıysa atlanır.
            let read = |c: x11rb::cookie::Cookie<'_, _, x11rb::protocol::xproto::GetPropertyReply>| -> Vec<u32> {
                c.reply().ok().and_then(|r| r.value32().map(Iterator::collect)).unwrap_or_default()
            };
            let (attributes, size, place) = (attributes.reply().ok(), size.reply().ok(), place.reply().ok());
            let (kinds, states, desk, frame, shadow) = (read(kinds), read(states), read(desk), read(frame), read(shadow));
            let (size, place) = (size?, place?);
            let elsewhere = desk.first().is_some_and(|d| *d != u32::MAX && Some(*d) != current);
            if attributes?.map_state != MapState::VIEWABLE || elsewhere || states.contains(&a._NET_WM_STATE_HIDDEN) {
                return None;
            }
            let mut rect = boxed(place.dst_x.into(), place.dst_y.into(), size.width.into(), size.height.into());
            // Çerçeve eklenir, pencerenin kendi çizdiği gölge çıkarılır; sıra: sol, sağ, üst, alt.
            for (v, sign) in [(frame, 1.0), (shadow, -1.0)] {
                if let [l, r, t, b] = v[..] {
                    rect.left -= l as f32 * sign;
                    rect.right += r as f32 * sign;
                    rect.top -= t as f32 * sign;
                    rect.bottom += b as f32 * sign;
                }
            }
            Some(Seen { id, rect, kinds, states })
        })
        .collect()
}

pub(super) fn windows(ignore: &[Id], _: &[Area]) -> Vec<WindowBox> {
    let Some(x) = x11::get() else { return Vec::new() };
    let mut list = x.numbers(x.root, x.atoms._NET_CLIENT_LIST_STACKING, AtomEnum::WINDOW);
    // Liste en alttan başlar.
    list.reverse();
    list.retain(|w| !ignore.contains(w));
    let shell = [x.atoms._NET_WM_WINDOW_TYPE_DESKTOP, x.atoms._NET_WM_WINDOW_TYPE_DOCK];
    look(x, &list)
        .into_iter()
        .filter(|w| !w.kinds.iter().any(|k| shell.contains(k)))
        .filter_map(|w| {
            let (width, height) = (w.rect.right - w.rect.left, w.rect.bottom - w.rect.top);
            (width > 1.0 && height > 1.0).then_some(WindowBox {
                id: w.id as isize,
                rect: w.rect,
                platform: width >= MIN_PLATFORM_W * x.scale && height >= MIN_PLATFORM_H * x.scale,
            })
        })
        .collect()
}

pub(super) fn hour() -> u8 {
    jiff::Zoned::now().hour().clamp(0, 23) as u8
}

pub(super) fn scale_at(_: f32, _: f32) -> f32 {
    x11::get().map_or(1.0, |x| x.scale)
}

/// Klasör pencereleri yalnız Windows'ta izlenir.
pub fn view_rect(_: isize) -> Option<Rect> {
    None
}

pub fn covered(_: isize, _: &Rect) -> bool {
    false
}

/// Ön pencere tam ekran mı (oyun, video, sunum).
pub fn fullscreen_active() -> bool {
    let Some(x) = x11::get() else { return false };
    let front = x.numbers(x.root, x.atoms._NET_ACTIVE_WINDOW, AtomEnum::WINDOW);
    let Some(id) = front.first().filter(|w| **w != 0) else { return false };
    look(x, &[*id]).first().is_some_and(|w| w.states.contains(&x.atoms._NET_WM_STATE_FULLSCREEN))
}
