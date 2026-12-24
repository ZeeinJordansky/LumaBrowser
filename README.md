# LumaBrowser 0.2.0

LumaBrowser is a Windows desktop browser written in Rust. It uses the installed Microsoft Edge WebView2 Runtime (Chromium engine) instead of bundling a full Chromium build. The app shell, profile manager, updater, importer, memory monitor, and Windows integration are split into dedicated Rust modules.

## Highlights

- Minimalist custom browser chrome, frameless window controls, tabs, address bar, bookmarks, history, downloads and printing.
- A built-in Luma new-tab page with its own search field and editable quick links.
- Dark/light themes, accent color and selectable search provider (DuckDuckGo, Google, Bing).
- Shared browser profile for cookies and site storage across tabs.
- Optional Chromium/Edge extension support through the WebView2 extensions API. Requires a recent WebView2 Runtime (120 or later) and unpacked extensions. Compatibility is not guaranteed for every Chrome extension. Firefox Add-ons are not supported.
- Import bookmarks and browsing history from Chrome, Edge and Firefox. Password import is intentionally not included.
- Optional Windows startup, automatic update checks, and an adaptive low-memory mode.
- In low-memory mode, LumaBrowser monitors the working set of its process tree and asks Windows to trim it when the configured threshold is exceeded. This is a working-set trim, not a hard cap on committed memory; Windows may page data back in.
- Local JSON browser settings and separate WebView2 profile storage.
- A named Windows mutex prevents multiple app instances and allows Setup to request a clean shutdown.

## Install

Download **LumaBrowser-Setup-x64.exe** from [GitHub Releases](https://github.com/ZeeinJordansky/LumaBrowser/releases).

The Inno Setup wizard supports Russian and English, current-user or all-users installation, a custom application folder, a separate profile folder, optional Start Menu and desktop shortcuts, Windows startup, first-run bookmark/history import, and portable mode. It displays the EULA and Privacy Policy and checks Windows version, free disk space, the running browser process, and WebView2 Runtime.

The standard uninstaller is registered in Windows Apps & Features. Normal uninstall preserves the browser profile. The clean-reinstall option deletes the selected LumaBrowser profile.

The portable ZIP contains the app and a `portable.flag`; all browser data is stored in the `Data` folder next to the executable. It does not create the normal LumaBrowser profile registry entry. Remove the portable folder to remove the app and its profile.

To pin LumaBrowser to the taskbar, start it, right-click its taskbar icon and choose **Pin to taskbar**. Windows requires the user to perform this action.

## Requirements

- Windows 10 version 2004 / build 19041 or newer, or Windows 11, x64.
- Microsoft Edge WebView2 Evergreen Runtime. The installer downloads and runs Microsoft's official Evergreen bootstrapper if the Runtime is missing.

## Build from source

Install stable Rust, the Visual Studio Build Tools C++ workload (MSVC), and Inno Setup 6.

```powershell
cargo test --all-targets
cargo build --release
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" .\installer\LumaBrowser.iss
```

The executable is written to `target/release/LumaBrowser.exe`. The Windows build script embeds the product icon and version metadata.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl + L | Focus the address bar |
| Ctrl + T | Open a new tab |
| Ctrl + W | Close the current tab |
| Ctrl + R / F5 | Reload the page |
| Ctrl + D | Add or remove a bookmark |
| Ctrl + Tab | Next tab |
| Ctrl + Shift + Tab | Previous tab |
| Alt + Left / Right | Back / forward |
| Alt + Home | Open the home page |
| Ctrl + + / - / 0 | Zoom in / out / reset |
| Ctrl + P | Print the current page |

## Google account and synchronization

The Google account page can be opened in a normal browser tab. This does **not** implement Chrome Sync. Google's proprietary Chrome synchronization is not part of this WebView2-based browser. Site logins/cookies remain in the local WebView2 profile.

## Browser data and privacy

- Standard per-user profile: selected data folder (default under LocalAppData).
- All-users installation: installer stores each Windows user's profile separately under ProgramData.
- Portable profile: `Data` next to the executable.
- Downloads: the user's Downloads folder.
- Bookmarks and history import reads the source profile and copies only those records. It does not read or import saved passwords.
- The application has no first-party analytics or advertising telemetry.
- The automatic update check requests the public GitHub Releases metadata for this repository.
- See `installer/PRIVACY.txt` and `installer/EULA.txt`.

## Important engine limitations

WebView2 is Chromium-based but is not the same product as a full Chrome distribution. WebView2 manages its own browser, renderer, GPU and utility processes; LumaBrowser cannot force these into one process or rename the system WebView2 helper executables.

The memory threshold is an adaptive trigger for Windows working-set trimming, not a strict process-memory limit and not a per-site heap purge. Some memory may be reclaimed only temporarily.

Chromium extension support is experimental and requires WebView2 Runtime 120+. Firefox extensions are incompatible with this integration. The browser does not implement Chrome Sync or password import.

## Project structure

- `src/app.rs` — desktop lifecycle, tabs, Wry views and command handling.
- `src/model.rs` — browser data, settings and profile paths.
- `src/utils.rs` — address parsing, search routing and navigation policy.
- `src/importer.rs` — bookmarks/history import.
- `src/memory.rs` — Windows process-tree working-set monitor.
- `src/updater.rs` — GitHub release version checker.
- `src/startup.rs` — Windows per-user startup registration.
- `src/instance.rs` — single-instance Windows mutex.
- `installer/LumaBrowser.iss` — Inno Setup installer.
- `ui/index.html`, `ui/newtab.html` — browser chrome and new-tab page.
