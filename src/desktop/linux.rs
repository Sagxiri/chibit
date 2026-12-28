//! Linux'ta masaüstü simgelerinin ortak bir arayüzü yok; karakter simge görmez, hiçbirine dokunmaz.

use super::*;

pub struct Desktop(Arc<Snapshot>);

impl Desktop {
    pub fn start(_: &Path) -> Self {
        Desktop(Arc::default())
    }

    pub fn snapshot(&self) -> Arc<Snapshot> {
        self.0.clone()
    }

    pub fn attend(&self, _: isize, _: bool, _: bool) {}

    pub fn move_icon(&self, _: &str, _: f32, _: f32) {}

    pub fn ask_cover(&self, _: &str, _: Rect) {}

    pub fn take_cover(&self) -> Option<Cover> {
        None
    }

    pub fn finish(&self) {}

    pub fn request_image(&self, _: isize) {}

    pub fn restore(&self) {}
}
