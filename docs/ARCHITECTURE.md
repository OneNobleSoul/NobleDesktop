# Architecture

> **Hinweis / Notice:** Dieses Dokument wurde mit KI (Claude) erstellt und wird noch überarbeitet.
> This document was generated with AI (Claude) and is still being revised.

NobleDesktop is a Tauri 2 app: a Rust backend and one Svelte 5 bundle that serves every window.

```
crates/noble-core   platform independent logic, tested on any system
crates/noble-image  pictures: format check, cutting out, enlarging
crates/noble-win    Win32/WinRT calls, plus stubs so everything compiles elsewhere
src-tauri           app shell: windows, commands, tray, hotkeys, command line
ui                  Svelte UI. `?view=` selects the window
looks               built-in looks as JSON, embedded at build time
```

## Rules

1. The backend owns the state. The UI changes settings only through `patch()` in
   `ui/src/lib/state/app.svelte.ts` and gets the result back as `settings` event.
2. `ui/src/lib/ipc.ts` is the contract. A new command needs an entry there, a handler in
   `mock.ts`, a handler in `src-tauri/src/commands` and its name in `src-tauri/build.rs`.
3. `crates/noble-core/src/model.rs` and `ui/src/lib/types.ts` mirror each other.
4. Before NobleDesktop changes something in Windows it records the old value in the
   restore journal. `restore_all` and the uninstaller put it back.
5. Nothing leaves the PC except: weather requests to Open-Meteo and song data to lrclib.net (both
   off by default), message services and web pages the user opens, downloads the user starts, and
   links the user clicks. No telemetry, no account.
6. No third-party artwork. Wallpapers are shaders, companions and cursors are drawn in code.
7. Colours come from the CSS variables in `theme.ts`, texts from `translator()` in German and English.

## Windows

| Label | View | Layer |
| --- | --- | --- |
| `hub` | hub | normal window with own title bar |
| `wallpaper-N` | wallpaper | child of the desktop, behind the icons, one per monitor |
| `desk-N` | desk | bottom of the z-order, widgets, click-through outside of widgets |
| `overlay-N` | overlay | topmost, effects and companion, click-through outside of the companion |
| `dock` | dock | topmost, floats above maximized windows. Reserves its edge as app bar only with `dock.reserve` |
| `island` | island | topmost at the top centre of the main monitor, click-through outside of the capsule or panel |
| `flyout` | flyout | clipboard, shelf, mixer, palette, quick settings and the files of the desktop, hides when it loses focus |
| `recorder` | recorder | small topmost bar while recording |
| `message-ID` | remote page | WhatsApp, Telegram and so on. No access to any command |
| `web` | remote page | pictures for the boards. Own profile, no access to any command |

Rules for the backend that are easy to break:

- `show()` and `hide()` of the window library write all styles anew. The layers would lose their
  place in the desktop and appear in Alt+Tab. Use `windows::set_visible()` for them.
- Never hold a lock of `AppState` across a call that touches one of our own windows. Windows asks
  the main thread, and the main thread may be waiting for that lock.
- Explorer can restart at any time and takes its child windows along. `Desktop::health()` in
  `services.rs` puts them back.
- `windows::monitors()` is the area for our own windows, without the strip of a floating dock.
  Whatever other programs do is judged by `windows::system_monitors()`.

## Remote pages

`messages::is_remote_window()` has to be true for every window that shows a page from the web. Such
windows are in no capability, get no events and no files from the scheme `media`.

The window `web` runs `src-tauri/src/web.js`, which offers a button on pictures and starts a normal
download. `web.rs` checks the finished file (content, size, rate) before `boards::receive()` takes it.

## Helpers from outside

Downloads use yt-dlp and ffmpeg of the user. `noble_win::tools` finds them and runs them in a job
object that ends with the app. Links are passed after `--`, and the configuration and plugins of the
user are ignored. `noble-core/src/downloads` builds the arguments and reads the output.
yt-dlp only downloads and is never told where ffmpeg is. Joining and converting are our own calls of
ffprobe and ffmpeg with a list of allowed formats, because a disguised playlist could otherwise make
them open a network share. The list of downloads is kept in `downloads.json`.

## Files of the user

Pictures and videos reach the UI through the scheme `media` (`src-tauri/src/media.rs`). The backend
publishes a single file under a random address, and message windows are refused. There is no access
to folders.

JSON files are written to a temporary file first and keep a `.bak` copy. `store::read_with()` falls
back to it when the file is damaged. Whoever deletes user data also renews the copy.

## Processes

| Process | Purpose |
| --- | --- |
| `nobledesktop` | the app, one per user session |
| `nobledesktop --watch <pid>` | runs while something in Windows is changed and restores it if the app dies |
| `nobledesktop --write-hosts` | short elevated copy that only writes the block list |

`--quit` and the installer end the app through a named event (`noble-win/src/instance.rs`) and wait
until it has put everything back.

## Time in scenes

Wallpaper and the glass behind widgets are drawn in different windows. Both derive the scene
time from the wall clock (`sceneTime()` in `ui/src/lib/scenes`), so they show the same picture.
