//! Tuvale yazı basma.

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::Pen;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::Pen;
#[cfg(target_os = "linux")]
pub(crate) use linux::Face;
