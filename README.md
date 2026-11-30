<p align="center">
  <img src="docs/media/banner.webp" alt="KawaGIIF banner">
</p>

<p align="center">
  <a href="https://github.com/purgemebaby/KawaGIIF/actions/workflows/ci.yml"><img src="https://github.com/purgemebaby/KawaGIIF/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/purgemebaby/KawaGIIF/actions/workflows/codeql.yml"><img src="https://github.com/purgemebaby/KawaGIIF/actions/workflows/codeql.yml/badge.svg" alt="CodeQL"></a>
  <a href="https://github.com/purgemebaby/KawaGIIF/releases/latest"><img src="https://img.shields.io/github/v/release/purgemebaby/KawaGIIF?color=a97bff&label=version" alt="Latest version"></a>
  <a href="https://github.com/purgemebaby/KawaGIIF/releases"><img src="https://img.shields.io/github/downloads/purgemebaby/KawaGIIF/total?color=ff7bd5&label=downloads" alt="Downloads"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/purgemebaby/KawaGIIF?color=a97bff" alt="License: MIT"></a>
  <br>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4?logo=windows&logoColor=white" alt="Platform: Windows 10 | 11">
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-stable-B7410E?logo=rust&logoColor=white" alt="Rust">
  <a href="#-contributing"><img src="https://img.shields.io/badge/PRs-welcome-a97bff" alt="PRs welcome"></a>
  <a href="https://ko-fi.com/L0T824SRAJ"><img src="https://img.shields.io/badge/Ko--fi-support-72a4f2?logo=ko-fi&logoColor=white" alt="Support on Ko-fi"></a>
</p>

<h1 align="center">KawaGIIF</h1>

https://github.com/user-attachments/assets/4827124b-1fba-4b6c-9d7b-7a6401a80ddb

<h3 align="center">New Feature</h3>



https://github.com/user-attachments/assets/9722afd6-a92e-42dc-8fdf-3c6c47361bad




<a href="https://ko-fi.com/L0T824SRAJ"><img src="https://ko-fi.com/img/githubbutton_sm.svg" alt="Support me on Ko-fi"></a>


## <img src="src/assets/mascot/home.webp" height="40"> Introduction

KawaGIIF lets you drop any GIF, image or looping video straight onto your screen, with no window, no frame and no background. Just the animation, floating on top of everything, exactly where you put it.

- Set it once and it comes back every time you turn on the PC.

- Overlays sit on top of borderless-fullscreen games, ignore your clicks so they never steal focus, and the app idles in the tray using about as much memory as a browser tab.

- Layer transparent PNGs, SVGs and animated WEBPs over your wallpaper and widgets. Resize, rotate, fade and speed up each one until the setup is pixel-perfect, then save it as your layout. KawaGIIF is free, open source and made to stay out of your way.

## Contents

- [Features](#-features)
- [Download & install](#-download--install)
- [Usage](#-usage)
- [Compatibility](#compatibility)
- [Known issues](#known-issues)
- [Build from source](#-build-from-source)
- [Translations](#translations)
- [FAQ](#faq)
- [Contributing](#-contributing)
- [To Do](#to-do)
- [License](#license)

## <img src="src/assets/mascot/library.webp" height="40"> Features

**Library**

- Import GIF, WEBP, PNG (animated too), JPEG, MP4, WebM (transparent ones too) and SVG files. They are copied into the app's own folder, so moving or deleting the originals never breaks anything.
- Rename items, tag them, and filter by tag, type or name.

**Editor**

- Drag animations from the library onto the desktop.
- Move, resize, nudge and rotate each one, and set its opacity and playback speed.
- Save the layout or discard the changes.

**Memeboard**

- Pair an image, GIF or video with an MP3/WAV/OGG sound, pick how it moves (pop, DVD bounce, shake, fall, cross the screen, a path you record, a party of tiny pop-ups, or a combo counter with pixel-art flames) and give it a global shortcut: `Ctrl+AltGr+1` … `0` by default, up to 10.
- Send the sound to a virtual cable to play memes in a voice chat. `Ctrl+AltGr+Backspace` stops everything.
- `KawaGIIF.exe --fire-meme "name"` plays one from a Stream Deck. To show memes on stream, add the **KawaGIIF memes** window as a Window Capture source in OBS.
- **Bounce** has its own hop height, timing and squash, and a party can be copies of the meme itself.

**Party**

- Connect Discord and turn on _Let friends fire my memes_. Friends in your voice call who also have KawaGIIF click **Join** on your Discord profile (or ask to join from their Party), see your memes with tiny previews and play them on your PC.
- You decide who: allow someone for this call or always, deny or block them. Only people in your call can fire, when Discord says who's in it.
- See your Discord friends, who's in your call and who's sharing, and join several friends' memeboards at once.
- The sound reaches the call through the virtual cable, and the image shows if you share your screen.

**On the desktop**

- Click-through outside the editor. `Ctrl+Alt+Esc` (or `AltGr+Esc`) makes every overlay clickable. Press it again to go back to click-through.
- Optional start with Windows, restoring your saved layout.

**Interface**

- English and Spanish.
- UI font picker (any installed font), text size, window zoom and more...

## <img src="src/assets/mascot/update.webp" height="40"> Download & install

1. Download the latest `KawaGIIF_x.y.z_x64-setup.exe` from the [releases page](https://github.com/purgemebaby/KawaGIIF/releases/latest).
2. Run it. The installer is not signed yet, so Windows SmartScreen may show "Windows protected your PC": click **More info**, then **Run anyway**.
3. KawaGIIF opens with its control panel. Close the window at any time: the app keeps running in the system tray.

**Updates.** At launch KawaGIIF checks GitHub for a newer release.

**Uninstall.** Use _Settings → Apps → Installed apps → KawaGIIF → Uninstall_. Your library and settings stay in `%LOCALAPPDATA%\KawaGIIF`

## <img src="src/assets/mascot/editor.webp" height="40"> Usage

**Quick start**

1. Open **Library** and import some files.
2. Open **Editor** and drag an item from the media bar onto the desktop.
3. Move, resize or rotate it, and adjust opacity and speed in the properties panel.
4. Press **Save**. Your layout comes back every time KawaGIIF starts.

**Shortcuts**

| Keys                                     | Where                    | Action                               |
| ---------------------------------------- | ------------------------ | ------------------------------------ |
| `Ctrl` + `Alt` + `Esc` / `Ctrl` + `AltGr` + `Esc` | Anywhere                 | Toggle click-through on every overlay |
| `Delete` / `Backspace`                   | Editor                   | Remove the selected animation        |
| Arrow keys (`Shift` for 10 px)           | Editor, overlay selected | Nudge the animation by 1 px          |
| `Ctrl` + `+` / `-` / `0`, `Ctrl` + wheel | Control panel            | Zoom the interface in, out, or reset |
| `Ctrl` + `AltGr` + `1` … `0`            | Anywhere                 | Play the meme with that shortcut     |
| `Ctrl` + `AltGr` + `Backspace`          | Anywhere                 | Stop every meme                      |

## Compatibility

|                                           | Status                                                                                     |
| ----------------------------------------- | ------------------------------------------------------------------------------------------ |
| Windows 11 (25H2)                         |  Tested                                                                                  |
| Windows 10 (22H2)                         | Expected to work, not tested yet                                                        |
| Architecture                              | x64                                                                                        |
| WebView2 runtime                          | Preinstalled on Windows 11, the installer downloads it on Windows 10 if missing |
| Games in borderless / windowed fullscreen | Overlays show on top                                                                    |
| Games in exclusive fullscreen             | Not possible, see [Known issues](#known-issues)                                         |
| macOS / Linux                             | Not supported: the app right now relies on Win32 window styles                                       |

## Known issues

- No overlays over exclusive-fullscreen games. In that mode the game takes over the screen and Windows stops compositing other windows, so nothing can be drawn on top without injecting code into the game, which anti-cheat systems flag. Set the game to _borderless_ or _windowed fullscreen_ instead.
- Placed animations play muted, by design. Only memes make sound.
- Over exclusive-fullscreen games memes only play their sound, for the same reason as above.
- SmartScreen warns on first install until the app builds up reputation or gets a code-signing certificate.
- Windows 10 is not tested yet, so reports are welcome.

## <img src="src/assets/mascot/settings-body.webp" height="40"> Build from source

**Requirements**

- [Node.js](https://nodejs.org/) LTS
- [Rust](https://rustup.rs/) stable, 1.90 or newer
- The [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/): Microsoft C++ Build Tools and WebView2

```shell
git clone --filter=blob:none --sparse https://github.com/purgemebaby/KawaGIIF.git
cd KawaGIIF
git sparse-checkout set --no-cone '*' '!docs/*' #If you don't want .md overview of the app logic and profiling script.
```

**Build and run**

```shell
npm install
npm run tauri dev       # run the app with hot reload
npm run tauri build     # build the NSIS installer (src-tauri/target/release/bundle/nsis)
npm run dev             # frontend only, in a browser, with mocked backend data
cd src-tauri && cargo test
```

**Dependencies.** At runtime KawaGIIF only needs the WebView2 runtime. It is built with [Tauri 2](https://tauri.app/) (Rust + WebView2), [React 19](https://react.dev/) with TypeScript and Vite, the [`windows`](https://crates.io/crates/windows) crate for the Win32 window styles Tauri doesn't cover, [gifuct-js](https://github.com/matt-way/gifuct-js) as a GIF decoder fallback and [Motion](https://motion.dev/) for the overlay animations. The Tauri plugins are pinned to versions that match Tauri 2.11, because the `windows` crate must stay on the same version Tauri uses.

**Discord.** The Discord features use the proprietary [Discord Social SDK](https://docs.discord.com/developers/discord-social-sdk/overview), which isn't in this repository. Without it everything else builds and runs, and the Party section says it isn't available. To build with it, download the SDK from the Discord Developer Portal and put `discord_partner_sdk.dll` in `src-tauri/vendor/discord/`. `npm run tauri dev` picks it up from there; for an installer add `--config src-tauri/tauri.discord.conf.json`.

## Translations

Available languages: **English** and **Spanish**. Change the language in _Settings_.

To add a language:

1. Copy `src/i18n/en.ts` to `src/i18n/<code>.ts` and translate it. It is typed from the English file, so the compiler tells you about any missing key.
2. Register it in `DICTIONARIES` and `LANGUAGES` in `src/i18n/index.ts`.
3. Add the code to `LANGUAGES` in `src-tauri/src/config.rs`.

Then open a PR. Machine-assisted translations are fine, see the [AI policy](#ai-policy).

## FAQ
**Does KawaGIIF use internet for something?**
No telemetry, no analytics, no accounts of its own. At launch it checks this repository's GitHub releases for updates. If you sign in with Discord, it also talks to Discord: your presence, the lobby friends join, your friends list and voice channel (read on your PC, to show who can fire), tiny previews of your memes for allowed friends, and one short message for each meme they fire. The Discord sign-in is kept encrypted for your Windows user in `discord.bin`.

**Why does Windows warn me when I install it?**
The installer isn't code-signed yet. It is built in the open by [GitHub Actions](.github/workflows/release.yml) from this repository.

**How much memory does it use?**
About 140 MB with the panel in the tray and around 230 to 310 MB with one to three GIFs placed, measured on Windows 11 ([details](docs/profiling.md)). The _Simultaneous animations_ setting controls how many overlay windows are reserved.

**Where are my files and settings?**
In `%LOCALAPPDATA%\KawaGIIF`; _Settings → App folder → Open folder_ takes you there. If a data file ever gets corrupted, KawaGIIF keeps it next to the others as `<name>.broken-<date>` instead of overwriting it.

## <img src="src/assets/mascot/empty-library.webp" height="40"> Contributing

Issues and pull requests are welcome (bugs, ideas, support...) For a bug report, include your Windows version, the KawaGIIF version and the steps to reproduce it.

Before opening a pull request, make sure these pass (CI runs them too):

```shell
npx tsc --noEmit
npx prettier --check "src/**/*.{ts,tsx,css}"
npm run build
cd src-tauri
cargo clippy --all-targets -- -D warnings
cargo test
```

Conventions:

- Formatting comes from `.prettierrc.json` (tabs, single quotes, 80 columns).
- Every visible string goes through `src/i18n`, and every colour, size and spacing comes from `src/styles/tokens.css`.
- Rust commands return `AppResult`. No `unwrap` in app code.
- Commit messages follow `type(scope): summary`, for example `fix(editor): keep the selection after a resize`.
- Recommended setup: [VS Code](https://code.visualstudio.com/) with the [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) and [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer) extensions.

To report a security problem, please use a [private security advisory](https://github.com/purgemebaby/KawaGIIF/security/advisories/new) instead of a public issue.

AI tools are very welcome. You can use them to write code, documentation or translations, and send the result as a pull request. I don't mind at all if you use them. However, you stay responsible for what you submit and make sure to test it, see if CI passes, and understand it well enough to answer questions in the review. 

## To Do

**Next (0.1.x)**

Big features:
- Add a "marketplace" to search directly images, GIFs... from many sources to download them and use it without leaving the app.

**Settings and features**

- A soft limit on placed animations, based on free memory.
- One typed `set_setting` command instead of one per setting.
- Command-line arguments, fade-on-hover, a right-click menu on overlays, per-animation FPS, and a global shortcut to show or hide everything.
- Choose the media storage folder.

Done items move to the [CHANGELOG](CHANGELOG.md).


## License

KawaGIIF is released under the [MIT License](LICENSE). Installers that include the Discord Social SDK ship it under Discord's own terms, see [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES.md).
