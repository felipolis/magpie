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

Magpie keeps everything you copy (text, links, images and files) so you can find it again and paste it anywhere. It lives in the tray, opens with a shortcut, and never sends anything anywhere: your history is an encrypted file on your computer.

Turn on its artificial intelligence and it also finds screenshots by the words in them and clips by what they mean, and rewrites or translates text before you paste it, all running on your computer too.

## Features

- **Everything you copy:** plain and formatted text, links, images and files, with the application each copy came from.
- **Knows what you copied:** colors, JSON, tables, code, Markdown, dates, calculations, emails, phone numbers, Pix codes, CPF and CNPJ numbers, tracking codes and more, each previewed the way it reads best, with actions to match: format or compact JSON, turn a color or a table into another format, work out a calculation, drop the tracking from a link, call a number or open WhatsApp, open a map, track a parcel.
- **Edit before pasting:** <kbd>Ctrl</kbd> + <kbd>E</kbd> opens the clip's text, or what an action made of it, to change by hand or with a click (case, spaces, lines) before you paste it.
- **Secrets stay hidden:** passwords, API keys, tokens, card numbers and CPFs are named, never shown, until you ask to see one. They are forgotten after five minutes unless you pin them, or you can have them never saved, or kept like any copy.
- **Find it fast:** search by any part of a word, ignoring case and accents, in the content or the application's name; filter by kind or pinned.
- **Preview before pasting:** text, formatted text (rendered in a sandbox), images and files, with the moment and number of times you copied them.
- **Paste in one keystroke:** <kbd>Enter</kbd> pastes the clip straight into the app you were using, <kbd>Ctrl</kbd> + <kbd>Enter</kbd> (<kbd>⌘</kbd> + <kbd>Enter</kbd> on macOS) only copies it, and <kbd>Shift</kbd> drops the formatting. You can swap the two actions in the settings. The latest clips are also in the tray menu.
- **A magpie on your screen:** an optional bird that floats above your windows, blinks and tilts its head, and pecks whenever you copy something. Click it to open your history without leaving the app you are typing in; drag it anywhere, right-click it for its menu, or hide it from the tray.
- **Pins and retention:** pinned clips are kept forever; the rest are limited by count and age.
- **Artificial intelligence, on your computer:** one switch finds screenshots by the words in them and clips by what they mean, across more than 100 languages, and adds an assistant that rewrites, shortens, summarizes and translates text before you paste it. Optional, and nothing leaves your computer ([more](#artificial-intelligence)).
- **Updates itself:** Magpie looks for a newer signed release a few times a day and installs it when you say.
- **Private by design:** your history is encrypted on disk, with its key in your system's credential store; copies that password managers mark as private are never saved, applications can be ignored, and capturing can be paused.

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
| <kbd>Ctrl</kbd> + <kbd>E</kbd> | Edit it before pasting |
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

## Artificial intelligence

Turn on **Artificial intelligence** in the settings and Magpie can:

- **Find screenshots by the words in them:** it reads the text in every image you copy, in any script: a fast reader handles the Latin alphabet, and the assistant transcribes the rest (Cyrillic, Chinese, Japanese, Korean, Arabic, Devanagari...).
- **Find clips by what they mean:** search in your own language and find related clips written in any other, images included, in one list with the literal matches. Your search is also translated to English, so it finds what is written in English word for word. The models understand more than 100 languages, the most widely spoken ones best.
- **Rewrite before you paste:** in Edit before pasting, fix the writing, make a text more formal, friendlier or shorter, summarize it, or translate it to English, Portuguese or Spanish.
- **Describe images:** each image gets a short description in English, so searching finds it by what it shows, in any language.

<p align="center">
  <img src="docs/media/search-meaning.png" alt="A search written in Portuguese finding an English message by what it means." width="49%">
  <img src="docs/media/compose.png" alt="Edit before pasting with the assistant's actions, after translating a message to Spanish." width="49%">
</p>

<p align="center">
  <img src="docs/media/search-images.png" alt="A search finding a screenshot by a word in it, with the image's description." width="49%">
  <img src="docs/media/settings-ai.png" alt="The artificial intelligence settings: one switch, the graphics card, and the space its files take, below the history's encryption." width="49%">
</p>

It all runs on your computer; nothing is sent anywhere, and secrets are never indexed. The assistant runs on the graphics card when there is one (Vulkan on Windows and Linux, Metal on a Mac), several times faster, and on the processor otherwise; **Use the graphics card** in the settings turns that off. Turning it on downloads about 3 to 5 GB once, verified against a pinned checksum; the larger assistant model is used on computers with 16 GB of memory or more. While it is on, the assistant uses about 3 to 6 GB of memory. Turning it off keeps the files, so it comes back at once; **Space on this computer** in the settings deletes them.

It is made of open models and runtimes, each downloaded from its official source:

| Part | What it does | License |
| --- | --- | --- |
| [PP-OCRv5](https://huggingface.co/PaddlePaddle/latin_PP-OCRv5_mobile_rec_onnx) (Latin) | Finds the text in images and reads the Latin alphabet | Apache 2.0 |
| [EmbeddingGemma 2](https://huggingface.co/onnx-community/embeddinggemma-2-ONNX) | Search by meaning, for texts and images | Apache 2.0 |
| [Gemma 4](https://huggingface.co/ggml-org/gemma-4-E4B-it-GGUF) (E4B, or E2B with less memory) | The assistant, image descriptions, text in other scripts and search translation | Apache 2.0 |
| [ONNX Runtime](https://onnxruntime.ai) and [llama.cpp](https://github.com/ggml-org/llama.cpp) | Run the models | MIT |

It works on Windows (x64), macOS on Apple silicon and Linux (x86-64); there is no runtime for Intel Macs. On Windows it needs the [Microsoft Visual C++ Redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist), which most computers already have.

Its files stay in Magpie's local data folder, in `models`: `%LOCALAPPDATA%\app.magpie.desktop\models` on Windows, and next to the history on macOS and Linux.

## Uninstall

On Windows, uninstall Magpie from **Settings › Apps**. The artificial intelligence files are always deleted; tick **Delete the application data** to delete your history and settings too. On macOS and Linux, delete the app, then the data folder above if you want your history gone as well.

## Platforms

| | Windows | macOS | Linux (X11) | Linux (Wayland) |
| --- | --- | --- | --- | --- |
| Capture and copy back | ✓ | ✓ | ✓ | ✓ with the data-control protocol (KDE, wlroots compositors); through XWayland on GNOME |
| Source application | ✓ | ✓ | ✓ | — |
| Password-manager privacy markers | ✓ | ✓ | ✓ (KDE hint) | ✓ (KDE hint) |
| Encrypted history | ✓ key in Credential Manager | ✓ key in the keychain | ✓ with a Secret Service such as GNOME Keyring; unencrypted without one | ✓ with a Secret Service such as GNOME Keyring; unencrypted without one |
| Global shortcut | ✓ | ✓ | ✓ | — (open Magpie from the tray) |
| Paste into the previous app | ✓ | ✓ after granting Accessibility access | ✓ | — (Magpie copies; press <kbd>Ctrl</kbd> + <kbd>V</kbd>) |
| The magpie on screen | ✓ | ✓ | ✓ | Shown, but the compositor decides where it goes and whether it stays on top |
| Artificial intelligence | ✓ (x64) | ✓ on Apple silicon | ✓ (x86-64) | ✓ (x86-64) |

Pasting types <kbd>Ctrl</kbd> + <kbd>V</kbd> (<kbd>⌘</kbd> + <kbd>V</kbd> on macOS) into the app that was in front when Magpie opened. Windows does not let an app type into one running as administrator unless Magpie runs as administrator too; macOS asks once for Accessibility access in System Settings.

The macOS and Linux backends are built and unit-tested in CI but have not been tried by hand yet; reports are welcome.

## Development

Requirements: [Node.js](https://nodejs.org) 22.23 or newer, [pnpm](https://pnpm.io) 12, [Rust](https://rustup.rs) (the toolchain is pinned in `rust-toolchain.toml`) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system. The history is encrypted with [SQLCipher](https://www.zetetic.net/sqlcipher/), built with OpenSSL on Windows and Linux: that build needs Perl and `make` on Linux, and on Windows [Strawberry Perl](https://strawberryperl.com) and [NASM](https://www.nasm.us) in your `PATH` (from PowerShell, not Git Bash, whose Perl cannot build it).

Every command runs from the repository root:

```sh
pnpm install --frozen-lockfile
pnpm dev:desktop        # the app
pnpm dev:site           # the website
pnpm verify             # every check CI runs
```

| Script | What it does |
| --- | --- |
| `pnpm dev:desktop`, `pnpm build:desktop` | Opens the app while you work on it, reloading as the code changes; builds an installer for this system into `target/release/bundle`, without the update signature only releases have |
| `pnpm dev:site`, `pnpm build:site` | Serves the website while you work on it; builds it into `apps/site/dist` |
| `pnpm verify` | Both below, as CI runs them |
| `pnpm verify:interface` | Prettier, ESLint, the type checks and the Vitest tests |
| `pnpm verify:rust` | rustfmt, Clippy and the Rust tests |
| `pnpm format` | Formats the code with Prettier |
| `pnpm clean:all` | Frees the disk: deletes everything generated or downloaded (see below) |

Each app keeps its own scripts too (`apps/desktop` and `apps/site`); the ones above call them.

Building fills the disk: Rust's `target` folder alone can pass 60 GB. `pnpm clean:all` deletes the builds, the installed dependencies, the AI models, the demo app's data and Tauri's cache (shared with your other projects, which download again what they need). It keeps your clipboard history, Magpie's settings, any `.env` file, and the caches of pnpm and Cargo. Close Magpie first, and expect the next run to download and compile everything again. The models are the installed Magpie's too: with its artificial intelligence on, it downloads them again as soon as it opens.

The website is published to Cloudflare Workers by `.github/workflows/site.yml` whenever it changes on `main`.

Some Windows tests only run on request: the clipboard ones replace what is on your clipboard, and one asks the Windows shell for an application icon, which CI runners do not always provide:

```sh
cargo test -p magpie-clipboard -- --ignored --test-threads=1
```

### Screenshots

The pictures in `docs/media`, used here and on the website, come from a demo history, never a real one. On Windows, with Magpie closed:

```sh
powershell -ExecutionPolicy Bypass -File tools/media/capture-screenshots.ps1
```

It builds Magpie under its own identifier, so a real history is never touched, fills it from `tools/media/demo-history.json` and captures each window by itself. The artificial intelligence shots need its models in `%LOCALAPPDATA%\app.magpie.demo\models`; turn it on once in a demo run to download them. Retake the pictures whenever the app's look changes noticeably.

## Project structure

```
apps/
  desktop/              The app: a Tauri shell with a Svelte 5 interface
    src/
      app/              One entry per window: popup, settings and the widget
      features/         history, preview, actions, compose, ai, updates, settings and widget
      lib/              IPC bindings, formatting, theme and the base UI components
      styles/           Design tokens and base styles
    src-tauri/          Windows, tray, shortcut, image protocol, local AI, updates and commands
  site/                 The website (Astro): sections, components and the scripts behind them
crates/
  magpie-core/          The history: clip model, encrypted SQLite storage, search, retention and the AI index
  magpie-detect/        What a copied text is (color, JSON, phone...) and whether it is a secret
  magpie-models/        Downloads the AI models and runtimes, pinned and verified
  magpie-ai/            Runs them: reading images, embeddings and the assistant
  magpie-clipboard/     The system clipboard on Windows, macOS and Linux
  magpie-paste/         Pasting into the app the user was in
packages/
  magpie-sprite/        What the animated magpie is doing, shared by the widget and the website
  magpie-releases/      What each release file is and who it is for, shared by the website and the release notes
brand/                  The artwork: app icon, the magpie's poses and the illustrations
docs/media/             Screenshots for this README and the website
tools/media/            The demo history and the script that takes the screenshots
tools/release/          The script that writes the download guide into each release
tools/clean.ts          Deletes everything generated or downloaded, for `pnpm clean:all`
```

`magpie-core` knows nothing about windows or operating systems, so its rules are tested with an in-memory database. `magpie-clipboard` turns each clipboard change into a capture for it.

## License

[MIT](LICENSE). Magpie includes [SQLCipher](https://github.com/sqlcipher/sqlcipher) (BSD 3-Clause) and, on Windows and Linux, [OpenSSL](https://www.openssl.org) (Apache 2.0).
