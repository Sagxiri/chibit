//! Menünün Linux penceresi, klavyesi ve panosu.

use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, InputFocus, KeyButMask, KeyPressEvent, NotifyDetail,
    NotifyMode, PropMode, StackMode,
};
use x11rb::wrapper::ConnectionExt as _;

use super::*;
use crate::x11::{Sheet, Touch, X, to_char};

pub(super) struct Shell {
    sheet: Sheet,
    at: (i32, i32),
}

impl Shell {
    /// Yazı yazılabilsin diye pencere yöneticisine bırakılır; çerçevesi ve görev çubuğu düğmesi olmaz.
    pub(super) fn new() -> Result<Self, String> {
        let events = EventMask::BUTTON_PRESS
            | EventMask::POINTER_MOTION
            | EventMask::LEAVE_WINDOW
            | EventMask::KEY_PRESS
            | EventMask::FOCUS_CHANGE;
        let sheet = Sheet::new(Touch::Solid, true, events)?;
        let (x, id) = (sheet.x(), sheet.id);
        let dress = || -> Result<(), x11rb::errors::ConnectionError> {
            let a = &x.atoms;
            let set = |name, kind: AtomEnum, v: &[u32]| x.conn.change_property32(PropMode::REPLACE, id, name, kind, v).map(drop);
            set(a._NET_WM_WINDOW_TYPE, AtomEnum::ATOM, &[a._NET_WM_WINDOW_TYPE_UTILITY])?;
            // Yalnız süsleme alanı geçerli, değeri sıfır.
            x.conn.change_property32(PropMode::REPLACE, id, a._MOTIF_WM_HINTS, a._MOTIF_WM_HINTS, &[2, 0, 0, 0, 0])?;
            Ok(())
        };
        dress().map_err(|e| format!("Pencere oluşturulamadı: {e}"))?;
        Ok(Shell { sheet, at: (0, 0) })
    }

    pub(super) fn id(&self) -> Id {
        self.sheet.id
    }

    pub(super) fn show(&mut self) {
        self.sheet.take();
        let (x, id) = (self.sheet.x(), self.sheet.id);
        let a = &x.atoms;
        // Yönetici pencere kapanınca durumu siler; her açılışta yeniden yazılır.
        let states = [a._NET_WM_STATE_ABOVE, a._NET_WM_STATE_SKIP_TASKBAR, a._NET_WM_STATE_SKIP_PAGER];
        let _ = x.conn.change_property32(PropMode::REPLACE, id, a._NET_WM_STATE, AtomEnum::ATOM, &states);
        // Yerini kullanıcı ve program seçti: yönetici başka yere koymasın.
        let mut hints = [0u32; 18];
        hints[0] = 1 | 4;
        (hints[1], hints[2]) = (self.at.0 as u32, self.at.1 as u32);
        let _ = x.conn.change_property32(PropMode::REPLACE, id, AtomEnum::WM_NORMAL_HINTS, AtomEnum::WM_SIZE_HINTS, &hints);
        self.sheet.show();
        self.sheet.stack(StackMode::ABOVE);
        let ask = ClientMessageEvent::new(32, id, a._NET_ACTIVE_WINDOW, [1, x.last_time(), 0, 0, 0]);
        let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        let _ = x.conn.send_event(false, x.root, mask, ask);
        // Pencere yöneticisi yoksa odağı kendimiz alırız.
        let _ = x.conn.set_input_focus(InputFocus::POINTER_ROOT, id, x.last_time());
        let _ = x.conn.flush();
    }

    pub(super) fn hide(&mut self) {
        self.sheet.hide();
    }

    /// Son bakıştan beri gelen tuş ve fare.
    pub(super) fn take(&mut self) -> Vec<Raw> {
        let x = self.sheet.x();
        self.sheet.take().iter().flat_map(|e| translate(x, e)).collect()
    }

    pub(super) fn present(&mut self, left: i32, top: i32, w: i32, h: i32, px: &[u8]) {
        self.at = (left, top);
        self.sheet.present(left, top, w, h, px);
    }

    pub(super) fn clipboard(&self) -> Option<String> {
        self.sheet.x().paste(self.sheet.id)
    }
}

fn translate(x: &X, event: &Event) -> Vec<Raw> {
    match event {
        Event::MotionNotify(e) => vec![Raw::Move(e.event_x.into(), e.event_y.into())],
        Event::ButtonPress(e) => match e.detail {
            1 => vec![Raw::Down(e.event_x.into(), e.event_y.into())],
            4 => vec![Raw::Wheel(120)],
            5 => vec![Raw::Wheel(-120)],
            _ => Vec::new(),
        },
        Event::LeaveNotify(_) => vec![Raw::Leave],
        // Kısayol yakalamaları da odak değişimi gibi görünür; onlarda menü kapanmaz.
        Event::FocusOut(e) if e.mode == NotifyMode::NORMAL && e.detail != NotifyDetail::INFERIOR => vec![Raw::Blur],
        Event::KeyPress(e) => key(x, e),
        _ => Vec::new(),
    }
}

/// Windows'taki gibi iki parça: tuşun kendisi ve yazdığı harf.
fn key(x: &X, e: &KeyPressEvent) -> Vec<Raw> {
    let shift = e.state.contains(KeyButMask::SHIFT);
    let sym = x.keysym(e.detail, e.state);
    let press = |k| vec![Raw::Key(k, shift)];
    match sym {
        0xFF08 => vec![Raw::Char(8)],
        0xFF09 | 0xFE20 => press(keys::TAB),
        0xFF0D | 0xFF8D => press(keys::RETURN),
        0xFF1B => press(keys::ESCAPE),
        0xFF51 => press(keys::LEFT),
        0xFF53 => press(keys::RIGHT),
        // Ctrl+V; harf Caps Lock açıkken büyük gelir.
        0x56 | 0x76 if e.state.contains(KeyButMask::CONTROL) => vec![Raw::Char(22)],
        _ if e.state.intersects(KeyButMask::CONTROL | KeyButMask::MOD1) => Vec::new(),
        _ => {
            let mut out = if sym == 0x20 { press(keys::SPACE) } else { Vec::new() };
            let mut units = [0u16; 2];
            out.extend(to_char(sym).into_iter().flat_map(|c| c.encode_utf16(&mut units).to_vec()).map(Raw::Char));
            out
        }
    }
}
