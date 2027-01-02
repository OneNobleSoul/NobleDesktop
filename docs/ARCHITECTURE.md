# Architecture

> **Hinweis / Notice:** Dieses Dokument wurde mit KI (Claude) erstellt und wird noch überarbeitet.
> This document was generated with AI (Claude) and is still being revised.

NobleDesktop is a Tauri 2 app: a Rust backend and one Svelte 5 bundle that serves every window.

```
crates/noble-core   platform independent logic, tested on any system
crates/noble-backup backups: writing, checking, putting in place at the next start, undoing
crates/noble-hosts  small program with administrator rights that writes the block list
crates/noble-image  pictures: format check, cutting out, enlarging
crates/noble-win    Win32/WinRT calls, plus stubs so everything compiles elsewhere
src-tauri           app shell: windows, commands, tray, hotkeys, command line
ui                  Svelte UI. `?view=` selects the window
looks               built-in looks as JSON, embedded at build time
examples/widgets    a custom widget to start from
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
   off by default), the question for a new version to api.github.com (the setup asks the user),
   requests for the calendar links the user enters, message services and web pages the user opens,
   downloads the user starts, and links the user clicks. No telemetry, no account.
6. No third-party artwork. Wallpapers are shaders, companions and cursors are drawn in code.
7. Colours come from the CSS variables in `theme.ts`, texts from `translator()` in German and English.
8. Errors cross the contract as short English texts. `toast.svelte.ts` has the translations, and a new
   error that users can see needs an entry there.
9. The log and the problem report contain no titles, paths, addresses or texts of the user. `log!`
   removes what looks like one, but callers leave it out themselves.

## Windows

| Label | View | Layer |
| --- | --- | --- |
| `hub` | hub | normal window with own title bar |
| `wallpaper-N` | wallpaper | child of the desktop, behind the icons, one per monitor |
| `desk-N` | desk | bottom of the z-order, widgets, click-through outside of widgets |
| `den-N` | den | bottom of the z-order, in front of the widgets. Only with `companion.behind`, for the companion alone |
| `beside-N` | beside | bottom of the z-order, between the companion and the widgets. Clock, music, mixer and so on for the screen beside a game. Takes no focus |
| `overlay-N` | overlay | topmost, effects and companion, click-through outside of the companion |
| `dock-N` | dock | topmost, one per chosen monitor, floats above maximized windows. Reserves its edge as app bar only with `dock.reserve`. That edge is in the restore journal, and the watchdog gives it back after a crash |
| `island` | island | topmost at the top centre of the main monitor, click-through outside of the capsule or panel |
| `flyout` | flyout | clipboard, shelf, mixer, palette, quick settings, copied text and the files of the desktop, hides when it loses focus |
| `shot-N` | shot | normal window with own title bar, one per screenshot. N counts up and is no monitor |
| `recorder` | recorder | small topmost bar while recording |
| `message-ID` | remote page | WhatsApp, Telegram and so on. No access to any command |
| `web` | remote page | pictures for the boards. Own profile, no access to any command |

The layers on the desktop are, from front to back: `den-N`, `beside-N`, `desk-N`, `wallpaper-N`. `windows::level()`
decides the order in which they get their place, because each one goes below what is there already. The companion and
the view beside a game come in front of the programs only when the user asks for it (`desktop::bring_forward()`,
`desktop::lift()`).

`dock::is_on()` decides which monitors have a dock, and `hasDock` in `ui/src/lib/tools/screens.ts` is the same rule for
the UI. While no chosen monitor is connected, the main one has it. Every dock gets the whole list of windows and picks
its own. A flyout opens on the monitor of the dock that was clicked.

Rules for the backend that are easy to break:

- `show()` and `hide()` of the window library write all styles anew. The layers would lose their
  place in the desktop and appear in Alt+Tab. Use `windows::set_visible()`, for every window: it also
  asks discreet mode first.
- Never hold a lock of `AppState` across a call that touches one of our own windows. Windows asks
  the main thread, and the main thread may be waiting for that lock.
- Explorer can restart at any time and takes its child windows along. `Desktop::health()` in
  `services.rs` puts them back. Windows does not tell the window library about it, so `gone.rs` has to
  free the name of the dead window first.
- Explorer shows its taskbar again after every change of the resolution, so whenever a game starts or ends.
  `noble_win::shell_events` hears that and hides it at once. Setting auto-hide has the same effect, so
  `taskbar::hide()` only does it when it is not set yet.
- Two questions about fullscreen: `is_fullscreen()` is true while an app fills the monitor and decides about
  pauses. `is_immersed()` also asks whether the user is in it, and decides whether dock, island and overlays
  stay away. They come back with the start menu or Alt+Tab, although the game still fills the screen.
- `windows::monitors()` is the area for our own windows, each monitor without the strip of its own floating dock.
  Whatever other programs do is judged by `windows::system_monitors()`.
- `windows::monitors()` reads the settings, so it panics before `AppState` exists. Code that runs earlier,
  such as the end of an import, may only use `windows::system_monitors()`.

## Companion and games

Every monitor has an overlay of its own, and the animal is in one of them. `companion.rs` knows which one and hands it
over: it asks the overlay (`companion:call`), that one lets the animal walk out and answers with `companion_go`,
then all overlays hear `companion:here`. An overlay that does not answer loses the animal after a minute.

With `companion.behind` the animal is in `den-N` instead, and the overlay only speaks for it. `companion::stage()` names
the window with the animal, `companion::tell()` talks to the one that speaks. The animal stands still on
`companion:rests`, not on `visuals:paused`: with `companion.awake` it goes on in turbo and on battery.

`companion::second_at()` tells where a second animal is, and `secondAt` in `ui/src/views/overlay/homes.ts` is the same
rule for the UI. The backend only remembers whether it is a `guest` of the first one because a game fills its own screen.
After the game it is asked to go home (`leaving`), and `companion:call` then has `who`. Only the first one speaks.

`rewards.rs` counts treats for focus and habits in `rewards.json` and tells the windows with the event `rewards`. The
rules are in `noble_core::rewards`. The total never goes down, also not when a backup is imported.

`games.rs` compares the names of the running programs with the list in `noble_core::games`. It must stay that way:
no reading of a game's memory, files or local services, nothing injected, nothing drawn over a game that fills its
screen. Protections against cheats such as Vanguard may ban the user for that. The dock, the workspaces, the
clipboard, the mixer and the list for your own games ask Windows for the path of a program with a window
(`processes::exe_path`), with the weakest right there is. Turbo finds the programs it closes in the list of running
ones and opens none of them. The view beside a game leaves games out of its mixer before it asks for a path
(`audio::state_without`), and no key is pressed in a game: `commands::clipboard::paste_target()` has no window then, and
the text is only copied. Known games count there even when the user has taken them off the list (`games::is_game`).

What a profile changes goes back after the game, every part on its own and only where it is still as the game got it.
What the user has changed meanwhile stays.

| Part | While the game runs | Way back |
| --- | --- | --- |
| Look (`games/profile.rs`) | in the settings, without dock and pointer. `activeLook` is null | `KeptLook`, also in `game-profile.json` for the next start after a crash |
| Volumes (`games/volumes.rs`) | set once per program, when its sound is there | restore journal, also by the watchdog. A closed program or a missing device waits there |
| Turbo | `games::wants_turbo()` decides, a profile of its own before the general switch | restore journal for the power plan |
| Night light, discreet mode | `runtime.true_colors`, `discreet::set_game()` | only in memory, so they end with the app |

`profile::own_settings()` are the settings without the look of the game. Backups use them. Locks are taken in the order
settings, `KEPT`, undo.

`beside.rs` is the only place that knows where the view beside a game is. It opens three seconds after a game has filled
a screen, and only on a free one. Once open it stays there, also when a video covers it, until a game starts on top of it
or the user chooses another screen.

## Discreet mode

Windows leaves our windows out of screenshots and shared screens (`discreet.rs`, `noble_win::screen`).
`discreet::guard()` runs before a window appears, and a window that Windows refuses to leave out stays
hidden. Twice a second `discreet::check()` looks for windows that came in another way.

Tooltips, select lists and menus are windows that Windows draws for the page, so they would stay
visible. `quiet.js` replaces them in our pages. Notifications go through `notify_private()`, which
says nothing about the content while the mode is on. Lists in message services and custom widgets
stay visible, and the settings say so. People next to the screen see everything, so the texts never
call the mode protected or secure.

## Screenshots

`pick.rs` lets the user select an area, for screenshots and for text from the screen. It refuses and ends while a game
fills a screen. `discreet::leave_out()` keeps dock, island, companion and the view beside a game out of the picture.

An unsaved picture is only in `AppState.shots`. The scheme `media` serves it to its own `shot-N` with `no-store`. The
editor sends the finished PNG, and `noble_image::plain_png()` keeps nothing but the colours. Saving writes no `.bak`,
because that would keep what the user has just blacked out. Quitting from the app asks first, and updates and imports are
refused (`app::nothing_runs()`). `--quit`, the installer and the end of Windows do not ask, and the picture is gone.

## Text snippets

`noble_core::snippets` has the limits, the rules for terminals and the file, `ui/src/lib/snippets/fill.ts` fills the
placeholders. The text is base64 in `snippets.json`, so that a virus scanner does not take the whole list because of one
command. That is no encryption, and the texts of the app must not call it that. Inserting goes through
`clipboard::write_secret()`, which keeps it out of every history.

## Remote pages

`messages::is_remote_window()` has to be true for every window that shows a page from the web. Such
windows are in no capability, get no events and no files from the scheme `media`.

The window `web` runs `src-tauri/src/web.js`, which offers a button on pictures and starts a normal
download. `web.rs` checks the finished file (content, size, rate) before `boards::receive()` takes it.

## Requests of the backend

`noble_win::http` is the only place in the backend that talks to the network, for calendars and new
versions. It uses WinHTTP with the certificates and the proxy of Windows, sends no cookies, follows
redirects itself and never puts an address into an error, because a calendar link is like a password.

- Calendars (`calendar.rs`): links and loaded appointments are encrypted with the account of the user
  (`noble_win::secret`). Without a network the last state stays, with a note how old it is.
  `noble-core/src/calendar` reads iCalendar files, including time zones and repeated appointments.
- New versions (`update.rs`): a question to GitHub once a day if the user wants it, or on a click.
  Nothing installs by itself. The setup needs a minisign signature for the key in
  `src-tauri/update-key.pub` and stays locked between the check and the start. While that file is
  empty the app only shows the page of the release. `app::ready_to_restart()` refuses while a recording
  or a backup runs or something is not saved.

## Custom widgets

A widget of somebody else is a zip file with `widget.json` and a page. `noble-core/src/guests` checks
and stores it, `guests/scheme.rs` serves it from `http://widget.w<slot>.localhost/<id>/`. The desk
shows it in a frame:

- Every slot is an origin of its own. For Tauri it is a foreign page, so it can call no command.
- `sandbox`, a strict policy and the header `Connection-Allowlist` keep it off the network. Only
  WebView2 152 and later knows the header, so custom widgets do not run on older versions.
- It talks to the desk through `noble-1.js` and messages with checked sizes and names.
- `flood.rs` stops a widget that asks for files without an end.

`tools/guest-probe` is a widget that tries to get out. A test on Windows runs it with and without the
header. The app may only claim that widgets reach nothing while that test passes.

## Workspaces

A workspace is a list of programs, folders and web pages with a place for each window
(`noble-core/src/workspaces`, `workspaces/run.rs`). One that comes from a file goes through
`from_outside()`: it has no hotkey and starts nothing until the user has seen every command line.

## Backups

A backup is one zip file, not encrypted, without calendar links, clipboard and sign-ins. Importing has
two steps: the running app checks the file and unpacks it next to the data, and the next start calls
`noble_backup::finish()` before `AppState::open()` reads anything. If the start is interrupted, the
next one goes on or puts the old state back. The old state stays in `undo` for 30 days. Everything in a
backup passes the same checks as a single file from somebody else.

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
| `nobledesktop-hosts.exe` | short program with administrator rights that only writes the block list |

`src-tauri/build.rs` builds the helper `nobledesktop-hosts.exe` and compiles its checksum into the app.
The first time, the helper next to the app compares itself with the checksum and copies itself to
`C:\Program Files\NobleDesktop`. From then on that copy runs, which no program of the user can exchange.
Windows asks for every change. The helper treats its command line as hostile and only touches its own
block in the hosts file.

`--quit` and the installer end the app through a named event (`noble-win/src/instance.rs`) and wait
until it has put everything back.

## Time in scenes

Wallpaper and the glass behind widgets are drawn in different windows. Both derive the scene
time from the wall clock (`sceneTime()` in `ui/src/lib/scenes`), so they show the same picture.
