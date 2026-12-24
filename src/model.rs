use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const DEFAULT_HOME: &str = "luma://newtab";
pub const MAX_HISTORY: usize = 500;
pub const MAX_SHORTCUTS: usize = 16;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub visited_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shortcut {
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserSettings {
    pub theme: String,
    pub accent: String,
    pub low_memory_mode: bool,
    pub memory_limit_mb: u32,
    pub extensions_enabled: bool,
    pub auto_update_checks: bool,
    pub launch_on_startup: bool,
    pub search_provider: String,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_owned(),
            accent: "#69d5d9".to_owned(),
            low_memory_mode: false,
            memory_limit_mb: 1536,
            extensions_enabled: false,
            auto_update_checks: true,
            launch_on_startup: false,
            search_provider: "duckduckgo".to_owned(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserData {
    pub homepage: String,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub shortcuts: Vec<Shortcut>,
    pub settings: BrowserSettings,
    pub imported: bool,
}

impl Default for BrowserData {
    fn default() -> Self {
        Self {
            homepage: DEFAULT_HOME.to_owned(),
            bookmarks: Vec::new(),
            history: Vec::new(),
            shortcuts: vec![
                Shortcut { title: "YouTube".to_owned(), url: "https://www.youtube.com/".to_owned() },
                Shortcut { title: "GitHub".to_owned(), url: "https://github.com/".to_owned() },
                Shortcut { title: "Wikipedia".to_owned(), url: "https://www.wikipedia.org/".to_owned() },
                Shortcut { title: "Google".to_owned(), url: "https://www.google.com/".to_owned() },
            ],
            settings: BrowserSettings::default(),
            imported: false,
        }
    }
}

impl BrowserData {
    pub fn load(path: &Path) -> Self {
        let loaded = match fs::read(path) {
            Ok(bytes) => match serde_json::from_slice::<Self>(&bytes) {
                Ok(data) => data,
                Err(err) => {
                    log::warn!("Could not parse browser data: {err}");
                    Self::default()
                }
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(err) => {
                log::warn!("Could not read browser data: {err}");
                Self::default()
            }
        };

        let mut data = loaded;
        data.homepage = normalize_homepage(&data.homepage);
        data.history.truncate(MAX_HISTORY);
        data.shortcuts.truncate(MAX_SHORTCUTS);
        data.settings.memory_limit_mb = data.settings.memory_limit_mb.clamp(256, 32768);
        data
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let file_name = path.file_name().unwrap_or_default().to_string_lossy();
        let temporary_path = path.with_file_name(format!("{file_name}.{}.tmp", std::process::id()));
        let backup_path = path.with_file_name(format!("{file_name}.bak"));
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        fs::write(&temporary_path, bytes)?;

        if path.exists() {
            if backup_path.exists() {
                fs::remove_file(&backup_path)?;
            }
            fs::rename(path, &backup_path)?;
        }

        match fs::rename(&temporary_path, path) {
            Ok(()) => {
                let _ = fs::remove_file(backup_path);
                Ok(())
            }
            Err(err) => {
                if backup_path.exists() {
                    let _ = fs::rename(&backup_path, path);
                }
                let _ = fs::remove_file(&temporary_path);
                Err(err)
            }
        }
    }

    pub fn add_history(&mut self, title: String, url: String) {
        if !is_http_url(&url) {
            return;
        }

        self.history.retain(|entry| entry.url != url);
        self.history.insert(
            0,
            HistoryEntry {
                title: if title.trim().is_empty() { url.clone() } else { title },
                url,
                visited_at: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
            },
        );
        self.history.truncate(MAX_HISTORY);
    }

    pub fn add_shortcut(&mut self, shortcut: Shortcut) -> bool {
        if !is_http_url(&shortcut.url) || self.shortcuts.len() >= MAX_SHORTCUTS {
            return false;
        }
        self.shortcuts.retain(|item| item.url != shortcut.url);
        self.shortcuts.push(shortcut);
        true
    }
}

fn normalize_homepage(value: &str) -> String {
    if value == DEFAULT_HOME {
        return DEFAULT_HOME.to_owned();
    }
    if let Ok(url) = url::Url::parse(value) {
        if matches!(url.scheme(), "http" | "https") {
            return url.to_string();
        }
    }
    DEFAULT_HOME.to_owned()
}

fn is_http_url(value: &str) -> bool {
    url::Url::parse(value)
        .map(|url| matches!(url.scheme(), "http" | "https"))
        .unwrap_or(false)
}

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub install_dir: PathBuf,
    pub data_dir: PathBuf,
    pub config_file: PathBuf,
    pub webview_dir: PathBuf,
    pub extensions_dir: PathBuf,
    pub downloads_dir: PathBuf,
    pub portable: bool,
}

impl AppPaths {
    pub fn resolve() -> Self {
        let executable_dir = std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(Path::to_path_buf))
            .unwrap_or_else(std::env::temp_dir);

        let args: Vec<String> = std::env::args().collect();
        let portable = args.iter().any(|arg| arg == "--portable")
            || executable_dir.join("portable.flag").exists();

        let explicit_data_dir = args.iter().find_map(|arg| {
            arg.strip_prefix("--data-dir=")
                .map(PathBuf::from)
        });

        let installed_data_dir = installed_data_directory();

        let data_dir = if portable {
            executable_dir.join("Data")
        } else if let Some(path) = explicit_data_dir {
            path
        } else if let Some(path) = installed_data_dir {
            path
        } else if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            PathBuf::from(local).join("Jordansky").join("LumaBrowser")
        } else {
            directories::ProjectDirs::from("com", "Jordansky", "LumaBrowser")
                .map(|dirs| dirs.data_local_dir().to_path_buf())
                .unwrap_or_else(|| executable_dir.join("Data"))
        };

        let downloads_dir = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .map(|path| path.join("Downloads"))
            .filter(|path| path.is_dir())
            .unwrap_or_else(|| data_dir.join("Downloads"));

        Self {
            install_dir: executable_dir,
            config_file: data_dir.join("browser-data.json"),
            webview_dir: data_dir.join("WebView"),
            extensions_dir: data_dir.join("Extensions"),
            downloads_dir,
            data_dir,
            portable,
        }
    }

    pub fn create_directories(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.data_dir)?;
        fs::create_dir_all(&self.webview_dir)?;
        fs::create_dir_all(&self.extensions_dir)?;
        fs::create_dir_all(&self.downloads_dir)?;
        Ok(())
    }

    pub fn migrate_legacy_profile(&self) -> std::io::Result<bool> {
        let migration_flag_name = if self.portable {
            "portable-migrate-from.flag"
        } else {
            "profile-migrate-from.flag"
        };
        let mut migrated = self.migrate_previous_profile(migration_flag_name)?;

        let Some(project_dirs) = directories::ProjectDirs::from("com", "Jordansky", "LumaBrowser") else {
            return Ok(migrated);
        };

        let legacy_config = project_dirs.config_dir().join("browser-data.json");
        let legacy_webview = project_dirs.data_local_dir().join("webview-profile");

        if !self.config_file.exists() && legacy_config.is_file() {
            if let Some(parent) = self.config_file.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&legacy_config, &self.config_file)?;
            if let Err(error) = fs::remove_file(&legacy_config) {
                log::warn!("Copied legacy settings but could not remove the old file: {error}");
            }
            migrated = true;
        }

        migrated |= copy_directory_if_empty(&legacy_webview, &self.webview_dir, true)?;
        Ok(migrated)
    }

    fn migrate_previous_profile(&self, flag_name: &str) -> std::io::Result<bool> {
        let migration_flag = self.install_dir.join(flag_name);
        if !migration_flag.is_file() {
            return Ok(false);
        }

        let raw_path = fs::read_to_string(&migration_flag)?;
        let source_path = PathBuf::from(raw_path.trim_start_matches('\u{feff}').trim());
        if !source_path.is_dir() {
            let _ = fs::remove_file(&migration_flag);
            return Ok(false);
        }

        let source_canonical = fs::canonicalize(&source_path)?;
        let destination_canonical = fs::canonicalize(&self.data_dir)?;
        if source_canonical == destination_canonical {
            let _ = fs::remove_file(&migration_flag);
            return Ok(false);
        }

        let mut migrated = false;
        let old_settings = source_path.join("browser-data.json");
        if !self.config_file.exists() && old_settings.is_file() {
            fs::copy(&old_settings, &self.config_file)?;
            migrated = true;
        }

        migrated |= copy_directory_if_empty(&source_path.join("WebView"), &self.webview_dir, false)?;
        migrated |= copy_directory_if_empty(&source_path.join("Extensions"), &self.extensions_dir, false)?;

        if let Err(error) = fs::remove_file(&migration_flag) {
            log::warn!("Could not remove the profile migration flag: {error}");
        }

        if migrated {
            log::info!("Migrated the previous browser profile into the selected data directory");
        }
        Ok(migrated)
    }

}

fn copy_directory_if_empty(
    source: &Path,
    destination: &Path,
    remove_source_after_copy: bool,
) -> std::io::Result<bool> {
    if !source.is_dir() {
        return Ok(false);
    }

    let destination_is_empty = fs::read_dir(destination)
        .map(|mut entries| entries.next().is_none())
        .unwrap_or(false);
    if !destination_is_empty {
        return Ok(false);
    }

    copy_directory_contents(source, destination)?;
    if remove_source_after_copy {
        if let Err(error) = fs::remove_dir_all(source) {
            log::warn!("Copied profile data but could not remove its legacy source: {error}");
        }
    }

    Ok(true)
}

fn copy_directory_contents(source: &Path, destination: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            fs::create_dir_all(&destination_path)?;
            copy_directory_contents(&source_path, &destination_path)?;
        } else if file_type.is_file() {
            fs::copy(&source_path, &destination_path)?;
        }
    }
    Ok(())
}


#[cfg(target_os = "windows")]
fn installed_data_directory() -> Option<PathBuf> {
    use winreg::{enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE}, RegKey};

    let current_user = RegKey::predef(HKEY_CURRENT_USER);
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    let registry_key = "Software\\Jordansky\\LumaBrowser";

    let user_key = current_user.open_subkey(registry_key).ok();
    let machine_key = machine.open_subkey(registry_key).ok();

    let user_scope = user_key
        .as_ref()
        .and_then(|key| key.get_value::<String, _>("InstallScope").ok());
    let machine_scope = machine_key
        .as_ref()
        .and_then(|key| key.get_value::<String, _>("InstallScope").ok());

    let user_value = user_key
        .as_ref()
        .and_then(|key| key.get_value::<String, _>("DataDirectory").ok());
    let machine_value = machine_key
        .as_ref()
        .and_then(|key| key.get_value::<String, _>("DataDirectory").ok());

    let value = if user_scope.as_deref() == Some("User") {
        user_value.or(machine_value)
    } else if machine_scope.as_deref() == Some("Machine") {
        machine_value.or(user_value)
    } else {
        user_value.or(machine_value)
    }?;

    if value.trim().is_empty() {
        return None;
    }

    let mut expanded = value;
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        expanded = expanded.replace("@LOCALAPPDATA@", &local);
    }
    if let Ok(program_data) = std::env::var("PROGRAMDATA") {
        expanded = expanded.replace("@PROGRAMDATA@", &program_data);
    }
    if let Ok(username) = std::env::var("USERNAME") {
        expanded = expanded.replace("@USERNAME@", &username);
    }

    Some(PathBuf::from(expanded))
}
#[cfg(not(target_os = "windows"))]
fn installed_data_directory() -> Option<PathBuf> {
    None
}
