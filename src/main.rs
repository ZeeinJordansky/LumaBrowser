use directories::{ProjectDirs, UserDirs};
use log::{error, info, warn};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use url::Url;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    keyboard::{KeyCode, ModifiersState, PhysicalKey},
    window::{Icon, Window, WindowId},
};
use wry::{
    dpi::{LogicalPosition, LogicalSize as WebLogicalSize},
    PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder,
};
#[cfg(target_os = "windows")]
use wry::{MemoryUsageLevel, WebViewExtWindows};

const APP_NAME: &str = "LumaBrowser";
const HEADER_HEIGHT: f64 = 142.0;
const PANEL_HEIGHT: f64 = 146.0;
const MAX_TABS: usize = 8;
const MAX_HISTORY: usize = 400;
const DEFAULT_HOME: &str = "https://duckduckgo.com";

#[derive(Debug)]
enum UserEvent {
    Ui(String),
    ChromeReady,
    PageTitle { tab_id: u64, title: String },
    PageLoad {
        tab_id: u64,
        url: String,
        started: bool,
    },
    OpenNewTab(String),
    DownloadFinished {
        path: Option<PathBuf>,
        success: bool,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Bookmark {
    title: String,
    url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct HistoryEntry {
    title: String,
    url: String,
    visited_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct BrowserData {
    homepage: String,
    bookmarks: Vec<Bookmark>,
    history: Vec<HistoryEntry>,
}

impl Default for BrowserData {
    fn default() -> Self {
        Self {
            homepage: DEFAULT_HOME.to_owned(),
            bookmarks: Vec::new(),
            history: Vec::new(),
        }
    }
}

impl BrowserData {
    fn load(path: &Path) -> Self {
        let loaded = match fs::read(path) {
            Ok(bytes) => match serde_json::from_slice::<Self>(&bytes) {
                Ok(data) => data,
                Err(err) => {
                    warn!("Could not parse browser data: {err}");
                    Self::default()
                }
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(err) => {
                warn!("Could not read browser data: {err}");
                Self::default()
            }
        };

        let homepage = resolve_address(&loaded.homepage);
        Self {
            homepage,
            bookmarks: loaded.bookmarks,
            history: loaded.history.into_iter().take(MAX_HISTORY).collect(),
        }
    }

    fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let temporary_path = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        fs::write(&temporary_path, bytes)?;

        if path.exists() {
            fs::remove_file(path)?;
        }
        fs::rename(temporary_path, path)
    }

    fn add_history(&mut self, title: String, url: String) {
        if !is_web_url(&url) {
            return;
        }

        self.history.retain(|entry| entry.url != url);
        self.history.insert(
            0,
            HistoryEntry {
                title: if title.trim().is_empty() {
                    url.clone()
                } else {
                    title
                },
                url,
                visited_at: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
            },
        );
        self.history.truncate(MAX_HISTORY);
    }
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
    storage_path: PathBuf,
    panel: Option<String>,
    toast: String,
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
            storage_path: PathBuf::new(),
            panel: None,
            toast: String::new(),
            chrome_ready: false,
            modifiers: ModifiersState::empty(),
            window_focused: true,
        }
    }

    fn initialize_paths(&mut self) -> PathBuf {
        let project_dirs = ProjectDirs::from("com", "Jordansky", "LumaBrowser");
        let local_root = project_dirs
            .as_ref()
            .map(|dirs| dirs.data_local_dir().to_path_buf())
            .unwrap_or_else(|| std::env::temp_dir().join(APP_NAME));
        let config_root = project_dirs
            .as_ref()
            .map(|dirs| dirs.config_dir().to_path_buf())
            .unwrap_or_else(|| local_root.clone());

        self.storage_path = config_root.join("browser-data.json");
        if let Err(err) = fs::create_dir_all(&local_root) {
            warn!("Could not create browser profile directory: {err}");
        }
        if let Err(err) = fs::create_dir_all(&config_root) {
            warn!("Could not create configuration directory: {err}");
        }
        local_root.join("webview-profile")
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
        let chrome_level = if self.window_focused {
            MemoryUsageLevel::Normal
        } else {
            MemoryUsageLevel::Low
        };

        if let Some(chrome) = &self.chrome {
            let _ = chrome.set_memory_usage_level(chrome_level);
        }

        for tab in &self.tabs {
            let is_active = self.window_focused && self.active_tab_id == Some(tab.id);
            let level = if is_active {
                MemoryUsageLevel::Normal
            } else {
                MemoryUsageLevel::Low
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
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let Some(context) = self.web_context.as_mut() else {
            return;
        };

        for tab in &self.tabs {
            let _ = tab.webview.set_visible(false);
        }

        let id = self.next_tab_id;
        self.next_tab_id += 1;

        let title_proxy = self.proxy.clone();
        let load_proxy = self.proxy.clone();
        let popup_proxy = self.proxy.clone();
        let download_proxy = self.proxy.clone();
        let initial_url = if url.trim().is_empty() {
            DEFAULT_HOME.to_owned()
        } else {
            url
        };

        let downloads_directory = UserDirs::new()
            .and_then(|dirs| dirs.download_dir().map(PathBuf::from))
            .unwrap_or_else(|| std::env::temp_dir().join("LumaBrowser-Downloads"));
        let _ = fs::create_dir_all(&downloads_directory);

        let builder = WebViewBuilder::new_with_web_context(context)
            .with_bounds(bounds)
            .with_url(initial_url.clone())
            .with_visible(true)
            .with_clipboard(true)
            .with_back_forward_navigation_gestures(true)
            .with_autoplay(false)
            .with_navigation_handler(is_safe_navigation)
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
                error!("Could not create a browser tab: {err}");
                self.toast = format!("Не удалось открыть вкладку: {err}");
                if let Some(active) = self.active_tab() {
                    let _ = active.webview.set_visible(true);
                }
                self.update_chrome();
            }
        }
    }

    fn navigate_active(&mut self, input: &str) {
        let target = resolve_address(input);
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
            self.navigate_active("about:blank");
            if let Some(tab) = self.active_tab_mut() {
                tab.title = "Новая вкладка".to_owned();
            }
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
        if let Err(err) = self.data.save(&self.storage_path) {
            error!("Could not save browser data: {err}");
        }
    }

    fn update_chrome(&mut self) {
        if !self.chrome_ready {
            return;
        }

        let tabs: Vec<Value> = self
            .tabs
            .iter()
            .map(|tab| {
                json!({
                    "id": tab.id,
                    "title": tab.title,
                    "url": tab.url,
                    "loading": tab.loading,
                    "active": self.active_tab_id == Some(tab.id)
                })
            })
            .collect();

        let (current_url, current_title, loading, can_go_back, can_go_forward) =
            if let Some(tab) = self.active_tab() {
                (
                    tab.webview.url().unwrap_or_else(|_| tab.url.clone()),
                    tab.title.clone(),
                    tab.loading,
                    tab.webview.can_go_back().unwrap_or(false),
                    tab.webview.can_go_forward().unwrap_or(false),
                )
            } else {
                (
                    String::new(),
                    APP_NAME.to_owned(),
                    false,
                    false,
                    false,
                )
            };

        let is_bookmarked = self
            .data
            .bookmarks
            .iter()
            .any(|bookmark| bookmark.url == current_url);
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

        if let Some(window) = &self.window {
            let title = if current_title.trim().is_empty() {
                APP_NAME.to_owned()
            } else {
                format!("{current_title} — {APP_NAME}")
            };
            window.set_title(&title);
        }

        self.toast.clear();
    }

    fn handle_ui_message(&mut self, event_loop: &ActiveEventLoop, raw: String) {
        let message: Value = match serde_json::from_str(&raw) {
            Ok(value) => value,
            Err(err) => {
                warn!("Ignoring malformed UI message: {err}");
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
                if let Some(tab) = self.active_tab() {
                    let _ = tab.webview.go_back();
                }
                self.update_chrome();
            }
            "forward" => {
                if let Some(tab) = self.active_tab() {
                    let _ = tab.webview.go_forward();
                }
                self.update_chrome();
            }
            "reload" => {
                if let Some(tab) = self.active_tab() {
                    let _ = tab.webview.reload();
                }
            }
            "home" => {
                let homepage = self.data.homepage.clone();
                self.navigate_active(&homepage);
            }
            "newTab" => self.create_tab(self.data.homepage.clone()),
            "closeTab" => {
                if let Some(id) = message.get("id").and_then(Value::as_u64) {
                    self.close_tab(id);
                }
            }
            "switchTab" => {
                if let Some(id) = message.get("id").and_then(Value::as_u64) {
                    self.switch_tab(id);
                }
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
                    let homepage = resolve_address(value);
                    if is_web_url(&homepage) {
                        self.data.homepage = homepage;
                        self.persist_data();
                        self.toast = "Стартовая страница сохранена".to_owned();
                    } else {
                        self.toast = "Укажите адрес сайта или поисковый запрос".to_owned();
                    }
                    self.update_chrome();
                }
            }
            "closePanel" => self.set_panel(None),
            "focusPage" => {
                if let Some(tab) = self.active_tab() {
                    let _ = tab.webview.focus();
                }
            }
            "print" => {
                if let Some(tab) = self.active_tab() {
                    let _ = tab.webview.print();
                }
            }
            _ => warn!("Unknown browser UI command: {command}"),
        }

        let _ = event_loop;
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
                    self.create_tab(self.data.homepage.clone());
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

        let profile_dir = self.initialize_paths();
        self.data = BrowserData::load(&self.storage_path);
        self.web_context = Some(WebContext::new(Some(profile_dir)));

        let mut attributes = Window::default_attributes()
            .with_title(APP_NAME)
            .with_inner_size(LogicalSize::new(1280.0, 820.0))
            .with_min_inner_size(LogicalSize::new(760.0, 520.0));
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
        let chrome = match WebViewBuilder::new_with_web_context(context_ref)
            .with_html(include_str!("../ui/index.html"))
            .with_bounds(chrome_bounds)
            .with_background_color((17, 24, 39, 255))
            .with_ipc_handler(move |request| {
                let _ = chrome_proxy.send_event(UserEvent::Ui(request.body().to_owned()));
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
                        tab.url = url;
                    }
                }
                if !started {
                    if let Some(tab) = self.tabs.iter().find(|tab| tab.id == tab_id) {
                        self.data.add_history(tab.title.clone(), tab.url.clone());
                    }
                    self.persist_data();
                }
                self.update_chrome();
            }
            UserEvent::OpenNewTab(url) => {
                let target = resolve_address(&url);
                self.create_tab(target);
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

fn is_web_url(value: &str) -> bool {
    Url::parse(value)
        .map(|url| matches!(url.scheme(), "http" | "https"))
        .unwrap_or(false)
}

fn is_safe_navigation(value: String) -> bool {
    Url::parse(&value)
        .map(|url| matches!(url.scheme(), "http" | "https") || url.as_str() == "about:blank")
        .unwrap_or(false)
}

fn resolve_address(input: &str) -> String {
    let value = input.trim();
    if value.is_empty() {
        return DEFAULT_HOME.to_owned();
    }

    if let Ok(url) = Url::parse(value) {
        if matches!(url.scheme(), "http" | "https") {
            return url.to_string();
        }
        if url.scheme() == "about" && url.as_str() == "about:blank" {
            return "about:blank".to_owned();
        }
    }

    let first_segment = value.split('/').next().unwrap_or(value);
    let looks_like_host = !value.chars().any(char::is_whitespace)
        && (first_segment.contains('.')
            || first_segment == "localhost"
            || first_segment.starts_with("localhost:")
            || first_segment.parse::<std::net::IpAddr>().is_ok());

    if looks_like_host {
        let candidate = format!("https://{value}");
        if let Ok(url) = Url::parse(&candidate) {
            if matches!(url.scheme(), "http" | "https") {
                return url.to_string();
            }
        }
    }

    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("q", value)
        .finish();
    format!("https://duckduckgo.com/?{query}")
}

fn create_window_icon() -> Option<Icon> {
    const SIZE: u32 = 64;
    let mut rgba = vec![0_u8; (SIZE * SIZE * 4) as usize];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let margin = 2_i32;
            let radius = 15_i32;
            let px = x as i32;
            let py = y as i32;
            let cx = if px < margin + radius {
                margin + radius
            } else if px >= SIZE as i32 - margin - radius {
                SIZE as i32 - margin - radius - 1
            } else {
                px
            };
            let cy = if py < margin + radius {
                margin + radius
            } else if py >= SIZE as i32 - margin - radius {
                SIZE as i32 - margin - radius - 1
            } else {
                py
            };
            let inside = (px - cx).pow(2) + (py - cy).pow(2) <= radius.pow(2);
            if !inside {
                continue;
            }

            let vertical = y as u16;
            let mut color = [
                17_u8.saturating_add((vertical / 8) as u8),
                27_u8.saturating_add((vertical / 5) as u8),
                48_u8.saturating_add((vertical / 3) as u8),
                255,
            ];

            let glyph = ((18..=27).contains(&x) && (15..=47).contains(&y))
                || ((18..=47).contains(&x) && (38..=47).contains(&y));
            if glyph {
                let glow = (x + y) as u8;
                color = [68, 210_u8.saturating_add(glow / 12), 220, 255];
            }

            let offset = ((y * SIZE + x) * 4) as usize;
            rgba[offset..offset + 4].copy_from_slice(&color);
        }
    }

    Icon::from_rgba(rgba, SIZE, SIZE).ok()
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let event_loop = match EventLoop::<UserEvent>::with_user_event().build() {
        Ok(event_loop) => event_loop,
        Err(err) => {
            eprintln!("LumaBrowser could not initialize its event loop: {err}");
            return;
        }
    };

    let proxy = event_loop.create_proxy();
    let mut app = BrowserApp::new(proxy);
    if let Err(err) = event_loop.run_app(&mut app) {
        error!("LumaBrowser event loop stopped unexpectedly: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::{is_safe_navigation, is_web_url, resolve_address};

    #[test]
    fn resolves_domains_to_https() {
        assert_eq!(resolve_address("example.com"), "https://example.com/");
    }

    #[test]
    fn resolves_search_terms_to_duckduckgo() {
        assert_eq!(
            resolve_address("rust browser"),
            "https://duckduckgo.com/?q=rust+browser"
        );
    }

    #[test]
    fn blocks_unsafe_navigation_schemes() {
        assert!(!is_safe_navigation("javascript:alert(1)".to_owned()));
        assert!(!is_safe_navigation("file:///C:/Windows/win.ini".to_owned()));
        assert!(is_safe_navigation("https://example.com/".to_owned()));
    }

    #[test]
    fn detects_web_urls() {
        assert!(is_web_url("https://example.com"));
        assert!(!is_web_url("about:blank"));
    }
}
