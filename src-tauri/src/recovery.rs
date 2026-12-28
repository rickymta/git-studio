//! Brings the interface back when WebView2's processes die (Windows).
//!
//! WebView2 draws the window from processes of its own. When one crashes (a faulty driver is
//! enough) nothing reloads it by itself: GitStudio kept running behind a blank white window.
//! macOS and Linux need nothing here, Tauri already reloads a dead web view there.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// This many recoveries within `WINDOW` are tried before asking the user what to do.
const LIMIT: usize = 3;
const WINDOW: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dead {
    /// The page's process: the web view still works and can load the page again.
    Renderer,
    /// The whole browser: the web view is gone and needs a new window.
    Browser,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// A recovery is already under way.
    Ignore,
    Reload,
    Recreate,
    /// It keeps dying: ask the user instead of looping.
    Ask,
}

pub struct Policy {
    recent: VecDeque<Instant>,
    busy: bool,
}

impl Policy {
    pub const fn new() -> Self {
        Policy {
            recent: VecDeque::new(),
            busy: false,
        }
    }

    pub fn on_death(&mut self, dead: Dead, now: Instant) -> Action {
        if self.busy {
            return Action::Ignore;
        }
        self.recent.retain(|t| now.duration_since(*t) < WINDOW);
        if self.recent.len() >= LIMIT {
            self.busy = true;
            return Action::Ask;
        }
        self.recent.push_back(now);
        match dead {
            Dead::Renderer => Action::Reload,
            Dead::Browser => {
                self.busy = true;
                Action::Recreate
            }
        }
    }

    /// The user chose to try again: start counting afresh.
    pub fn retry(&mut self) {
        self.recent.clear();
    }

    /// The new window is up.
    pub fn done(&mut self) {
        self.busy = false;
    }

    /// The window is being replaced (or the user is being asked): closing it must not quit.
    pub fn busy(&self) -> bool {
        self.busy
    }
}

#[cfg(windows)]
pub use shell::{keeps_running, watch};

#[cfg(windows)]
mod shell {
    use std::sync::{Mutex, MutexGuard};
    use std::time::{Duration, Instant};

    use gitstudio_core::{crash_log, history};
    use gitstudio_webview_win::{Failed, Kind, on_process_failed};
    use tauri::{
        AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow, WebviewWindowBuilder,
    };
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

    use super::{Action, Dead, Policy};
    use crate::MAIN;

    static POLICY: Mutex<Policy> = Mutex::new(Policy::new());

    fn policy() -> MutexGuard<'static, Policy> {
        POLICY.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn log(detail: &str) {
        let _ = crash_log::append("webview", detail);
    }

    /// Whether the app must outlive its window right now (it is about to get a new one).
    pub fn keeps_running() -> bool {
        policy().busy()
    }

    /// Recover `window` whenever one of its WebView2 processes dies.
    pub fn watch(window: &WebviewWindow) {
        let app = window.app_handle().clone();
        let watching = window.with_webview(move |webview| {
            if let Err(e) = on_process_failed(&webview.controller(), move |f| failed(&app, f)) {
                log(&format!("cannot watch the WebView2 processes: {e}"));
            }
        });
        if let Err(e) = watching {
            log(&format!("cannot reach the web view: {e}"));
        }
    }

    fn failed(app: &AppHandle, failure: Failed) {
        let dead = match failure.kind {
            Kind::Renderer => Some(Dead::Renderer),
            Kind::Browser => Some(Dead::Browser),
            // WebView2 restarts its helpers (GPU, utility) itself; a busy page may still answer.
            Kind::Unresponsive | Kind::Helper => None,
        };
        let action = dead.map_or(Action::Ignore, |d| policy().on_death(d, Instant::now()));
        // Off WebView2's callback, which must return first; the calls below also wait for the
        // main thread this runs on.
        let app = app.clone();
        std::thread::spawn(move || {
            log(&format!("{failure:?} -> {action:?}"));
            match action {
                Action::Ignore => {}
                Action::Reload => reload(&app),
                Action::Recreate => recreate(&app),
                Action::Ask => ask(&app),
            }
        });
    }

    fn reload(app: &AppHandle) {
        if let Some(Err(e)) = app.get_webview_window(MAIN).map(|w| w.reload()) {
            log(&format!("reload failed: {e}"));
            // The web view itself is unusable.
            if policy().on_death(Dead::Browser, Instant::now()) == Action::Recreate {
                recreate(app);
            }
        }
    }

    /// Where the window was, so its replacement takes the same place.
    struct Place {
        position: PhysicalPosition<i32>,
        size: PhysicalSize<u32>,
        maximized: bool,
        minimized: bool,
    }

    impl Place {
        fn of(window: &WebviewWindow) -> tauri::Result<Self> {
            Ok(Place {
                position: window.outer_position()?,
                size: window.inner_size()?,
                maximized: window.is_maximized()?,
                minimized: window.is_minimized()?,
            })
        }

        fn apply(&self, window: &WebviewWindow) -> tauri::Result<()> {
            // A minimized window reports a position far off screen.
            if self.minimized {
                return crate::fit_to_screen(window);
            }
            window.set_size(self.size)?;
            window.set_position(self.position)?;
            if self.maximized {
                window.maximize()?;
            }
            window.show()
        }
    }

    /// Replace the window: a web view whose browser process is gone cannot be used again.
    fn recreate(app: &AppHandle) {
        let old = app.get_webview_window(MAIN);
        let place = old.as_ref().and_then(|w| Place::of(w).ok());
        if let Some(w) = old {
            let _ = w.destroy();
        }
        // The label is free once the old window is really gone.
        for _ in 0..250 {
            if app.get_webview_window(MAIN).is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // The dead browser may hold its data folder a moment longer.
        for attempt in 1..=3 {
            match build(app) {
                Ok(window) => {
                    policy().done();
                    watch(&window);
                    let placed = match &place {
                        Some(p) => p.apply(&window),
                        None => crate::fit_to_screen(&window),
                    };
                    if placed.is_err() {
                        let _ = window.show();
                    }
                    return;
                }
                Err(e) => log(&format!("new window, attempt {attempt}: {e}")),
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        ask(app);
    }

    fn build(app: &AppHandle) -> tauri::Result<WebviewWindow> {
        let windows = &app.config().app.windows;
        let config = windows
            .iter()
            .find(|w| w.label == MAIN)
            .ok_or(tauri::Error::WindowNotFound)?;
        WebviewWindowBuilder::from_config(app, config)?.build()
    }

    /// A native dialog, as the interface cannot show anything any more.
    fn ask(app: &AppHandle) {
        let vietnamese = history::state_load()
            .get("gitstudio.lang")
            .and_then(|v| v.as_str())
            == Some("vi");
        let (text, retry, quit) = if vietnamese {
            (
                "Phần hiển thị (WebView2) của GitStudio liên tục bị dừng, nên cửa sổ không vẽ được \
                 giao diện.\n\nNếu các ứng dụng khác cũng bị lỗi, nguyên nhân thường là driver \
                 hoặc phần cứng của máy. Chi tiết được ghi trong:",
                "Thử lại",
                "Đóng GitStudio",
            )
        } else {
            (
                "GitStudio's display (WebView2) keeps stopping, so the window cannot be drawn.\n\n\
                 If other apps are crashing too, the cause is usually a driver or the computer's \
                 hardware. Details are in:",
                "Try again",
                "Close GitStudio",
            )
        };
        let file = gitstudio_core::settings::dir().join("crashes.jsonl");
        let app_ = app.clone();
        app.dialog()
            .message(format!("{text}\n{}", file.display()))
            .title("GitStudio")
            .kind(MessageDialogKind::Error)
            .buttons(MessageDialogButtons::OkCancelCustom(
                retry.into(),
                quit.into(),
            ))
            .show(move |again| {
                if again {
                    policy().retry();
                    std::thread::spawn(move || recreate(&app_));
                } else {
                    app_.exit(0);
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(start: Instant, secs: u64) -> Instant {
        start + Duration::from_secs(secs)
    }

    #[test]
    fn a_dead_page_is_reloaded_and_a_dead_browser_gets_a_new_window() {
        let t = Instant::now();
        assert_eq!(Policy::new().on_death(Dead::Renderer, t), Action::Reload);
        assert_eq!(Policy::new().on_death(Dead::Browser, t), Action::Recreate);
    }

    #[test]
    fn deaths_while_the_window_is_being_replaced_are_ignored() {
        let t = Instant::now();
        let mut p = Policy::new();
        p.on_death(Dead::Browser, t);
        assert!(p.busy());
        assert_eq!(p.on_death(Dead::Renderer, t), Action::Ignore);
        assert_eq!(p.on_death(Dead::Browser, t), Action::Ignore);
        p.done();
        assert!(!p.busy());
        assert_eq!(p.on_death(Dead::Browser, after(t, 1)), Action::Recreate);
    }

    #[test]
    fn a_reload_does_not_hide_the_browser_dying_right_after() {
        let t = Instant::now();
        let mut p = Policy::new();
        assert_eq!(p.on_death(Dead::Renderer, t), Action::Reload);
        assert!(!p.busy());
        assert_eq!(p.on_death(Dead::Browser, t), Action::Recreate);
    }

    #[test]
    fn a_crash_loop_ends_in_a_question_asked_once() {
        let t = Instant::now();
        let mut p = Policy::new();
        for i in 0..3 {
            assert_eq!(p.on_death(Dead::Renderer, after(t, i)), Action::Reload);
        }
        assert_eq!(p.on_death(Dead::Renderer, after(t, 4)), Action::Ask);
        assert!(p.busy());
        assert_eq!(p.on_death(Dead::Browser, after(t, 5)), Action::Ignore);
    }

    #[test]
    fn trying_again_counts_afresh() {
        let t = Instant::now();
        let mut p = Policy::new();
        for i in 0..4 {
            p.on_death(Dead::Renderer, after(t, i));
        }
        p.retry();
        assert!(p.busy(), "still busy until the new window is up");
        p.done();
        assert_eq!(p.on_death(Dead::Renderer, after(t, 6)), Action::Reload);
    }

    #[test]
    fn crashes_far_apart_never_add_up() {
        let t = Instant::now();
        let mut p = Policy::new();
        for i in 0..20 {
            assert_eq!(p.on_death(Dead::Renderer, after(t, i * 61)), Action::Reload);
        }
    }
}
