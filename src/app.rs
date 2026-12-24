use crate::model::{AppPaths, BrowserData, Bookmark, MAX_HISTORY};
use crate::utils::{is_safe_navigation, is_http_url as is_web_url, resolve_address, NEW_TAB_URL};
use crate::window_icon::create_window_icon;
use log::{error, info, warn};
use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        Arc,
    },
};
use winit::{
    application::ApplicationHandler, dpi::LogicalSize,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    keyboard::{KeyCode, ModifiersState, PhysicalKey},
    window::{Window, WindowId},
};
use wry::{
    dpi::{LogicalPosition, LogicalSize as WebLogicalSize},
    PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder,
};
#[cfg(target_os = "windows")]
use wry::{MemoryUsageLevel, WebViewBuilderExtWindows, WebViewExtWindows};

const APP_NAME: &str = "LumaBrowser";
const HEADER_HEIGHT: f64 = 142.0;
const PANEL_HEIGHT: f64 = 146.0;
const MAX_TABS: usize = 8;

#[derive(Debug)]
enum UserEvent {
    Ui(String),
    ChromeReady,
    PageTitle { tab_id: u64, title: String },
    PageLoad { tab_id: u64, url: String, started: bool },
    OpenNewTab(String),
    DownloadFinished { path: Option<PathBuf>, success: bool },
    UpdateResult(Result<Option<crate::updater::UpdateInfo>, String>),
    MemoryTrimmed { before_mb: u64, after_mb: u64, processes: usize },
}

struct Tab {
    id: u64,
    title: String,
    url: String,
    loading: bool,
    webview: WebView,
}

struct BrowserApp {
    proxy: EventLoopProxy<UserEvent>,
    window: Option<Window>,
    chrome: Option<WebView>,
    web_context: Option<WebContext>,
    tabs: Vec<Tab>,
    active_tab_id: Option<u64>,
    next_tab_id: u64,
    data: BrowserData,
    paths: AppPaths,
    panel: Option<String>,
    toast: String,
    update_available: Option<crate::updater::UpdateInfo>,
    update_error: Option<String>,
    memory_limit_mb: Arc<AtomicU32>,
    weak_pc_enabled: Arc<AtomicBool>,
    chrome_ready: bool,
    modifiers: ModifiersState,
    window_focused: bool,
}

impl BrowserApp {
    fn new(proxy: EventLoopProxy<UserEvent>) -> Self {
        Self {
            proxy,
            window: None,
            chrome: None,
            web_context: None,
            tabs: Vec::new(),
            active_tab_id: None,
            next_tab_id: 1,
            data: BrowserData::default(),
            paths: AppPaths::resolve(),
            panel: None,
            toast: String::new(),
            update_available: None,
            update_error: None,
            memory_limit_mb: Arc::new(AtomicU32::new(1536)),
            weak_pc_enabled: Arc::new(AtomicBool::new(false)),
            chrome_ready: false,
            modifiers: ModifiersState::empty(),
            window_focused: true,
        }
    }

    fn initialize_paths(&mut self) {
        if let Err(error) = self.paths.create_directories() {
            error!("Could not create LumaBrowser data directories: {error}");
            self.toast = format!("Не удалось создать папку данных: {error}");
        } else {
            match self.paths.migrate_legacy_profile() {
                Ok(true) => info!("Migrated browser profile from the 0.1.0 data layout"),
                Ok(false) => {}
                Err(error) => warn!("Could not migrate the legacy browser profile: {error}"),
            }
        }
        self.data = BrowserData::load(&self.paths.config_file);
        self.data.settings.launch_on_startup = !self.paths.portable
            && crate::startup::is_startup_enabled();
        self.memory_limit_mb.store(
            self.data.settings.memory_limit_mb.clamp(256, 32768),
            Ordering::Relaxed,
        );
        self.weak_pc_enabled.store(
            self.data.settings.low_memory_mode,
            Ordering::Relaxed,
        );
    }

    fn chrome_height(&self) -> f64 {
        HEADER_HEIGHT
            + if self.panel.is_some() {
                PANEL_HEIGHT
            } else {
                0.0
            }
    }

    fn chrome_bounds(&self) -> Rect {
        let width = self.logical_window_size().0;
        Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: WebLogicalSize::new(width, self.chrome_height()).into(),
        }
    }

    fn content_bounds(&self) -> Rect {
        let (width, height) = self.logical_window_size();
        let top = self.chrome_height();
        Rect {
            position: LogicalPosition::new(0.0, top).into(),
            size: WebLogicalSize::new(width.max(1.0), (height - top).max(1.0)).into(),
        }
    }

    fn logical_window_size(&self) -> (f64, f64) {
        self.window
            .as_ref()
            .map(|window| {
                let physical = window.inner_size();
                let scale = window.scale_factor().max(1.0);
                (
                    physical.width as f64 / scale,
                    physical.height as f64 / scale,
                )
            })
            .unwrap_or((1280.0, 800.0))
    }

    fn layout(&mut self) {
        let chrome_bounds = self.chrome_bounds();
        let content_bounds = self.content_bounds();

        if let Some(chrome) = &self.chrome {
            let _ = chrome.set_bounds(chrome_bounds);
        }

        for tab in &self.tabs {
            let _ = tab.webview.set_bounds(content_bounds);
            let _ = tab
                .webview
                .set_visible(Some(tab.id) == self.active_tab_id);
        }

        #[cfg(target_os = "windows")]
        self.update_memory_usage_targets();
    }

    #[cfg(target_os = "windows")]
    fn update_memory_usage_targets(&self) {
        let chrome_level = if self.window_focused && !self.data.settings.low_memory_mode {
            MemoryUsageLevel::Normal
        } else {
            MemoryUsageLevel::Low
        };

        if let Some(chrome) = &self.chrome {
            let _ = chrome.set_memory_usage_level(chrome_level);
        }

        for tab in &self.tabs {
            let reduce_memory = self.data.settings.low_memory_mode
                || !self.window_focused
                || self.active_tab_id != Some(tab.id);
            let level = if reduce_memory {
                MemoryUsageLevel::Low
            } else {
                MemoryUsageLevel::Normal
            };
            let _ = tab.webview.set_memory_usage_level(level);
        }
    }

    fn active_tab_index(&self) -> Option<usize> {
        let active_id = self.active_tab_id?;
        self.tabs.iter().position(|tab| tab.id == active_id)
    }

    fn active_tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active_tab_index()?)
    }

    fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        let index = self.active_tab_index()?;
        self.tabs.get_mut(index)
    }

    fn create_tab(&mut self, url: String) {
        if self.tabs.len() >= MAX_TABS {
            self.toast = format!("Достигнут лимит вкладок: {MAX_TABS}");
            self.update_chrome();
            return;
        }

        let bounds = self.content_bounds();
        let Some(window) = self.window.as_ref() else { return; };
        let Some(context) = self.web_context.as_mut() else { return; };

        for tab in &self.tabs {
            let _ = tab.webview.set_visible(false);
        }

        let id = self.next_tab_id;
        self.next_tab_id += 1;

        let title_proxy = self.proxy.clone();
        let load_proxy = self.proxy.clone();
        let popup_proxy = self.proxy.clone();
        let download_proxy = self.proxy.clone();
        let ipc_proxy = self.proxy.clone();
        let initial_url = if url.trim().is_empty() { NEW_TAB_URL.to_owned() } else { url };
        let downloads_directory = self.paths.downloads_dir.clone();
        let _ = fs::create_dir_all(&downloads_directory);

        let builder = WebViewBuilder::new_with_web_context(context);
        #[cfg(target_os = "windows")]
        let builder = builder
            .with_browser_extensions_enabled(self.data.settings.extensions_enabled)
            .with_extensions_path(self.paths.extensions_dir.clone());

        let builder = if initial_url == NEW_TAB_URL {
            builder.with_html(include_str!("../ui/newtab.html"))
        } else {
            builder.with_url(initial_url.clone())
        };

        let builder = builder
            .with_bounds(bounds)
            .with_visible(true)
            .with_clipboard(true)
            .with_back_forward_navigation_gestures(true)
            .with_autoplay(false)
            .with_navigation_handler(is_safe_navigation)
            .with_ipc_handler(move |request| {
                let allowed_origin = request.uri().host() == Some("tauri.localhost")
                    || request.uri().scheme_str() == Some("tauri");
                if allowed_origin {
                    let _ = ipc_proxy.send_event(UserEvent::Ui(request.body().to_owned()));
                }
            })
            .with_document_title_changed_handler(move |title| {
                let _ = title_proxy.send_event(UserEvent::PageTitle { tab_id: id, title });
            })
            .with_on_page_load_handler(move |event, url| {
                let _ = load_proxy.send_event(UserEvent::PageLoad {
                    tab_id: id,
                    url,
                    started: matches!(event, PageLoadEvent::Started),
                });
            })
            .with_new_window_req_handler(move |url, _features| {
                let _ = popup_proxy.send_event(UserEvent::OpenNewTab(url));
                wry::NewWindowResponse::Deny
            })
            .with_download_started_handler(move |_url, path| {
                let filename = path
                    .file_name()
                    .map(|name| name.to_os_string())
                    .unwrap_or_else(|| "download".into());
                *path = downloads_directory.join(filename);
                true
            })
            .with_download_completed_handler(move |_url, path, success| {
                let _ = download_proxy.send_event(UserEvent::DownloadFinished { path, success });
            });

        match builder.build_as_child(window) {
            Ok(webview) => {
                self.tabs.push(Tab {
                    id,
                    title: "Новая вкладка".to_owned(),
                    url: initial_url,
                    loading: true,
                    webview,
                });
                self.active_tab_id = Some(id);
                self.panel = None;
                self.layout();
                self.update_chrome();
                info!("Created browser tab {id}");
            }
            Err(err) => {
                error!("Could not create browser tab: {err}");
                self.toast = format!("Не удалось открыть вкладку: {err}");
                if let Some(active) = self.active_tab() {
                    let _ = active.webview.set_visible(true);
                }
                self.update_chrome();
            }
        }
    }

    fn replace_active_with_new_tab(&mut self) {
        if let Some(active_id) = self.active_tab_id {
            self.tabs.retain(|tab| tab.id != active_id);
        }
        self.active_tab_id = None;
        self.create_tab(NEW_TAB_URL.to_owned());
    }

    fn navigate_active(&mut self, input: &str) {
        let target = resolve_address(input, &self.data.settings.search_provider);
        if target == NEW_TAB_URL {
            self.replace_active_with_new_tab();
            return;
        }
        let navigation_error = if let Some(tab) = self.active_tab_mut() {
            tab.url = target.clone();
            tab.loading = true;
            tab.webview.load_url(&target).err().map(|err| err.to_string())
        } else {
            return;
        };

        if let Some(err) = navigation_error {
            error!("Navigation failed: {err}");
            self.toast = format!("Не удалось открыть страницу: {err}");
        }
        self.update_chrome();
    }

    fn switch_tab(&mut self, tab_id: u64) {
        if !self.tabs.iter().any(|tab| tab.id == tab_id) {
            return;
        }
        self.active_tab_id = Some(tab_id);
        self.layout();
        if let Some(tab) = self.active_tab() {
            let _ = tab.webview.focus();
        }
        self.update_chrome();
    }

    fn close_tab(&mut self, tab_id: u64) {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == tab_id) else {
            return;
        };

        if self.tabs.len() == 1 {
            self.replace_active_with_new_tab();
            self.update_chrome();
            return;
        }

        let was_active = self.active_tab_id == Some(tab_id);
        self.tabs.remove(index);

        if was_active {
            let next_index = index.saturating_sub(1).min(self.tabs.len() - 1);
            self.active_tab_id = Some(self.tabs[next_index].id);
        }

        self.layout();
        self.update_chrome();
    }

    fn toggle_bookmark(&mut self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let url = tab.url.clone();
        let title = tab.title.clone();

        if !is_web_url(&url) {
            self.toast = "Эту страницу нельзя добавить в закладки".to_owned();
            self.update_chrome();
            return;
        }

        if let Some(index) = self.data.bookmarks.iter().position(|item| item.url == url) {
            self.data.bookmarks.remove(index);
            self.toast = "Закладка удалена".to_owned();
        } else {
            self.data.bookmarks.insert(0, Bookmark { title, url });
            self.toast = "Страница добавлена в закладки".to_owned();
        }

        self.persist_data();
        self.update_chrome();
    }

    fn set_panel(&mut self, panel: Option<String>) {
        self.panel = panel;
        self.layout();
        self.update_chrome();
    }

    fn persist_data(&self) {
        if let Err(err) = self.data.save(&self.paths.config_file) {
            error!("Could not save browser data: {err}");
        }
    }

    fn update_chrome(&mut self) {
        if !self.chrome_ready {
            return;
        }

        let tabs: Vec<Value> = self.tabs.iter().map(|tab| json!({
            "id": tab.id,
            "title": tab.title,
            "url": tab.url,
            "loading": tab.loading,
            "active": self.active_tab_id == Some(tab.id)
        })).collect();

        let (current_url, current_title, loading, can_go_back, can_go_forward) =
            if let Some(tab) = self.active_tab() {
                (
                    tab.url.clone(),
                    tab.title.clone(),
                    tab.loading,
                    tab.webview.can_go_back().unwrap_or(false),
                    tab.webview.can_go_forward().unwrap_or(false),
                )
            } else {
                (NEW_TAB_URL.to_owned(), APP_NAME.to_owned(), false, false, false)
            };

        let is_bookmarked = self.data.bookmarks.iter().any(|bookmark| bookmark.url == current_url);
        let state = json!({
            "tabs": tabs,
            "activeTabId": self.active_tab_id,
            "url": current_url,
            "title": current_title,
            "loading": loading,
            "canGoBack": can_go_back,
            "canGoForward": can_go_forward,
            "bookmarked": is_bookmarked,
            "panel": self.panel,
            "bookmarks": self.data.bookmarks,
            "history": self.data.history.iter().take(80).cloned().collect::<Vec<_>>(),
            "homepage": self.data.homepage,
            "settings": self.data.settings,
            "portable": self.paths.portable,
            "dataDirectory": self.paths.data_dir.to_string_lossy(),
            "extensionsDirectory": self.paths.extensions_dir.to_string_lossy(),
            "updateAvailable": self.update_available.as_ref().map(|update| json!({
                "version": update.version,
                "url": update.url,
                "notes": update.notes
            })),
            "updateError": self.update_error,
            "toast": self.toast
        });

        if let Some(chrome) = &self.chrome {
            match serde_json::to_string(&state) {
                Ok(payload) => {
                    let script = format!("window.setBrowserState({payload});");
                    if let Err(err) = chrome.evaluate_script(&script) {
                        warn!("Could not update browser controls: {err}");
                    }
                }
                Err(err) => error!("Could not serialize browser UI state: {err}"),
            }
        }

        if let Some(tab) = self.active_tab() {
            if tab.url == NEW_TAB_URL {
                if let (Ok(shortcuts), Ok(settings)) = (
                    serde_json::to_string(&self.data.shortcuts),
                    serde_json::to_string(&self.data.settings),
                ) {
                    let script = format!(
                        "window.setLumaShortcuts?.({shortcuts});window.setLumaSettings?.({settings});"
                    );
                    let _ = tab.webview.evaluate_script(&script);
                }
            }
        }

        if let Some(window) = &self.window {
            window.set_title(APP_NAME);
        }

        self.toast.clear();
    }

    fn handle_ui_message(&mut self, event_loop: &ActiveEventLoop, raw: String) {
        let message: Value = match serde_json::from_str(&raw) {
            Ok(value) => value,
            Err(error) => {
                warn!("Ignoring malformed UI message: {error}");
                return;
            }
        };

        let command = message.get("type").and_then(Value::as_str).unwrap_or("");
        match command {
            "navigate" => {
                if let Some(value) = message.get("value").and_then(Value::as_str) {
                    self.navigate_active(value);
                }
            }
            "back" => {
                if let Some(tab) = self.active_tab() { let _ = tab.webview.go_back(); }
                self.update_chrome();
            }
            "forward" => {
                if let Some(tab) = self.active_tab() { let _ = tab.webview.go_forward(); }
                self.update_chrome();
            }
            "reload" => {
                if let Some(tab) = self.active_tab() { let _ = tab.webview.reload(); }
            }
            "home" => {
                let homepage = self.data.homepage.clone();
                if homepage == NEW_TAB_URL {
                    self.replace_active_with_new_tab();
                } else {
                    self.navigate_active(&homepage);
                }
            }
            "newTab" => self.create_tab(NEW_TAB_URL.to_owned()),
            "closeTab" => {
                if let Some(id) = message.get("id").and_then(Value::as_u64) { self.close_tab(id); }
            }
            "switchTab" => {
                if let Some(id) = message.get("id").and_then(Value::as_u64) { self.switch_tab(id); }
            }
            "bookmark" => self.toggle_bookmark(),
            "panel" => {
                let panel = message.get("name").and_then(Value::as_str).unwrap_or("");
                let next = if self.panel.as_deref() == Some(panel) {
                    None
                } else if matches!(panel, "bookmarks" | "history" | "settings") {
                    Some(panel.to_owned())
                } else {
                    None
                };
                self.set_panel(next);
            }
            "openBookmark" | "openHistory" => {
                if let Some(value) = message.get("url").and_then(Value::as_str) {
                    let value = value.to_owned();
                    self.set_panel(None);
                    self.navigate_active(&value);
                }
            }
            "removeBookmark" => {
                if let Some(value) = message.get("url").and_then(Value::as_str) {
                    self.data.bookmarks.retain(|item| item.url != value);
                    self.persist_data();
                    self.update_chrome();
                }
            }
            "setHomepage" => {
                if let Some(value) = message.get("value").and_then(Value::as_str) {
                    let homepage = resolve_address(value, &self.data.settings.search_provider);
                    if homepage == NEW_TAB_URL || is_web_url(&homepage) {
                        self.data.homepage = homepage;
                        self.persist_data();
                        self.toast = "Домашняя страница сохранена".to_owned();
                    } else {
                        self.toast = "Укажите адрес сайта или поисковый запрос".to_owned();
                    }
                    self.update_chrome();
                }
            }
            "addShortcut" => {
                let title = message.get("title").and_then(Value::as_str).unwrap_or("Сайт");
                let url = message.get("url").and_then(Value::as_str).unwrap_or("");
                let target = resolve_address(url, &self.data.settings.search_provider);
                if is_web_url(&target) {
                    let title = if title.trim().is_empty() { target.clone() } else { title.trim().to_owned() };
                    if let Some(existing) = self.data.shortcuts.iter_mut().find(|item| item.url == target) {
                        existing.title = title;
                    } else if self.data.shortcuts.len() < crate::model::MAX_SHORTCUTS {
                        self.data.shortcuts.push(crate::model::Shortcut { title, url: target });
                    }
                    self.persist_data();
                    self.update_chrome();
                }
            }
            "removeShortcut" => {
                if let Some(url) = message.get("url").and_then(Value::as_str) {
                    self.data.shortcuts.retain(|item| item.url != url);
                    self.persist_data();
                    self.update_chrome();
                }
            }
            "setSetting" => self.set_setting(&message),
            "checkUpdates" => self.request_update_check(),
            "openUpdate" => {
                if let Some(update) = &self.update_available {
                    let _ = open::that(&update.url);
                }
            }
            "openGoogle" => self.create_tab("https://accounts.google.com/".to_owned()),
            "openExtensionsFolder" => { let _ = open::that(&self.paths.extensions_dir); }
            "openDownloads" => { let _ = open::that(&self.paths.downloads_dir); }
            "openDefaultApps" => { let _ = open::that("ms-settings:defaultapps"); }
            "importData" => self.import_browser_data(),
            "restart" => self.restart_browser(event_loop),
            "closePanel" => self.set_panel(None),
            "focusPage" => {
                if let Some(tab) = self.active_tab() { let _ = tab.webview.focus(); }
            }
            "print" => {
                if let Some(tab) = self.active_tab() { let _ = tab.webview.print(); }
            }
            "windowMinimize" => {
                if let Some(window) = &self.window { window.set_minimized(true); }
            }
            "windowToggleMaximize" => {
                if let Some(window) = &self.window { window.set_maximized(!window.is_maximized()); }
            }
            "windowDrag" => {
                if let Some(window) = &self.window {
                    if let Err(error) = window.drag_window() {
                        log::debug!("Window drag request ignored: {error}");
                    }
                }
            }
            "windowClose" => {
                self.persist_data();
                event_loop.exit();
            }
            _ => warn!("Unknown browser UI command: {command}"),
        }
    }

    fn set_setting(&mut self, message: &Value) {
        let name = message.get("name").and_then(Value::as_str).unwrap_or("");
        let value = &message["value"];
        let mut restart_required = false;

        match name {
            "theme" => {
                if let Some(theme) = value.as_str() {
                    if matches!(theme, "dark" | "light" | "system") {
                        self.data.settings.theme = theme.to_owned();
                    }
                }
            }
            "accent" => {
                if let Some(accent) = value.as_str() {
                    if is_valid_accent(accent) {
                        self.data.settings.accent = accent.to_owned();
                    }
                }
            }
            "lowMemoryMode" => {
                if let Some(enabled) = value.as_bool() {
                    self.data.settings.low_memory_mode = enabled;
                    self.weak_pc_enabled.store(enabled, Ordering::Relaxed);
                }
            }
            "memoryLimitMb" => {
                if let Some(limit) = value.as_u64() {
                    self.data.settings.memory_limit_mb = limit.clamp(256, 32768) as u32;
                    self.memory_limit_mb.store(self.data.settings.memory_limit_mb, Ordering::Relaxed);
                }
            }
            "extensionsEnabled" => {
                if let Some(enabled) = value.as_bool() {
                    if enabled != self.data.settings.extensions_enabled {
                        self.data.settings.extensions_enabled = enabled;
                        restart_required = true;
                    }
                }
            }
            "autoUpdateChecks" => {
                if let Some(enabled) = value.as_bool() {
                    self.data.settings.auto_update_checks = enabled;
                }
            }
            "searchProvider" => {
                if let Some(provider) = value.as_str() {
                    if matches!(provider, "duckduckgo" | "google" | "bing") {
                        self.data.settings.search_provider = provider.to_owned();
                    }
                }
            }
            "launchOnStartup" => {
                if self.paths.portable {
                    self.toast = "Автозапуск недоступен в портативном режиме".to_owned();
                } else if let Some(enabled) = value.as_bool() {
                    match crate::startup::set_startup_enabled(enabled) {
                        Ok(()) => self.data.settings.launch_on_startup = enabled,
                        Err(error) => self.toast = format!("Не удалось изменить автозапуск: {error}"),
                    }
                }
            }
            _ => {
                self.toast = "Неизвестная настройка".to_owned();
                self.update_chrome();
                return;
            }
        }

        self.persist_data();
        if restart_required {
            self.toast = "Для включения расширений перезапустите LumaBrowser".to_owned();
        } else if name == "lowMemoryMode" {
            self.toast = if self.data.settings.low_memory_mode {
                "Режим слабого ПК включён".to_owned()
            } else {
                "Режим слабого ПК выключен".to_owned()
            };
        } else {
            self.toast = "Настройки сохранены".to_owned();
        }

        #[cfg(target_os = "windows")]
        self.update_memory_usage_targets();
        self.update_chrome();
    }

    fn request_update_check(&mut self) {
        self.toast = "Проверяем обновления…".to_owned();
        self.update_error = None;
        self.update_chrome();

        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let result = crate::updater::check_for_updates(env!("CARGO_PKG_VERSION"));
            let _ = proxy.send_event(UserEvent::UpdateResult(result));
        });
    }

    fn import_browser_data(&mut self) {
        if self.data.imported {
            self.toast = "Импорт уже выполнялся".to_owned();
            self.update_chrome();
            return;
        }

        let imported = crate::importer::import_browser_data();
        let source_summary = imported.sources.join(", ");
        let mut bookmark_urls: std::collections::HashSet<String> =
            self.data.bookmarks.iter().map(|item| item.url.clone()).collect();
        for bookmark in imported.bookmarks {
            if bookmark_urls.insert(bookmark.url.clone()) {
                self.data.bookmarks.push(bookmark);
            }
        }

        let mut history_urls: std::collections::HashSet<String> =
            self.data.history.iter().map(|item| item.url.clone()).collect();
        for entry in imported.history {
            if history_urls.insert(entry.url.clone()) {
                self.data.history.push(entry);
            }
        }
        self.data.history.sort_by(|a, b| b.visited_at.cmp(&a.visited_at));
        self.data.history.truncate(MAX_HISTORY);
        self.data.imported = true;
        self.persist_data();

        let sources = if source_summary.is_empty() {
            "поддерживаемые профили не найдены".to_owned()
        } else {
            source_summary
        };
        self.toast = format!(
            "Импорт завершён: {} закладок, {} записей истории ({sources}). Пароли не импортируются.",
            self.data.bookmarks.len(),
            self.data.history.len()
        );
        self.update_chrome();
    }

    fn restart_browser(&mut self, event_loop: &ActiveEventLoop) {
        self.persist_data();
        match std::env::current_exe() {
            Ok(executable) => {
                let args: Vec<_> = std::env::args_os().skip(1).collect();
                match std::process::Command::new(executable)
                    .args(args)
                    .arg("--restart-delay")
                    .spawn()
                {
                    Ok(_) => event_loop.exit(),
                    Err(error) => {
                        self.toast = format!("Не удалось перезапустить браузер: {error}");
                        self.update_chrome();
                    }
                }
            }
            Err(error) => {
                self.toast = format!("Не удалось определить путь браузера: {error}");
                self.update_chrome();
            }
        }
    }

    fn handle_shortcut(&mut self, key: KeyCode) {
        let control = self.modifiers.control_key();
        let alt = self.modifiers.alt_key();
        let shift = self.modifiers.shift_key();

        if control {
            match key {
                KeyCode::KeyL => {
                    if let Some(chrome) = &self.chrome {
                        let _ = chrome.focus();
                        let _ = chrome.evaluate_script("window.focusAddress();");
                    }
                    return;
                }
                KeyCode::KeyT => {
                    self.create_tab(NEW_TAB_URL.to_owned());
                    return;
                }
                KeyCode::KeyW => {
                    if let Some(id) = self.active_tab_id {
                        self.close_tab(id);
                    }
                    return;
                }
                KeyCode::KeyR => {
                    if let Some(tab) = self.active_tab() {
                        let _ = tab.webview.reload();
                    }
                    return;
                }
                KeyCode::KeyD => {
                    self.toggle_bookmark();
                    return;
                }
                KeyCode::KeyP => {
                    if let Some(tab) = self.active_tab() {
                        let _ = tab.webview.print();
                    }
                    return;
                }
                KeyCode::Equal | KeyCode::NumpadAdd => {
                    if let Some(tab) = self.active_tab() {
                        let _ = tab.webview.zoom(1.1);
                    }
                    return;
                }
                KeyCode::Minus | KeyCode::NumpadSubtract => {
                    if let Some(tab) = self.active_tab() {
                        let _ = tab.webview.zoom(0.9);
                    }
                    return;
                }
                KeyCode::Digit0 | KeyCode::Numpad0 => {
                    if let Some(tab) = self.active_tab() {
                        let _ = tab.webview.zoom(1.0);
                    }
                    return;
                }
                KeyCode::Tab if shift => {
                    if self.tabs.len() > 1 {
                        let current = self.active_tab_index().unwrap_or(0);
                        let next = if current == 0 {
                            self.tabs.len() - 1
                        } else {
                            current - 1
                        };
                        self.switch_tab(self.tabs[next].id);
                    }
                    return;
                }
                KeyCode::Tab => {
                    if self.tabs.len() > 1 {
                        let current = self.active_tab_index().unwrap_or(0);
                        let next = (current + 1) % self.tabs.len();
                        self.switch_tab(self.tabs[next].id);
                    }
                    return;
                }
                _ => {}
            }
        }

        if alt {
            match key {
                KeyCode::ArrowLeft => {
                    if let Some(tab) = self.active_tab() {
                        let _ = tab.webview.go_back();
                    }
                    return;
                }
                KeyCode::ArrowRight => {
                    if let Some(tab) = self.active_tab() {
                        let _ = tab.webview.go_forward();
                    }
                    return;
                }
                KeyCode::Home => {
                    let homepage = self.data.homepage.clone();
                    self.navigate_active(&homepage);
                    return;
                }
                _ => {}
            }
        }

        if key == KeyCode::F5 {
            if let Some(tab) = self.active_tab() {
                let _ = tab.webview.reload();
            }
        }
    }
}

impl ApplicationHandler<UserEvent> for BrowserApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        self.initialize_paths();
        let profile_dir = if self.data.settings.extensions_enabled {
            self.paths.webview_dir.join("ExtensionsEnabled")
        } else {
            self.paths.webview_dir.clone()
        };
        if let Err(error) = fs::create_dir_all(&profile_dir) {
            error!("Could not create WebView2 profile directory: {error}");
            event_loop.exit();
            return;
        }
        self.web_context = Some(WebContext::new(Some(profile_dir)));

        let mut attributes = Window::default_attributes()
            .with_title(APP_NAME)
            .with_inner_size(LogicalSize::new(1280.0, 820.0))
            .with_min_inner_size(LogicalSize::new(760.0, 520.0))
            .with_decorations(false)
            .with_resizable(true);
        if let Some(icon) = create_window_icon() {
            attributes = attributes.with_window_icon(Some(icon));
        }

        let window = match event_loop.create_window(attributes) {
            Ok(window) => window,
            Err(err) => {
                error!("Could not create the browser window: {err}");
                event_loop.exit();
                return;
            }
        };
        self.window = Some(window);

        let chrome_proxy = self.proxy.clone();
        let ready_proxy = self.proxy.clone();
        let chrome_bounds = self.chrome_bounds();
        let window_ref = self.window.as_ref().expect("window was just created");
        let context_ref = self.web_context.as_mut().expect("WebView2 context was just created");
        let chrome_builder = WebViewBuilder::new_with_web_context(context_ref);
        #[cfg(target_os = "windows")]
        let chrome_builder = chrome_builder
            .with_browser_extensions_enabled(self.data.settings.extensions_enabled)
            .with_extensions_path(self.paths.extensions_dir.clone());
        let chrome = match chrome_builder
            .with_html(include_str!("../ui/index.html"))
            .with_bounds(chrome_bounds)
            .with_background_color((17, 24, 39, 255))
            .with_ipc_handler(move |request| {
                let allowed_origin = request.uri().host() == Some("tauri.localhost")
                    || request.uri().host() == Some("localhost")
                    || request.uri().scheme_str() == Some("tauri");
                if allowed_origin {
                    let _ = chrome_proxy.send_event(UserEvent::Ui(request.body().to_owned()));
                }
            })
            .with_on_page_load_handler(move |event, _url| {
                if matches!(event, PageLoadEvent::Finished) {
                    let _ = ready_proxy.send_event(UserEvent::ChromeReady);
                }
            })
            .build_as_child(window_ref)
        {
            Ok(chrome) => chrome,
            Err(err) => {
                error!("Could not create browser controls: {err}");
                event_loop.exit();
                return;
            }
        };

        self.chrome = Some(chrome);
        self.layout();
        self.create_tab(self.data.homepage.clone());

        let import_flag = self.paths.install_dir.join("import-data.flag");
        let import_requested = std::env::args().any(|arg| arg == "--import-data")
            || import_flag.is_file();
        if import_requested && !self.data.imported {
            self.import_browser_data();
        }
        if self.data.imported && import_flag.exists() {
            let _ = fs::remove_file(&import_flag);
        }
        if self.data.settings.auto_update_checks {
            self.request_update_check();
        }

        let memory_limit = self.memory_limit_mb.clone();
        let weak_pc_enabled = self.weak_pc_enabled.clone();
        let memory_proxy = self.proxy.clone();
        crate::memory::start_monitor(weak_pc_enabled, memory_limit, move |before_mb, after_mb, processes| {
            let _ = memory_proxy.send_event(UserEvent::MemoryTrimmed {
                before_mb,
                after_mb,
                processes,
            });
        });

        info!("LumaBrowser started");
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Ui(message) => self.handle_ui_message(event_loop, message),
            UserEvent::ChromeReady => {
                self.chrome_ready = true;
                self.update_chrome();
            }
            UserEvent::PageTitle { tab_id, title } => {
                if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == tab_id) {
                    tab.title = title;
                }
                self.update_chrome();
            }
            UserEvent::PageLoad {
                tab_id,
                url,
                started,
            } => {
                if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == tab_id) {
                    tab.loading = started;
                    if !started {
                        tab.url = if url.contains("tauri.localhost") || url.starts_with("tauri://") {
                            NEW_TAB_URL.to_owned()
                        } else {
                            url
                        };
                    }
                }
                if !started {
                    if let Some(tab) = self.tabs.iter().find(|tab| tab.id == tab_id) {
                        if is_web_url(&tab.url) {
                            self.data.add_history(tab.title.clone(), tab.url.clone());
                            self.persist_data();
                        }
                    }
                }
                self.update_chrome();
            }
            UserEvent::OpenNewTab(url) => {
                let target = resolve_address(&url, &self.data.settings.search_provider);
                self.create_tab(target);
            }
            UserEvent::UpdateResult(result) => {
                match result {
                    Ok(Some(update)) => {
                        self.update_error = None;
                        self.update_available = Some(update);
                        self.toast = "Доступно обновление LumaBrowser".to_owned();
                    }
                    Ok(None) => {
                        self.update_error = None;
                        self.update_available = None;
                        self.toast = "Установлена последняя версия".to_owned();
                    }
                    Err(error) => {
                        self.update_error = Some(error);
                        self.toast = "Не удалось проверить обновления".to_owned();
                    }
                }
                self.update_chrome();
            }
            UserEvent::MemoryTrimmed { before_mb, after_mb, processes } => {
                self.toast = format!(
                    "LumaBrowser: очистка RAM в {processes} процессах — working set {before_mb} → {after_mb} МБ"
                );
                self.update_chrome();
            }
            UserEvent::DownloadFinished { path, success } => {
                self.toast = match (success, path) {
                    (true, Some(path)) => format!(
                        "Загрузка завершена: {}",
                        path.file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or("файл")
                    ),
                    (true, None) => "Загрузка завершена".to_owned(),
                    (false, _) => "Не удалось загрузить файл".to_owned(),
                };
                self.update_chrome();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                self.persist_data();
                event_loop.exit();
            }
            WindowEvent::Resized(_) => self.layout(),
            WindowEvent::Focused(focused) => {
                self.window_focused = focused;
                #[cfg(target_os = "windows")]
                self.update_memory_usage_targets();
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                if let PhysicalKey::Code(key) = event.physical_key {
                    self.handle_shortcut(key);
                }
            }
            _ => {}
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.persist_data();
    }
}

fn is_valid_accent(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#')
        && value[1..].chars().all(|character| character.is_ascii_hexdigit())
}

pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    #[cfg(target_os = "windows")]
    let _instance_guard = match crate::instance::SingleInstanceGuard::acquire() {
        Ok(guard) => guard,
        Err(message) => {
            log::warn!("{message}");
            return;
        }
    };

    let event_loop = match EventLoop::<UserEvent>::with_user_event().build() {
        Ok(event_loop) => event_loop,
        Err(err) => { eprintln!("LumaBrowser could not initialize its event loop: {err}"); return; }
    };
    let proxy = event_loop.create_proxy();
    let mut app = BrowserApp::new(proxy);
    if let Err(err) = event_loop.run_app(&mut app) {
        error!("LumaBrowser event loop stopped unexpectedly: {err}");
    }
}
