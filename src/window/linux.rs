//! Linux pencereleri, fare olayları ve tepsi simgesi.

use std::time::{Duration, Instant};

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::StandardItem;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{ConnectionExt, EventMask, KeyButMask, StackMode};
use x11rb::{CURRENT_TIME, NONE};

use super::*;
use crate::x11::{self, Sheet, Touch};

/// Pencere kimliği.
pub type Id = u32;

/// Tepsi simgesinden gelenler; menü numaralarıyla çakışmaz.
const TRAY_CLICK: usize = 1000;
const TRAY_PANEL: usize = 1001;

/// Bu ilk kopyaysa `true`; öbür kopyalar bu pencereyi bulup haber verir.
pub(crate) fn listen() -> Result<bool, String> {
    let x = x11::need()?;
    let claim = || -> Result<bool, x11rb::errors::ReplyError> {
        // İki kopya aynı anda açılırsa ikisi de kendini ilk sanmasın.
        x.conn.grab_server()?;
        let name = x.atoms._MASAUSTU_KARAKTER_TEK;
        let free = x.conn.get_selection_owner(name)?.reply()?.owner == NONE;
        if free {
            x.conn.set_selection_owner(x.listener, name, CURRENT_TIME)?;
        }
        x.conn.ungrab_server()?;
        x.conn.flush()?;
        Ok(free)
    };
    claim().map_err(|e| e.to_string())
}

/// Açık duran kopyaya kendini göstermesini söyler.
pub fn show_running() {
    let Some(x) = x11::get() else { return };
    let owner = x.conn.get_selection_owner(x.atoms._MASAUSTU_KARAKTER_TEK).ok().and_then(|c| c.reply().ok());
    if let Some(o) = owner.filter(|o| o.owner != NONE) {
        x.command(o.owner, CMD_SHOW as u32);
        // Program hemen kapanacak; ileti ondan önce ulaşsın.
        let _ = x.pointer();
    }
}

struct Tray {
    icon: Vec<ksni::Icon>,
    tip: String,
}

impl Tray {
    /// Tepsi ayrı iş parçacığında çalışır; komut pencere döngüsüne iletilir.
    fn send(id: usize) {
        if let Some(x) = x11::get() {
            x.command(x.listener, id as u32);
        }
    }
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "masaustu-karakter".into()
    }

    fn title(&self) -> String {
        "Masaüstü Karakter".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.icon.clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip { title: self.tip.clone(), ..Default::default() }
    }

    fn activate(&mut self, _: i32, _: i32) {
        Tray::send(TRAY_CLICK);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        [("Göster / gizle", TRAY_CLICK), ("Menüyü aç", TRAY_PANEL), ("Tamamen kapat", CMD_QUIT)]
            .into_iter()
            .map(|(label, id)| {
                StandardItem { label: label.into(), activate: Box::new(move |_: &mut Self| Tray::send(id)), ..Default::default() }.into()
            })
            .collect()
    }

    /// Masaüstü tepsisi sonradan açılırsa simge kendiliğinden eklenir.
    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        true
    }
}

pub struct PetWindow {
    sheet: Sheet,
    shared: Shared,
    tray: Option<Handle<Tray>>,
    visible: bool,
    shown: bool,
    last_raise: Instant,
    last_check: Instant,
}

impl PetWindow {
    pub fn new() -> Result<Self, String> {
        let events = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION;
        let sheet = Sheet::new(Touch::Solid, false, events)?;
        // Tepsisi olmayan masaüstlerinde karakter yine çalışır.
        let tray = Tray { icon: Vec::new(), tip: "Masaüstü karakteri".into() };
        let tray = tray.assume_sni_available(true).spawn().ok();
        Ok(PetWindow {
            sheet,
            shared: Shared::default(),
            tray,
            visible: true,
            shown: false,
            last_raise: Instant::now(),
            last_check: Instant::now(),
        })
    }

    pub fn draw(&mut self, left: i32, top: i32, w: i32, h: i32, bgra: &[u8]) {
        if self.sheet.present(left, top, w, h, bgra) && self.visible && !self.shown {
            self.sheet.show();
            self.sheet.stack(StackMode::ABOVE);
            self.shown = true;
        }
    }

    /// Tepsi simgesini ve üstüne gelince çıkan yazıyı değiştirir; `px`: `side` x `side`, düz alfalı BGRA.
    pub fn set_icon(&mut self, side: i32, px: &[u8], tip: &str) {
        let (Some(tray), Some(icon)) = (&self.tray, make_icon(side, px)) else { return };
        let tip = tip.to_string();
        tray.update(move |t| {
            t.icon = vec![icon];
            t.tip = tip;
        });
    }

    pub fn set_visible(&mut self, v: bool) {
        if v == self.visible {
            return;
        }
        self.visible = v;
        if !v {
            self.shared.cancel();
            self.sheet.hide();
            self.shown = false;
        } else if self.sheet.drawn() {
            // Henüz çizilmediyse ilk draw gösterir.
            self.sheet.show();
            self.sheet.stack(StackMode::ABOVE);
            self.shown = true;
        }
    }

    /// Bekleyen olayları işler.
    pub fn poll(&mut self) -> Vec<UiEvent> {
        let x = self.sheet.x();
        for event in self.sheet.take() {
            self.shared.feed(&event);
        }
        for event in x.take(x.listener) {
            let Event::ClientMessage(e) = event else { continue };
            if e.type_ != x.atoms._MASAUSTU_KARAKTER_KOMUT || e.format != 32 {
                continue;
            }
            self.shared.events.extend(match e.data.as_data32()[0] as usize {
                TRAY_CLICK => Some(UiEvent::Tray),
                TRAY_PANEL => Some(UiEvent::OpenPanel(true)),
                CMD_PANEL => Some(UiEvent::OpenPanel(false)),
                CMD_SHOW => Some(UiEvent::Show),
                id => command(id).map(UiEvent::Menu),
            });
        }
        // Başka "hep üstte" pencereler öne geçebilir.
        if self.shown && self.last_raise.elapsed() > Duration::from_secs(2) {
            self.last_raise = Instant::now();
            self.sheet.stack(StackMode::ABOVE);
        }
        if self.last_check.elapsed() > Duration::from_secs(1) {
            self.last_check = Instant::now();
            if x.lost() {
                self.shared.events.push(UiEvent::Menu(MenuCmd::Quit));
            }
        }
        std::mem::take(&mut self.shared.events)
    }

    pub fn hwnd(&self) -> Id {
        self.sheet.id
    }
}

impl Drop for PetWindow {
    fn drop(&mut self) {
        if let Some(tray) = &self.tray {
            tray.shutdown().wait();
        }
    }
}

impl Shared {
    /// Basılı tutarken sunucu fareyi bu pencerede tutar; ayrıca yakalamak gerekmez.
    fn feed(&mut self, event: &Event) {
        match event {
            Event::ButtonPress(e) if e.detail == 1 => {
                self.button_down(Sample { t: e.time, x: e.root_x.into(), y: e.root_y.into() });
            }
            Event::ButtonRelease(e) if e.detail == 1 => {
                self.button_up(Sample { t: e.time, x: e.root_x.into(), y: e.root_y.into() });
            }
            Event::ButtonRelease(e) if e.detail == 3 && self.press.is_none() => {
                self.events.push(UiEvent::OpenPanel(false));
            }
            Event::MotionNotify(e) => {
                self.mouse_move(Sample { t: e.time, x: e.root_x.into(), y: e.root_y.into() });
            }
            _ => {}
        }
    }
}

/// Karakterden ayrı çizilen tek resim: top, ip, uçan süs.
pub struct Overlay {
    sheet: Sheet,
    layer: Layer,
    shown: bool,
}

impl Overlay {
    pub fn new(layer: Layer) -> Result<Self, String> {
        // Tuş olayı istenmezse tıklama masaüstüne geçer.
        let (touch, events) = match layer {
            Layer::Touchable => (Touch::Solid, EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE),
            _ => (Touch::Through, EventMask::NO_EVENT),
        };
        Ok(Overlay { sheet: Sheet::new(touch, false, events)?, layer, shown: false })
    }

    pub fn hwnd(&self) -> Id {
        self.sheet.id
    }

    pub fn draw(&mut self, left: i32, top: i32, w: i32, h: i32, bgra: &[u8]) {
        if self.sheet.present(left, top, w, h, bgra) && !self.shown {
            self.shown = true;
            self.sheet.show();
            self.sheet.stack(if self.layer == Layer::Desktop { StackMode::BELOW } else { StackMode::ABOVE });
        }
        if self.layer == Layer::Touchable {
            // Basış `left_button` ile okunur; biriken olaylar atılır.
            self.sheet.take();
        }
    }

    pub fn hide(&mut self) {
        if self.shown {
            self.shown = false;
            self.sheet.hide();
        }
    }

    /// İmleç bu resmin dolu pikselinin üstünde mi.
    pub fn under_cursor(&self) -> bool {
        self.shown && self.sheet.x().pointer().is_some_and(|p| p.child == self.sheet.id)
    }
}

/// Sol fare tuşu şu an basılı mı.
pub fn left_button() -> bool {
    x11::get().and_then(x11::X::pointer).is_some_and(|p| p.mask.contains(KeyButMask::BUTTON1))
}

pub fn cursor() -> (f32, f32) {
    x11::get()
        .and_then(x11::X::pointer)
        .map_or((0.0, 0.0), |p| (f32::from(p.root_x), f32::from(p.root_y)))
}

fn make_icon(side: i32, px: &[u8]) -> Option<ksni::Icon> {
    if side <= 0 || px.len() != (side * side * 4) as usize {
        return None;
    }
    // Tepsi ARGB ister.
    let data = px.as_chunks::<4>().0.iter().flat_map(|p| [p[3], p[2], p[1], p[0]]).collect();
    Some(ksni::Icon { width: side, height: side, data })
}

/// Kareleri eşit aralıklarla uyandırır.
#[derive(Default)]
pub struct Pacer;

impl Pacer {
    /// `since` anından `ms` sonrasına veya bir olay gelene kadar bekler.
    pub fn wait(&self, since: Instant, ms: u32) {
        let left = Duration::from_millis(u64::from(ms)).saturating_sub(since.elapsed()).max(Duration::from_millis(1));
        match x11::get() {
            Some(x) => x.wait(left),
            None => std::thread::sleep(left),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_is_argb_and_needs_matching_pixels() {
        assert!(make_icon(16, &[0; 10]).is_none() && make_icon(0, &[]).is_none());
        assert_eq!(make_icon(1, &[1, 2, 3, 4]).unwrap().data, [4, 3, 2, 1]);
    }
}
