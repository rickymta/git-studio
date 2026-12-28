use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::ProcessFailedEventHandler;
use windows_core::{Interface, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The browser process: every web view of the app is closed for good.
    Browser,
    /// The page's process: the page is blank until it is loaded again.
    Renderer,
    /// The page has not answered for a while; it may still come back.
    Unresponsive,
    /// GPU, utility, a frame's renderer, …: WebView2 replaces these itself.
    Helper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Failed {
    pub kind: Kind,
    /// `COREWEBVIEW2_PROCESS_FAILED_KIND`, to tell the helpers apart in the log.
    pub raw_kind: i32,
    /// `COREWEBVIEW2_PROCESS_FAILED_REASON`; `None` on runtimes too old to tell.
    pub reason: Option<i32>,
    pub exit_code: Option<i32>,
}

fn kind_of(raw: COREWEBVIEW2_PROCESS_FAILED_KIND) -> Kind {
    match raw {
        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => Kind::Browser,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => Kind::Renderer,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE => Kind::Unresponsive,
        _ => Kind::Helper,
    }
}

fn read(args: &ICoreWebView2ProcessFailedEventArgs) -> Result<Failed> {
    let mut raw = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
    // SAFETY: `args` is live for the whole callback and `raw` outlives the call that fills it.
    unsafe { args.ProcessFailedKind(&mut raw)? };
    let (mut reason, mut exit_code) = (None, None);
    if let Ok(more) = args.cast::<ICoreWebView2ProcessFailedEventArgs2>() {
        let mut r = COREWEBVIEW2_PROCESS_FAILED_REASON::default();
        let mut code = 0i32;
        // SAFETY: as above; both locals outlive the calls that fill them.
        unsafe {
            reason = more.Reason(&mut r).is_ok().then_some(r.0);
            exit_code = more.ExitCode(&mut code).is_ok().then_some(code);
        }
    }
    Ok(Failed {
        kind: kind_of(raw),
        raw_kind: raw.0,
        reason,
        exit_code,
    })
}

/// Call `f` whenever a process behind `controller`'s web view dies or stops answering, for as
/// long as that web view exists. Must be called on the thread that created it; `f` runs there
/// too, inside WebView2's callback, so it must return quickly and not touch the web view.
pub fn on_process_failed(
    controller: &ICoreWebView2Controller,
    f: impl Fn(Failed) + 'static,
) -> Result<()> {
    let handler = ProcessFailedEventHandler::create(Box::new(move |_, args| {
        if let Some(args) = args {
            f(read(&args)?);
        }
        Ok(())
    }));
    let mut token = 0i64;
    // SAFETY: `controller` is a live COM object used on its own thread; WebView2 keeps its own
    // reference to `handler`, and `token` outlives the call that fills it.
    unsafe {
        controller
            .CoreWebView2()?
            .add_ProcessFailed(&handler, &mut token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_dead_page_or_browser_needs_the_host() {
        for (raw, kind) in [
            (
                COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
                Kind::Browser,
            ),
            (
                COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
                Kind::Renderer,
            ),
            (
                COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE,
                Kind::Unresponsive,
            ),
            (
                COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED,
                Kind::Helper,
            ),
            (
                COREWEBVIEW2_PROCESS_FAILED_KIND_UTILITY_PROCESS_EXITED,
                Kind::Helper,
            ),
        ] {
            assert_eq!(kind_of(raw), kind);
        }
    }
}
