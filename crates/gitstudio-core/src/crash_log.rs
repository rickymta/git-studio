//! `crashes.jsonl`, next to settings.json: one line for each time the interface died (a WebView2
//! process gone, an error React could not render past), so a blank window leaves a trace.
//! It stays on this computer.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;

use serde_json::json;

use crate::error::Result;
use crate::settings;

/// Past this size the oldest half of the entries is dropped.
const MAX_BYTES: u64 = 256 * 1024;
/// Longest detail (an error with its stack) kept per entry, in characters.
const MAX_DETAIL: usize = 4000;

/// One writer at a time: the shell and the interface may report together.
static LOCK: Mutex<()> = Mutex::new(());

pub fn append_in(dir: &Path, source: &str, detail: &str) -> Result<()> {
    let _g = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let entry = json!({
        "at": at,
        "version": env!("CARGO_PKG_VERSION"),
        "source": source,
        "detail": detail.chars().take(MAX_DETAIL).collect::<String>(),
    });
    fs::create_dir_all(dir)?;
    let file = dir.join("crashes.jsonl");
    if fs::metadata(&file).is_ok_and(|m| m.len() > MAX_BYTES) {
        let text = fs::read_to_string(&file)?;
        let lines: Vec<&str> = text.lines().collect();
        fs::write(&file, lines[lines.len() / 2..].join("\n") + "\n")?;
    }
    let mut out = OpenOptions::new().create(true).append(true).open(&file)?;
    writeln!(out, "{entry}")?;
    Ok(())
}

pub fn append(source: &str, detail: &str) -> Result<()> {
    append_in(&settings::dir(), source, detail)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn entries(dir: &Path) -> Vec<Value> {
        fs::read_to_string(dir.join("crashes.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    #[test]
    fn adds_one_line_per_crash_in_a_folder_that_may_not_exist_yet() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("GitStudio");
        append_in(&dir, "webview", "renderer exited\nexit code 5").unwrap();
        append_in(&dir, "interface", "TypeError").unwrap();
        let all = entries(&dir);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0]["source"], "webview");
        assert_eq!(all[0]["detail"], "renderer exited\nexit code 5");
        assert_eq!(all[0]["version"], env!("CARGO_PKG_VERSION"));
        assert!(all[0]["at"].as_i64().unwrap() > 1_700_000_000_000);
        assert_eq!(all[1]["source"], "interface");
    }

    #[test]
    fn a_long_detail_is_cut_between_characters() {
        let tmp = tempfile::tempdir().unwrap();
        append_in(tmp.path(), "interface", &"ệ".repeat(MAX_DETAIL + 10)).unwrap();
        let detail = entries(tmp.path())[0]["detail"]
            .as_str()
            .unwrap()
            .to_string();
        assert_eq!(detail.chars().count(), MAX_DETAIL);
    }

    #[test]
    fn a_crash_loop_cannot_grow_the_file_forever_and_keeps_the_newest() {
        let tmp = tempfile::tempdir().unwrap();
        for i in 0..200 {
            let detail = format!("{i} {}", "x".repeat(3000));
            append_in(tmp.path(), "webview", &detail).unwrap();
        }
        let size = fs::metadata(tmp.path().join("crashes.jsonl"))
            .unwrap()
            .len();
        assert!(size <= MAX_BYTES + 4096, "{size}");
        let all = entries(tmp.path());
        assert!(all.len() > 20, "{}", all.len());
        let last = all.last().unwrap()["detail"].as_str().unwrap();
        assert!(last.starts_with("199 "), "{last}");
    }
}
