<p align="center">
  <img src="brand/icon.png" alt="" width="128" height="128">
</p>

<h1 align="center">Magpie</h1>

<p align="center">A friendly, local clipboard history for Windows, macOS and Linux.</p>

Magpie keeps everything you copy (text, links, images and files) so you can find it again and paste it anywhere. It lives in the tray, opens with a shortcut, and never sends anything anywhere: your history is a SQLite file on your computer.

## Features

- **Everything you copy:** plain and formatted text, links, images and files, with the application each copy came from.
- **Find it fast:** search by any part of a word, ignoring case and accents, in the content or the application's name; filter by kind or pinned.
- **Preview before pasting:** text, formatted text (rendered in a sandbox), images and files, with the moment and number of times you copied them.
- **Copy back in one keystroke:** <kbd>Enter</kbd> copies, <kbd>Shift</kbd> + <kbd>Enter</kbd> copies as plain text. The latest clips are also in the tray menu.
- **Pins and retention:** pinned clips are kept forever; the rest are limited by count and age.
- **Private by design:** copies that password managers mark as private are never saved, applications can be ignored, and capturing can be paused.

## Platforms

| | Windows | macOS | Linux (X11) | Linux (Wayland) |
| --- | --- | --- | --- | --- |
| Capture and copy back | ✓ | ✓ | ✓ | ✓ with the data-control protocol (KDE, wlroots compositors); through XWayland on GNOME |
| Source application | ✓ | ✓ | ✓ | — |
| Password-manager privacy markers | ✓ | ✓ | ✓ (KDE hint) | ✓ (KDE hint) |
| Global shortcut | ✓ | ✓ | ✓ | — (open Magpie from the tray) |

The macOS and Linux backends are built and unit-tested in CI but have not been tried by hand yet; reports are welcome.

## Development

Requirements: [Node.js](https://nodejs.org) 22.23 or newer, [pnpm](https://pnpm.io) 12, [Rust](https://rustup.rs) (the toolchain is pinned in `rust-toolchain.toml`) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
pnpm install
pnpm dev        # run the desktop app
pnpm build      # build installers for this system
```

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

## Project structure

```
apps/
  desktop/              The app: a Tauri shell with a Svelte 5 interface
    src/
      app/              One entry per window: popup and settings
      features/         history, preview and settings, each with its state and components
      lib/              IPC bindings, formatting, theme and the base UI components
      styles/           Design tokens and base styles
    src-tauri/          Window, tray, shortcut, image protocol and commands
  site/                 The presentation website (Astro)
crates/
  magpie-core/          The history: clip model, SQLite storage, search and retention
  magpie-clipboard/     The system clipboard on Windows, macOS and Linux
brand/                  The app icon source
```

`magpie-core` knows nothing about windows or operating systems, so its rules are tested with an in-memory database. `magpie-clipboard` turns each clipboard change into a capture for it.

## License

[MIT](LICENSE)
