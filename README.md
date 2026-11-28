<p align="center">
  <img src="brand/icon.png" alt="" width="128" height="128">
</p>

<h1 align="center">Magpie</h1>

<p align="center">A friendly, local clipboard history for Windows, macOS and Linux.</p>

<p align="center">
  <a href="https://github.com/felipolis/magpie/releases/latest"><strong>Download</strong></a>
  ·
  <a href="#install">Install</a>
  ·
  <a href="#use-it">Use it</a>
  ·
  <a href="#development">Development</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/popup-dark.png">
    <img src="docs/media/popup-light.png" alt="Magpie's history: a searchable list of copied clips beside a preview of the selected one." width="860">
  </picture>
</p>

Magpie keeps everything you copy (text, links, images and files) so you can find it again and paste it anywhere. It lives in the tray, opens with a shortcut, and never sends anything anywhere: your history is a SQLite file on your computer.

## Features

- **Everything you copy:** plain and formatted text, links, images and files, with the application each copy came from.
- **Find it fast:** search by any part of a word, ignoring case and accents, in the content or the application's name; filter by kind or pinned.
- **Preview before pasting:** text, formatted text (rendered in a sandbox), images and files, with the moment and number of times you copied them.
- **Paste in one keystroke:** <kbd>Enter</kbd> pastes the clip straight into the app you were using, <kbd>Ctrl</kbd> + <kbd>Enter</kbd> (<kbd>⌘</kbd> + <kbd>Enter</kbd> on macOS) only copies it, and <kbd>Shift</kbd> drops the formatting. You can swap the two actions in the settings. The latest clips are also in the tray menu.
- **A magpie on your screen:** an optional bird that floats above your windows, blinks and tilts its head, and pecks whenever you copy something. Click it to open your history without leaving the app you are typing in; drag it anywhere, right-click it for its menu, or hide it from the tray.
- **Pins and retention:** pinned clips are kept forever; the rest are limited by count and age.
- **Private by design:** copies that password managers mark as private are never saved, applications can be ignored, and capturing can be paused.

<p align="center">
  <img src="docs/media/widget.png" alt="The magpie in the corner of the screen, with the history it opened above the desktop." width="560">
</p>

## Install

Download the installer for your system from the [latest release](https://github.com/felipolis/magpie/releases/latest):

| System | File |
| --- | --- |
| Windows 10 and 11 (64-bit) | `Magpie_<version>_x64-setup.exe`, or the `.msi` package |
| macOS, Apple silicon and Intel | `Magpie_<version>_universal.dmg` |
| Linux (x86-64) | `.AppImage` (any distribution), `.deb` (Debian, Ubuntu) or `.rpm` (Fedora, openSUSE) |

The installers are not signed yet, so the first launch needs one extra step:

- **Windows:** Microsoft Defender SmartScreen may warn you before the installer runs, because it does not know the file yet.
- **macOS:** the first time you open Magpie, macOS refuses because it cannot check the app. Open **System Settings › Privacy & Security**, scroll down and click **Open Anyway** ([Apple's guide](https://support.apple.com/en-us/102445)). To paste into other apps, Magpie also asks for **Accessibility** access once.
- **Linux:** make the AppImage executable (`chmod +x Magpie_*.AppImage`) and run it.

Magpie starts in the tray. Turn on **Start at login** in its settings to keep it there.

## Use it

Press <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>V</kbd> (<kbd>⌥</kbd> + <kbd>⇧</kbd> + <kbd>V</kbd> on macOS) in any app, or click the magpie, and start typing to search. The shortcut can be changed in the settings.

| Key | Action |
| --- | --- |
| <kbd>↑</kbd> <kbd>↓</kbd> | Move through the clips |
| <kbd>Enter</kbd> | Paste the clip into the app you were using |
| <kbd>Ctrl</kbd> + <kbd>Enter</kbd> | Only copy it |
| <kbd>Shift</kbd> + <kbd>Enter</kbd> | Paste or copy it as plain text |
| <kbd>Ctrl</kbd> + <kbd>P</kbd> | Pin or unpin it |
| <kbd>Ctrl</kbd> + <kbd>Backspace</kbd> | Delete it |
| <kbd>Esc</kbd> | Close Magpie |

On macOS, <kbd>⌘</kbd> takes the place of <kbd>Ctrl</kbd>.

<p align="center">
  <img src="docs/media/settings-light.png" alt="Magpie's settings: shortcut, what picking a clip does, the magpie on screen, start at login and appearance." width="49%">
  <img src="docs/media/settings-dark.png" alt="The same settings in the dark theme." width="49%">
</p>

Your history stays in one file, `history.sqlite3`, in Magpie's data folder:

| System | Folder |
| --- | --- |
| Windows | `%APPDATA%\app.magpie.desktop` |
| macOS | `~/Library/Application Support/app.magpie.desktop` |
| Linux | `~/.local/share/app.magpie.desktop` (or under `$XDG_DATA_HOME`) |

## Platforms

| | Windows | macOS | Linux (X11) | Linux (Wayland) |
| --- | --- | --- | --- | --- |
| Capture and copy back | ✓ | ✓ | ✓ | ✓ with the data-control protocol (KDE, wlroots compositors); through XWayland on GNOME |
| Source application | ✓ | ✓ | ✓ | — |
| Password-manager privacy markers | ✓ | ✓ | ✓ (KDE hint) | ✓ (KDE hint) |
| Global shortcut | ✓ | ✓ | ✓ | — (open Magpie from the tray) |
| Paste into the previous app | ✓ | ✓ after granting Accessibility access | ✓ | — (Magpie copies; press <kbd>Ctrl</kbd> + <kbd>V</kbd>) |
| The magpie on screen | ✓ | ✓ | ✓ | Shown, but the compositor decides where it goes and whether it stays on top |

Pasting types <kbd>Ctrl</kbd> + <kbd>V</kbd> (<kbd>⌘</kbd> + <kbd>V</kbd> on macOS) into the app that was in front when Magpie opened. Windows does not let an app type into one running as administrator unless Magpie runs as administrator too; macOS asks once for Accessibility access in System Settings.

The macOS and Linux backends are built and unit-tested in CI but have not been tried by hand yet; reports are welcome.

## Development

Requirements: [Node.js](https://nodejs.org) 22.23 or newer, [pnpm](https://pnpm.io) 12, [Rust](https://rustup.rs) (the toolchain is pinned in `rust-toolchain.toml`) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
pnpm install
pnpm dev                              # run the desktop app
pnpm build                            # build installers for this system
pnpm --filter @magpie/site dev        # run the website
```

The website is published to Cloudflare Workers by `.github/workflows/site.yml` whenever it changes on `main`.

Checks, as CI runs them:

```sh
pnpm format:check && pnpm lint && pnpm check && pnpm test
cargo fmt --all --check
cargo clippy --workspace --all-targets -- --deny warnings
cargo test --workspace
```

Some Windows tests only run on request: the clipboard ones replace what is on your clipboard, and one asks the Windows shell for an application icon, which CI runners do not always provide:

```sh
cargo test -p magpie-clipboard -- --ignored --test-threads=1
```

### Screenshots

The pictures in `docs/media`, used here and on the website, come from a demo history, never a real one. On Windows, with Magpie closed:

```sh
powershell -ExecutionPolicy Bypass -File tools/media/capture-screenshots.ps1
```

It builds Magpie under its own identifier, so a real history is never touched, fills it from `tools/media/demo-history.json` and captures each window by itself. Retake them whenever the app's look changes noticeably.

## Project structure

```
apps/
  desktop/              The app: a Tauri shell with a Svelte 5 interface
    src/
      app/              One entry per window: popup, settings and the widget
      features/         history, preview, settings and widget, each with its state and components
      lib/              IPC bindings, formatting, theme and the base UI components
      styles/           Design tokens and base styles
    src-tauri/          Windows, tray, shortcut, image protocol and commands
  site/                 The website (Astro): sections, components and the scripts behind them
crates/
  magpie-core/          The history: clip model, SQLite storage, search and retention
  magpie-clipboard/     The system clipboard on Windows, macOS and Linux
  magpie-paste/         Pasting into the app the user was in
packages/
  magpie-sprite/        What the animated magpie is doing, shared by the widget and the website
  magpie-releases/      What each release file is and who it is for, shared by the website and the release notes
brand/                  The artwork: app icon, the magpie's poses and the illustrations
docs/media/             Screenshots for this README and the website
tools/media/            The demo history and the script that takes the screenshots
tools/release/          The script that writes the download guide into each release
```

`magpie-core` knows nothing about windows or operating systems, so its rules are tested with an in-memory database. `magpie-clipboard` turns each clipboard change into a capture for it.

## License

[MIT](LICENSE)
