# Changelog

## 0.2.0

- Reorganized the application into focused Rust modules.
- Added the Inno Setup installer (Russian/English), current-user/all-users modes, profile folder selection, portable mode, EULA/Privacy steps, runtime checks, disk checks, update/clean reinstall handling, and process-close coordination.
- Added optional first-run import for bookmarks and history from Chrome, Edge and Firefox.
- Redesigned the browser frame and added custom window controls.
- Added the Luma new-tab page with user-managed quick links and integrated search.
- Added theme, accent color, and search-provider personalization.
- Added a GitHub Releases update checker and Windows startup option.
- Added experimental support for unpacked Chromium extensions through WebView2.
- Added an optional Windows process-tree working-set trimmer for low-memory mode.
- Hid the Windows console window for GUI launches.
- Clarified unsupported features: Firefox Add-ons, password import, Chrome Sync, forced single WebView2 process and automatic taskbar pinning are not provided.

## 0.1.0

- Initial Rust + WebView2 browser application.
- Custom dark interface, application icon and Windows executable metadata.
- Tabs, address bar, search, navigation controls, bookmarks and browsing history.
- Local settings and shared WebView2 profile.
- Windows x64 CI build and GitHub Release packaging.
