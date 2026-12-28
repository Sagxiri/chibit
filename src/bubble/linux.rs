//! Balonun Linux penceresi ve yazısı.

use x11rb::protocol::xproto::{EventMask, StackMode};

use super::*;
use crate::text::Face;
use crate::x11::{Sheet, Touch};

pub(super) struct Shell(Sheet);

impl Shell {
    pub(super) fn new() -> Result<Self, String> {
        Sheet::new(Touch::Through, false, EventMask::NO_EVENT).map(Shell)
    }

    pub(super) fn id(&self) -> Id {
        self.0.id
    }

    pub(super) fn show(&mut self) {
        self.0.show();
        self.0.stack(StackMode::ABOVE);
    }

    pub(super) fn hide(&mut self) {
        self.0.hide();
    }

    pub(super) fn shift(&mut self, left: i32, top: i32) {
        self.0.shift(left, top);
    }

    pub(super) fn present(&mut self, left: i32, top: i32, w: i32, h: i32, px: &[u8]) -> bool {
        self.0.present(left, top, w, h, px)
    }
}

/// Balon yazısının ölçüleri.
pub(super) struct Type(Face);

impl Type {
    pub(super) fn new(dpi: f32) -> Option<Self> {
        Face::new((FONT_PX * dpi).round(), 400).map(Type)
    }

    pub(super) fn width(&self, s: &str) -> i32 {
        self.0.width(s)
    }

    pub(super) fn line_height(&self) -> i32 {
        self.0.height()
    }
}

/// Yazının kapsama maskesi (0 boş, 255 dolu), pencere boyutunda.
pub(super) fn text_mask(block: &Block, s: &Shape, dpi: f32) -> Option<Vec<u8>> {
    let face = Type::new(dpi)?.0;
    let mut mask = vec![0u8; s.win_w.max(0) as usize * s.win_h.max(0) as usize];
    let left = s.pad + (s.body_w - block.width) / 2;
    let top = s.pad + (s.body_h - block.height) / 2;
    for (i, line) in block.lines.iter().enumerate() {
        face.draw(line, left, top + block.line_height * i as i32, |x, y, cover| {
            if x >= 0 && y >= 0 && x < s.win_w && y < s.win_h {
                let at = &mut mask[(y * s.win_w + x) as usize];
                *at = (*at).max(cover);
            }
        });
    }
    Some(mask)
}
