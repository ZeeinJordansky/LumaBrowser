use crate::model::{Bookmark, HistoryEntry};
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Default, Debug)]
pub struct ImportResult {
    pub sources: Vec<String>,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
}

pub fn import_browser_data() -> ImportResult {
    let mut result = ImportResult::default();
    let mut seen_bookmarks = HashSet::new();
    let mut seen_history = HashSet::new();

    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        for (name, root) in [
            ("Chrome", local.join("Google/Chrome/User Data")),
            ("Edge", local.join("Microsoft/Edge/User Data")),
        ] {
            if root.is_dir() {
                let mut imported_any = false;
                for profile in chromium_profiles(&root) {
                    let bookmarks = profile.join("Bookmarks");
                    if import_chromium_bookmarks(&bookmarks, &mut result.bookmarks, &mut seen_bookmarks) {
                        imported_any = true;
                    }
                    let history = profile.join("History");
                    if import_chromium_history(&history, &mut result.history, &mut seen_history) {
                        imported_any = true;
                    }
                }
                if imported_any {
                    result.sources.push(name.to_owned());
                }
            }
        }
    }

    if let Some(roaming) = std::env::var_os("APPDATA").map(PathBuf::from) {
        let firefox_profiles = roaming.join("Mozilla/Firefox/Profiles");
        if let Ok(entries) = fs::read_dir(firefox_profiles) {
            let mut imported_any = false;
            for entry in entries.flatten() {
                let places = entry.path().join("places.sqlite");
                if places.is_file() {
                    let bookmark_count = result.bookmarks.len();
                    let history_count = result.history.len();
                    import_firefox_places(
                        &places,
                        &mut result.bookmarks,
                        &mut result.history,
                        &mut seen_bookmarks,
                        &mut seen_history,
                    );
                    imported_any |= result.bookmarks.len() > bookmark_count
                        || result.history.len() > history_count;
                }
            }
            if imported_any {
                result.sources.push("Firefox".to_owned());
            }
        }
    }

    result.bookmarks.truncate(5000);
    result.history.truncate(500);
    result
}

fn chromium_profiles(root: &Path) -> Vec<PathBuf> {
    let mut profiles = Vec::new();
    for candidate in [root.join("Default"), root.join("Profile 1"), root.join("Profile 2"), root.join("Profile 3")] {
        if candidate.is_dir() {
            profiles.push(candidate);
        }
    }

    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = path.file_name().and_then(|value| value.to_str()).unwrap_or_default();
            if name.starts_with("Profile ") && !profiles.contains(&path) {
                profiles.push(path);
            }
        }
    }
    profiles
}

fn import_chromium_bookmarks(path: &Path, out: &mut Vec<Bookmark>, seen: &mut HashSet<String>) -> bool {
    let Ok(bytes) = fs::read(path) else {
        return false;
    };
    let Ok(json) = serde_json::from_slice::<Value>(&bytes) else {
        return false;
    };
    let before = out.len();
    if let Some(roots) = json.get("roots") {
        collect_chromium_bookmarks(roots, out, seen);
    }
    out.len() > before
}

fn collect_chromium_bookmarks(node: &Value, out: &mut Vec<Bookmark>, seen: &mut HashSet<String>) {
    if let Some(items) = node.as_array() {
        for item in items {
            collect_chromium_bookmarks(item, out, seen);
        }
        return;
    }

    if let Some(children) = node.get("children") {
        collect_chromium_bookmarks(children, out, seen);
    }

    if node.get("type").and_then(Value::as_str) == Some("url") {
        if let (Some(title), Some(url)) = (
            node.get("name").and_then(Value::as_str),
            node.get("url").and_then(Value::as_str),
        ) {
            if is_http_url(url) && seen.insert(url.to_owned()) {
                out.push(Bookmark {
                    title: title.to_owned(),
                    url: url.to_owned(),
                });
            }
        }
    }
}

fn import_chromium_history(path: &Path, out: &mut Vec<HistoryEntry>, seen: &mut HashSet<String>) -> bool {
    with_readonly_database(path, |connection| {
        let mut statement = connection.prepare(
            "SELECT title, url, last_visit_time FROM urls
             WHERE url LIKE 'http%' ORDER BY last_visit_time DESC LIMIT 500"
        )?;
        let rows = statement.query_map([], |row| {
            let title: Option<String> = row.get(0)?;
            let url: String = row.get(1)?;
            let timestamp: i64 = row.get(2)?;
            Ok((title.unwrap_or_default(), url, chrome_time_to_unix(timestamp)))
        })?;

        let before = out.len();
        for row in rows.flatten() {
            let (title, url, visited_at) = row;
            if is_http_url(&url) && seen.insert(url.clone()) {
                out.push(HistoryEntry {
                    title: if title.trim().is_empty() { url.clone() } else { title },
                    url,
                    visited_at,
                });
            }
        }
        Ok(out.len() > before)
    }).unwrap_or(false)
}

fn import_firefox_places(
    path: &Path,
    bookmarks: &mut Vec<Bookmark>,
    history: &mut Vec<HistoryEntry>,
    seen_bookmarks: &mut HashSet<String>,
    seen_history: &mut HashSet<String>,
) {
    let _ = with_readonly_database(path, |connection| {
        let mut bookmark_statement = connection.prepare(
            "SELECT b.title, p.url FROM moz_bookmarks b
             JOIN moz_places p ON b.fk = p.id
             WHERE b.type = 1 AND p.url LIKE 'http%' LIMIT 5000"
        )?;
        let rows = bookmark_statement.query_map([], |row| {
            Ok((row.get::<_, Option<String>>(0)?.unwrap_or_default(), row.get::<_, String>(1)?))
        })?;
        for row in rows.flatten() {
            let (title, url) = row;
            if is_http_url(&url) && seen_bookmarks.insert(url.clone()) {
                bookmarks.push(Bookmark {
                    title: if title.trim().is_empty() { url.clone() } else { title },
                    url,
                });
            }
        }

        let mut history_statement = connection.prepare(
            "SELECT p.title, p.url, MAX(v.visit_date) FROM moz_historyvisits v
             JOIN moz_places p ON v.place_id = p.id
             WHERE p.url LIKE 'http%' GROUP BY p.id
             ORDER BY MAX(v.visit_date) DESC LIMIT 500"
        )?;
        let rows = history_statement.query_map([], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?;
        for row in rows.flatten() {
            let (title, url, timestamp) = row;
            if is_http_url(&url) && seen_history.insert(url.clone()) {
                history.push(HistoryEntry {
                    title: if title.trim().is_empty() { url.clone() } else { title },
                    url,
                    visited_at: (timestamp / 1_000_000).max(0) as u64,
                });
            }
        }
        Ok(())
    });
}

fn with_readonly_database<T>(
    source: &Path,
    action: impl FnOnce(&Connection) -> rusqlite::Result<T>,
) -> Option<T> {
    if !source.is_file() {
        return None;
    }

    let temporary = std::env::temp_dir().join(format!(
        "lumabrowser-import-{}-{}.sqlite",
        std::process::id(),
        source.file_name().and_then(|name| name.to_str()).unwrap_or("db")
    ));
    fs::copy(source, &temporary).ok()?;

    let result = (|| {
        let connection = Connection::open_with_flags(
            &temporary,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        action(&connection)
    })();

    let _ = fs::remove_file(temporary);
    result.ok()
}

fn chrome_time_to_unix(value: i64) -> u64 {
    const WINDOWS_EPOCH_OFFSET_SECONDS: i64 = 11_644_473_600;
    (value / 1_000_000 - WINDOWS_EPOCH_OFFSET_SECONDS).max(0) as u64
}

fn is_http_url(value: &str) -> bool {
    url::Url::parse(value)
        .map(|url| matches!(url.scheme(), "http" | "https"))
        .unwrap_or(false)
}
