# LumaBrowser

LumaBrowser is a lightweight Windows desktop browser written in Rust. It uses Microsoft's WebView2 runtime (the Edge Chromium engine already provided by Windows installations) instead of bundling a separate Chromium distribution.

## Features

- Native Windows desktop window with a custom LumaBrowser interface and application icon.
- Multiple tabs, tab switching and closing, plus a bounded tab count to avoid unbounded resource usage.
- Address bar with direct URL navigation and DuckDuckGo search for ordinary text.
- Back, forward, reload and home navigation.
- Persistent bookmarks, browsing history and configurable home page.
- Downloads saved to the current Windows user's Downloads directory.
- Print support, page zoom, common keyboard shortcuts and standard WebView context menus.
- Shared WebView2 profile for cookies and site data between tabs.
- Local JSON storage for bookmarks, history and preferences.

## Requirements

- Windows 10 or Windows 11, x64.
- Microsoft Edge WebView2 Runtime. It is preinstalled on many Windows 10/11 systems. Install the Evergreen Runtime from Microsoft's official WebView2 page if it is missing:
  https://developer.microsoft.com/microsoft-edge/webview2/

The application does not ship a second browser engine. This keeps the application download smaller and avoids carrying a duplicate Chromium runtime.

## Download

Open the Releases page and download LumaBrowser.exe for a standalone portable executable, or LumaBrowser-windows-x64.zip for the packaged build.

## Build from source

Install the stable Rust toolchain and the Visual Studio Build Tools C++ workload (MSVC). Then run:

    cargo build --release

The executable is written to:

    target/release/LumaBrowser.exe

The Windows build script embeds the product icon and version metadata into the executable.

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

## Data locations

LumaBrowser stores its settings and local browser profile in the current user's application-data directories. No account or cloud synchronization is required.

- Settings, bookmarks and history: application configuration directory.
- Cookies, cache and other site data: WebView2 profile directory.
- Downloads: the user's Downloads directory.

## Privacy and security

- Web content is rendered by the installed Microsoft WebView2 Runtime.
- Address-bar navigation is restricted to HTTP and HTTPS, with about:blank allowed for an empty tab.
- The application UI communicates with Rust through a separate local WebView; remote pages do not receive the browser's UI command channel.
- Bookmarks and history remain on the device.
- LumaBrowser does not include telemetry or an account system.

## Project status

LumaBrowser 0.1.0 is an initial Windows release. It provides core browsing and tab features; it is not intended to replace every advanced feature of a full Chromium distribution.
