//! WebView2 runs in processes of its own (browser, renderer, GPU, …) and only tells the host
//! when one dies. Neither wry nor tauri listens for that on Windows, so this crate does.
//!
//! Only Windows has anything here; on other platforms the crate is empty.

#[cfg(windows)]
mod imp;

#[cfg(windows)]
pub use imp::*;
