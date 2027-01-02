//! Brings settings from files, looks and the UI into the ranges the rest of the app relies on.
//! Nothing here fails: a value that makes no sense is replaced or dropped.
//!
//! Free texts keep their outer spaces. The UI saves while the user types, trimming would swallow
//! the space in the middle of a name.

use crate::games;
use crate::model::*;
use crate::schedule::{format_hhmm, parse_hhmm};
use crate::workspaces;
use std::collections::HashSet;
use std::ops::RangeInclusive;

pub const MAX_WIDGETS: usize = 60;
const MAX_RULES: usize = 50;
const MAX_PINNED: usize = 100;
const MAX_SERVICES: usize = 20;
const MAX_LIST: usize = 200;
const MAX_FOLDERS: usize = 32;
const MAX_DOMAINS: usize = 2000;
const MAX_NAME: usize = 100;
const MAX_FILE_NAME: usize = 260;
const MAX_DOMAIN: usize = 253;
const MAX_HOTKEY: usize = 64;
const MAX_ID: usize = 64;
/// Longest path Windows supports.
const MAX_PATH: usize = 32_767;
const MAX_URL: usize = 4096;
const MAX_WIDGET_CONFIG_BYTES: usize = 16 * 1024;
const MAX_MONITOR: u32 = 15;
/// Longest language tag of Windows that means anything here.
const MAX_LANGUAGE: usize = 35;
const MAX_REMIND_MIN: u32 = 120;
const MAX_BREAK_MIN: u32 = 600;
const MAX_CROSSHAIRS: usize = 60;
/// Characters in the code of a crosshair. The longest the game writes have about 300.
const MAX_CROSSHAIR: usize = 1000;
/// What the name of a file cannot hold.
const NOT_IN_NAMES: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const MAX_PROFILES: usize = 50;
const MAX_VOLUMES: usize = 12;
/// The sounds of Windows in a list of volumes.
const SYSTEM_SOUNDS: &str = "system";
/// Shows the pages of many programs, this one included. They would all change together.
const WEB_VIEW: &str = "msedgewebview2.exe";
const WIDGET_SIZE: RangeInclusive<f32> = 40.0..=4000.0;

/// Clamps and repairs everything in the settings. Running it twice changes nothing more.
pub fn sanitize_settings(settings: &mut Settings) {
    let defaults = Settings::default();
    settings.version = SETTINGS_VERSION;
    for (module, on) in defaults.modules {
        settings.modules.entry(module).or_insert(on);
    }
    if !settings.active_look.as_deref().is_some_and(is_look_id) {
        settings.active_look = None;
    }
    sanitize_appearance(&mut settings.appearance);
    sanitize_auto_look(&mut settings.auto_look);
    sanitize_performance(&mut settings.performance);
    sanitize_dock(&mut settings.dock);
    sanitize_clipboard(&mut settings.clipboard);
    sanitize_focus(&mut settings.focus);
    sanitize_guard(&mut settings.guard);
    clean_list(&mut settings.blocker.domains, MAX_DOMAINS, MAX_DOMAIN);
    sanitize_night_light(&mut settings.night_light);
    clean_list(&mut settings.turbo.close_apps, MAX_LIST, MAX_FILE_NAME);
    sanitize_weather(&mut settings.weather);
    sanitize_messages(&mut settings.messages);
    sanitize_hotkeys(settings);
    settings.recorder.fps = settings.recorder.fps.clamp(10, 120);
    clear_relative_path(&mut settings.recorder.folder);
    clear_relative_path(&mut settings.downloads.folder);
    clear_relative_path(&mut settings.screenshot.folder);
    settings.files.folders.retain(|folder| is_absolute_path(folder));
    settings.files.folders.truncate(MAX_FOLDERS);
    sanitize_language(&mut settings.screen_text.language);
    settings.companion.monitor = settings.companion.monitor.min(MAX_MONITOR);
    sanitize_second(&mut settings.companion.second);
    settings.calendar.remind_min = settings.calendar.remind_min.min(MAX_REMIND_MIN);
    sanitize_games(&mut settings.games);
}

fn sanitize_games(games: &mut GamesSettings) {
    let defaults = GamesSettings::default();
    games.extra.iter_mut().for_each(as_program);
    games.extra.retain(|program| !program.contains(NOT_IN_NAMES));
    clean_list(&mut games.extra, MAX_LIST, MAX_FILE_NAME);
    clean_list(&mut games.skip, MAX_LIST, MAX_ID);
    clean_list(&mut games.agents_skip, MAX_LIST, MAX_NAME);
    clean_list(&mut games.agents_extra, MAX_LIST, MAX_NAME);
    games.break_min = games.break_min.min(MAX_BREAK_MIN);
    games.dpi = games.dpi.clamp(50, 64_000);
    if !(0.0001..=1000.0).contains(&games.sens) {
        games.sens = defaults.sens;
    }
    keep_id(&mut games.sens_game, &defaults.sens_game);
    let is_code = |code: &str| {
        code.len() <= MAX_CROSSHAIR && !code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ';' | '.' | '-'))
    };
    games.crosshairs.retain(|crosshair| is_code(&crosshair.code));
    games.crosshairs.truncate(MAX_CROSSHAIRS);
    let mut used = HashSet::new();
    for crosshair in &mut games.crosshairs {
        crosshair.id = unique_id(&mut used, &crosshair.id, "crosshair");
        clean_text(&mut crosshair.name, MAX_NAME);
    }
    sanitize_profiles(&mut games.profiles, &games.extra);
    games.beside.monitor = games.beside.monitor.min(MAX_MONITOR);
    let mut shown = HashSet::new();
    games.beside.tiles.retain(|tile| shown.insert(*tile));
    if games.beside.tiles.is_empty() {
        games.beside.tiles = defaults.beside.tiles;
    }
}

/// Profiles of games that are no longer in the list stay, the game may come back. A game itself never
/// gets a volume.
fn sanitize_profiles(profiles: &mut Vec<GameProfile>, extra: &[String]) {
    let mut named = HashSet::new();
    profiles.retain_mut(|profile| {
        profile.game = profile.game.trim().to_lowercase();
        is_file_name(&profile.game) && named.insert(profile.game.clone())
    });
    profiles.truncate(MAX_PROFILES);
    for profile in profiles {
        if !is_look_id(&profile.look_id) {
            profile.look_id.clear();
        }
        let mut changed = HashSet::new();
        profile.volumes.retain_mut(|volume| {
            if volume.program.trim().eq_ignore_ascii_case(SYSTEM_SOUNDS) {
                volume.program = SYSTEM_SOUNDS.to_owned();
            } else {
                as_program(&mut volume.program);
            }
            volume.volume = volume.volume.min(100);
            let program = &volume.program;
            is_file_name(program)
                && program != WEB_VIEW
                && !games::is_known(program)
                && !extra.contains(program)
                && changed.insert(program.clone())
        });
        profile.volumes.truncate(MAX_VOLUMES);
    }
}

/// The form programs have in the list of running ones: lower case with `.exe`.
fn as_program(program: &mut String) {
    *program = program.trim().to_lowercase();
    if !program.is_empty() && !program.ends_with(".exe") {
        program.push_str(".exe");
    }
}

fn is_file_name(name: &str) -> bool {
    (1..=MAX_FILE_NAME).contains(&name.chars().count()) && !name.contains(NOT_IN_NAMES) && !name.chars().any(char::is_control)
}

/// The part a look controls. Also used for look files from other people.
pub fn sanitize_appearance(appearance: &mut Appearance) {
    sanitize_wallpaper(&mut appearance.wallpaper);
    sanitize_palette(&mut appearance.palette);

    let surface = &mut appearance.surface;
    let surface_defaults = SurfaceStyle::default();
    clamp(&mut surface.radius, 0.0..=40.0, surface_defaults.radius);
    clamp(&mut surface.opacity, 0.0..=1.0, surface_defaults.opacity);

    let effects = &mut appearance.effects;
    let effect_defaults = Effects::default();
    clamp(&mut effects.intensity, 0.0..=1.0, effect_defaults.intensity);
    clamp(&mut effects.wind, -1.0..=1.0, effect_defaults.wind);

    sanitize_companion(&mut appearance.companion, &Companion::default());

    let cursor = &mut appearance.cursor;
    fix_color(&mut cursor.color, &Cursor::default().color);
    cursor.size = cursor.size.clamp(24, 96);

    appearance.dock.icon_size = appearance.dock.icon_size.clamp(28, 80);
    sanitize_widgets(&mut appearance.widgets);
}

fn sanitize_companion(companion: &mut Companion, defaults: &Companion) {
    clean_text(&mut companion.name, 40);
    keep_id(&mut companion.skin, &defaults.skin);
    clamp(&mut companion.size, 0.5..=2.5, defaults.size);
}

fn sanitize_second(second: &mut SecondCompanion) {
    second.monitor = second.monitor.min(MAX_MONITOR);
    sanitize_companion(&mut second.look, &SecondCompanion::default().look);
}

fn sanitize_wallpaper(wallpaper: &mut Wallpaper) {
    let defaults = Wallpaper::default();
    keep_id(&mut wallpaper.scene, &defaults.scene);
    clear_relative_path(&mut wallpaper.path);
    clamp(&mut wallpaper.speed, 0.0..=3.0, defaults.speed);
    clamp(&mut wallpaper.dim, 0.0..=1.0, defaults.dim);
    clamp(&mut wallpaper.blur, 0.0..=60.0, defaults.blur);
}

fn sanitize_palette(palette: &mut Palette) {
    let defaults = Palette::default();
    fix_color(&mut palette.bg, &defaults.bg);
    fix_color(&mut palette.surface, &defaults.surface);
    fix_color(&mut palette.text, &defaults.text);
    fix_color(&mut palette.muted, &defaults.muted);
    fix_color(&mut palette.accent, &defaults.accent);
    fix_color(&mut palette.accent2, &defaults.accent2);
}

fn sanitize_widgets(widgets: &mut Vec<WidgetInstance>) {
    widgets.retain(|w| is_id(&w.kind));
    widgets.truncate(MAX_WIDGETS);
    let mut used = HashSet::new();
    for widget in widgets {
        widget.id = unique_id(&mut used, &widget.id, &widget.kind);
        widget.monitor = widget.monitor.min(MAX_MONITOR);
        clamp(&mut widget.x, 0.0..=1.0, 0.0);
        clamp(&mut widget.y, 0.0..=1.0, 0.0);
        widget.w = widget_size(widget.w, 240.0);
        widget.h = widget_size(widget.h, 140.0);
        let config_bytes = serde_json::to_vec(&widget.config).map_or(usize::MAX, |json| json.len());
        if config_bytes > MAX_WIDGET_CONFIG_BYTES {
            widget.config.clear();
        }
    }
}

/// A missing size arrives as 0 and gets the default, not the smallest size.
fn widget_size(size: f32, default: f32) -> f32 {
    if size > 0.0 {
        size.clamp(*WIDGET_SIZE.start(), *WIDGET_SIZE.end())
    } else {
        default
    }
}

/// Rules with a cleared time or look stay in the list, so the user can finish them. They do not
/// run, see [`crate::schedule::active_rule`].
fn sanitize_auto_look(auto: &mut AutoLook) {
    // Dropping the invalid days of a rule must not turn it into an every day rule.
    auto.rules.retain(|rule| rule.days.is_empty() || rule.days.iter().any(is_weekday));
    auto.rules.truncate(MAX_RULES);
    let mut used = HashSet::new();
    for rule in &mut auto.rules {
        rule.id = unique_id(&mut used, &rule.id, "rule");
        if !is_look_id(&rule.look_id) {
            rule.look_id.clear();
        }
        fix_time(&mut rule.from, "");
        fix_time(&mut rule.to, "");
        rule.days.retain(is_weekday);
        rule.days.sort_unstable();
        rule.days.dedup();
    }
}

fn is_weekday(day: &u8) -> bool {
    (1..=7).contains(day)
}

fn sanitize_performance(performance: &mut Performance) {
    performance.wallpaper_fps = performance.wallpaper_fps.clamp(10, 120);
    clamp(&mut performance.render_scale, 0.25..=1.0, Performance::default().render_scale);
}

fn sanitize_dock(dock: &mut DockSettings) {
    sanitize_pinned(&mut dock.pinned);
    dock.monitors.retain(|monitor| *monitor <= MAX_MONITOR);
    dock.monitors.sort_unstable();
    dock.monitors.dedup();
    if dock.monitors.is_empty() {
        dock.monitors = DockSettings::default().monitors;
    }
}

fn sanitize_pinned(pinned: &mut Vec<PinnedApp>) {
    pinned.retain(|app| is_launch_target(&app.target) || workspaces::id_of(&app.target).is_some());
    pinned.truncate(MAX_PINNED);
    let mut used = HashSet::new();
    for app in pinned {
        app.id = unique_id(&mut used, &app.id, "app");
        clean_text(&mut app.name, MAX_NAME);
    }
}

fn sanitize_clipboard(clipboard: &mut ClipboardSettings) {
    clipboard.max_entries = clipboard.max_entries.clamp(10, 2000);
    clipboard.retention_days = clipboard.retention_days.min(3650);
    clean_list(&mut clipboard.excluded_apps, MAX_LIST, MAX_FILE_NAME);
}

/// Phase lengths in minutes. The focus timer relies on them being at least 1.
pub(crate) fn sanitize_focus(focus: &mut FocusSettings) {
    focus.work_min = focus.work_min.clamp(1, 240);
    focus.break_min = focus.break_min.clamp(1, 120);
    focus.long_break_min = focus.long_break_min.clamp(1, 120);
    focus.rounds = focus.rounds.clamp(1, 12);
    focus.sprint_min = focus.sprint_min.clamp(1, 120);
    focus.sprint_break_min = focus.sprint_break_min.clamp(1, 60);
    focus.deep_min = focus.deep_min.clamp(1, 480);
}

fn sanitize_guard(guard: &mut GuardSettings) {
    clean_list(&mut guard.keywords, MAX_LIST, MAX_NAME);
    clean_list(&mut guard.processes, MAX_LIST, MAX_FILE_NAME);
    guard.grace_sec = guard.grace_sec.clamp(3, 120);
}

fn sanitize_night_light(night: &mut NightLightSettings) {
    let defaults = NightLightSettings::default();
    night.temperature = night.temperature.clamp(1900, 6500);
    fix_time(&mut night.from, &defaults.from);
    fix_time(&mut night.to, &defaults.to);
}

fn sanitize_weather(weather: &mut WeatherSettings) {
    clean_text(&mut weather.label, MAX_NAME);
    let coordinate = |value: f64, limit: f64| if value.is_nan() { 0.0 } else { value.clamp(-limit, limit) };
    weather.lat = coordinate(weather.lat, 90.0);
    weather.lon = coordinate(weather.lon, 180.0);
}

/// These pages get their own window inside the app, so only `https` is accepted.
fn sanitize_messages(messages: &mut Vec<MessageService>) {
    messages.retain(|service| is_https_url(&service.url));
    messages.truncate(MAX_SERVICES);
    let mut used = HashSet::new();
    for service in messages {
        service.id = unique_id(&mut used, &service.id, "service");
        clean_text(&mut service.name, MAX_NAME);
    }
}

/// Keeps exactly the known actions. An empty accelerator switches one off.
fn sanitize_hotkeys(settings: &mut Settings) {
    settings.hotkeys = HOTKEY_ACTIONS
        .iter()
        .map(|&(action, default)| {
            let keys = settings
                .hotkeys
                .get(action)
                .map(|keys| keys.trim())
                .filter(|keys| keys.is_empty() || is_accelerator(keys));
            (action.to_owned(), keys.unwrap_or(default).to_owned())
        })
        .collect();
}

/// A combination with Ctrl, Alt or Super, or one of the keys F1 to F24. Anything else would take a
/// key away from all programs. Same rule as `hotkeyProblem` in
/// `ui/src/views/hub/pages/settings/hotkeys.ts`.
pub fn is_accelerator(keys: &str) -> bool {
    let is_modifier = |part: &str| ["Ctrl", "Alt", "Super"].iter().any(|name| part.eq_ignore_ascii_case(name));
    let fits = keys.len() <= MAX_HOTKEY && keys.bytes().all(|b| b.is_ascii_graphic());
    fits && (keys.split('+').any(is_modifier) || (1..=24).any(|number| keys == format!("F{number}")))
}

/// A tag such as `de-DE`, or empty for the languages of Windows.
fn sanitize_language(tag: &mut String) {
    *tag = tag.trim().to_owned();
    if tag.len() > MAX_LANGUAGE || !tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        tag.clear();
    }
}

/// `.exe` and `.lnk` files with a full path, or an entry of the Windows apps folder.
pub(crate) fn is_launch_target(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    match lower.strip_prefix(r"shell:appsfolder\") {
        Some(app) => !app.is_empty() && target.len() <= MAX_PATH && !target.chars().any(char::is_control),
        None => is_absolute_path(target) && (lower.ends_with(".exe") || lower.ends_with(".lnk")),
    }
}

/// `[A-Za-z0-9_-]{1,64}`, used for everything that has an id.
pub fn is_id(text: &str) -> bool {
    (1..=MAX_ID).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// `[a-z0-9-]{1,48}`, look ids are file names as well.
pub(crate) fn is_look_id(text: &str) -> bool {
    (1..=48).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Exactly `#rrggbb`.
pub fn is_hex_color(text: &str) -> bool {
    text.strip_prefix('#')
        .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// `C:\...` or `\\server\...`. Relative paths would depend on the folder the app was started in.
/// On Unix `/...` counts as well, so that development builds work there.
pub fn is_absolute_path(path: &str) -> bool {
    let drive = matches!(path.as_bytes(), [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic());
    let absolute = drive || path.starts_with(r"\\") || (cfg!(unix) && path.starts_with('/'));
    absolute && path.len() <= MAX_PATH && !path.chars().any(char::is_control)
}

/// An `http` or `https` address with a host.
pub fn is_web_url(url: &str) -> bool {
    split_url(url).is_some_and(|(scheme, host)| matches!(scheme.as_str(), "http" | "https") && is_host(host))
}

pub fn is_https_url(url: &str) -> bool {
    is_web_url(url) && split_url(url).is_some_and(|(scheme, _)| scheme == "https")
}

/// Splits an address into its lowercase scheme and the host with port. Refuses backslashes,
/// spaces and `user@host`, because they are used to disguise where an address leads.
pub(crate) fn split_url(url: &str) -> Option<(String, &str)> {
    if url.len() > MAX_URL || url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\') {
        return None;
    }
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    (!authority.contains('@')).then(|| (scheme.to_ascii_lowercase(), authority))
}

pub(crate) fn is_host(authority: &str) -> bool {
    if let Some(rest) = authority.strip_prefix('[') {
        return rest
            .split_once(']')
            .is_some_and(|(ip, port)| ip.parse::<std::net::Ipv6Addr>().is_ok() && is_port(port));
    }
    let (host, port) = authority.find(':').map_or((authority, ""), |at| authority.split_at(at));
    let name = host.strip_suffix('.').unwrap_or(host);
    let label = |label: &str| !label.is_empty() && label.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_');
    name.split('.').all(label) && is_port(port)
}

/// Empty or `:` with a port number.
fn is_port(text: &str) -> bool {
    text.is_empty()
        || text
            .strip_prefix(':')
            .is_some_and(|port| port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok())
}

/// Removes characters that are invisible or reverse the reading direction and cuts long texts.
pub(crate) fn clean_text(text: &mut String, max_chars: usize) {
    let hidden = |c: char| c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    *text = text.chars().filter(|&c| !hidden(c)).take(max_chars).collect();
}

/// Cleans a list of names, where empty and repeated entries make no sense.
fn clean_list(list: &mut Vec<String>, max_items: usize, max_chars: usize) {
    let mut seen = HashSet::new();
    list.retain_mut(|entry| {
        clean_text(entry, max_chars);
        *entry = entry.trim().to_owned();
        !entry.is_empty() && seen.insert(entry.to_lowercase())
    });
    list.truncate(max_items);
}

fn clamp(value: &mut f32, range: RangeInclusive<f32>, default: f32) {
    *value = if value.is_nan() {
        default
    } else {
        value.clamp(*range.start(), *range.end())
    };
}

fn fix_color(color: &mut String, default: &str) {
    if is_hex_color(color) {
        color.make_ascii_lowercase();
    } else {
        *color = default.to_owned();
    }
}

fn fix_time(time: &mut String, default: &str) {
    *time = parse_hhmm(time).map_or_else(|| default.to_owned(), format_hhmm);
}

fn keep_id(id: &mut String, default: &str) {
    if !is_id(id) {
        *id = default.to_owned();
    }
}

fn clear_relative_path(path: &mut String) {
    if !is_absolute_path(path) {
        path.clear();
    }
}

/// Returns `id`, or `fallback` when it is invalid, with a number added when it is already taken.
pub(crate) fn unique_id(used: &mut HashSet<String>, id: &str, fallback: &str) -> String {
    let base = if is_id(id) { id } else { fallback };
    let mut candidate = base.to_owned();
    let mut number = 2;
    while !used.insert(candidate.clone()) {
        // Leaves room for the number, so the result is still a valid id.
        candidate = format!("{}-{number}", &base[..base.len().min(MAX_ID - 8)]);
        number += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_are_cleaned() {
        let crosshair = |id: &str, code: &str| Crosshair {
            id: id.into(),
            name: "Punkt\n".into(),
            code: code.into(),
        };
        let mut settings = Settings {
            games: GamesSettings {
                extra: vec![" Game.EXE ".into(), "game".into(), r"C:\x.exe".into(), String::new()],
                break_min: 9999,
                dpi: 1,
                sens: f64::NAN,
                sens_game: "../x".into(),
                crosshairs: vec![
                    crosshair("a", "0;P;c;5;h;0;0t;1"),
                    crosshair("a", "0;s;1;P;u;FF00FFFF;o;0.5"),
                    crosshair("b", "<script>"),
                    crosshair("c", ""),
                ],
                ..GamesSettings::default()
            },
            ..Settings::default()
        };
        sanitize_settings(&mut settings);
        let games = &settings.games;
        assert_eq!(games.extra, ["game.exe"]);
        assert_eq!(
            (games.break_min, games.dpi, games.sens, games.sens_game.as_str()),
            (600, 50, 0.4, "valorant")
        );
        let ids: Vec<_> = games.crosshairs.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect();
        assert_eq!(ids, [("a", "Punkt"), ("a-2", "Punkt")]);
        let once = settings.clone();
        sanitize_settings(&mut settings);
        assert_eq!(settings, once);
    }
    use serde_json::json;

    fn sanitized(change: impl FnOnce(&mut Settings)) -> Settings {
        let mut settings = Settings::default();
        change(&mut settings);
        sanitize_settings(&mut settings);
        let mut again = settings.clone();
        sanitize_settings(&mut again);
        assert_eq!(settings, again, "a second run changes nothing");
        settings
    }

    fn widget(id: &str, kind: &str) -> WidgetInstance {
        WidgetInstance {
            id: id.into(),
            kind: kind.into(),
            w: 200.0,
            h: 100.0,
            ..Default::default()
        }
    }

    #[test]
    fn defaults_are_already_clean() {
        assert_eq!(sanitized(|_| {}), Settings::default());
    }

    #[test]
    fn numbers_are_clamped() {
        let s = sanitized(|s| {
            s.appearance.wallpaper.speed = 99.0;
            s.appearance.wallpaper.dim = -1.0;
            s.appearance.wallpaper.blur = f32::INFINITY;
            s.appearance.surface.radius = 41.0;
            s.appearance.surface.opacity = f32::NEG_INFINITY;
            s.appearance.effects.intensity = 1.1;
            s.appearance.effects.wind = -7.0;
            s.appearance.companion.size = 0.0;
            s.appearance.cursor.size = 1;
            s.appearance.dock.icon_size = 5000;
            s.performance.wallpaper_fps = 0;
            s.performance.render_scale = 4.0;
            s.clipboard.max_entries = u32::MAX;
            s.clipboard.retention_days = u32::MAX;
            s.guard.grace_sec = 0;
            s.night_light.temperature = 100;
            s.recorder.fps = 0;
            s.weather.lat = 1000.0;
            s.weather.lon = f64::NEG_INFINITY;
        });
        let a = &s.appearance;
        assert_eq!((a.wallpaper.speed, a.wallpaper.dim, a.wallpaper.blur), (3.0, 0.0, 60.0));
        assert_eq!((a.surface.radius, a.surface.opacity), (40.0, 0.0));
        assert_eq!((a.effects.intensity, a.effects.wind), (1.0, -1.0));
        assert_eq!((a.companion.size, a.cursor.size, a.dock.icon_size), (0.5, 24, 80));
        assert_eq!((s.performance.wallpaper_fps, s.performance.render_scale), (10, 1.0));
        assert_eq!((s.clipboard.max_entries, s.clipboard.retention_days), (2000, 3650));
        assert_eq!((s.guard.grace_sec, s.night_light.temperature, s.recorder.fps), (3, 1900, 10));
        assert_eq!((s.weather.lat, s.weather.lon), (90.0, -180.0));
    }

    #[test]
    fn nan_becomes_the_default() {
        let s = sanitized(|s| {
            s.appearance.wallpaper.speed = f32::NAN;
            s.appearance.surface.opacity = f32::NAN;
            s.appearance.companion.size = f32::NAN;
            s.performance.render_scale = f32::NAN;
            s.weather.lat = f64::NAN;
        });
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn focus_lengths_never_reach_zero() {
        let zero = FocusSettings {
            work_min: 0,
            break_min: 0,
            long_break_min: 0,
            rounds: 0,
            sprint_min: 0,
            sprint_break_min: 0,
            deep_min: 0,
            sound: false,
        };
        let f = sanitized(|s| s.focus = zero).focus;
        let lengths = [
            f.work_min,
            f.break_min,
            f.long_break_min,
            f.rounds,
            f.sprint_min,
            f.sprint_break_min,
            f.deep_min,
        ];
        assert_eq!(lengths, [1; 7]);
        assert_eq!(sanitized(|s| s.focus.deep_min = u32::MAX).focus.deep_min, 480);
    }

    #[test]
    fn colours_are_checked_and_lowercased() {
        let s = sanitized(|s| {
            s.appearance.palette.accent = "#AABBCC".into();
            s.appearance.palette.bg = "red".into();
            s.appearance.palette.text = "#12345".into();
            s.appearance.palette.muted = "#12345g".into();
            s.appearance.palette.accent2 = "#1234567".into();
            s.appearance.cursor.color = "#ééé".into();
        });
        let palette = Palette {
            accent: "#aabbcc".into(),
            ..Default::default()
        };
        assert_eq!(s.appearance.palette, palette);
        assert_eq!(s.appearance.cursor.color, Cursor::default().color);
    }

    #[test]
    fn missing_modules_and_hotkeys_come_back() {
        let s = sanitized(|s| {
            s.modules.clear();
            s.modules.insert(ModuleId::Dock, false);
            s.hotkeys.clear();
            s.hotkeys.insert("focus".into(), " Ctrl+Alt+P ".into());
            s.hotkeys.insert("mixer".into(), String::new());
            s.hotkeys.insert("shelf".into(), "Ctrl+Ö\n".into());
            s.hotkeys.insert("quick".into(), "C".into());
            s.hotkeys.insert("formatDisk".into(), "Ctrl+F".into());
        });
        assert_eq!(s.modules.len(), Settings::default().modules.len());
        assert!(!s.modules[&ModuleId::Dock]);
        assert!(!s.modules[&ModuleId::Guard], "a missing module gets its default, not `true`");
        assert_eq!(s.hotkeys.len(), HOTKEY_ACTIONS.len());
        assert_eq!(s.hotkeys["focus"], "Ctrl+Alt+P");
        assert_eq!(s.hotkeys["mixer"], "", "empty switches a hotkey off");
        assert_eq!(s.hotkeys["shelf"], "Ctrl+Alt+S");
        assert_eq!(s.hotkeys["quick"], "Ctrl+Alt+C", "a letter alone belongs to the other programs");
    }

    #[test]
    fn hotkeys_need_a_modifier_or_a_function_key() {
        for keys in ["Ctrl+Alt+G", "alt+X", "Super+Shift+Space", "Shift+Ctrl+1", "F1", "F24"] {
            assert!(is_accelerator(keys), "{keys}");
        }
        let long = format!("Ctrl+{}", "A".repeat(MAX_HOTKEY));
        for keys in [
            "", "A", "Space", "Shift+A", "Shift+F5", "F0", "F25", "F+5", "f5 ", "Ctrl + A", "Ctrl+Ä", &long,
        ] {
            assert!(!is_accelerator(keys), "{keys}");
        }
    }

    #[test]
    fn language_and_time_of_reminders_are_checked() {
        let language = |tag: &str| sanitized(|s| s.screen_text.language = tag.into()).screen_text.language;
        assert_eq!(language(" de-DE "), "de-DE");
        assert_eq!(language("zh-Hant-TW"), "zh-Hant-TW");
        for bad in ["de_DE", "../de", "de DE", "dé", &"a".repeat(MAX_LANGUAGE + 1)] {
            assert_eq!(language(bad), "", "{bad}");
        }
        assert_eq!(sanitized(|s| s.calendar.remind_min = 0).calendar.remind_min, 0, "0 reminds of none");
        assert_eq!(sanitized(|s| s.calendar.remind_min = 999).calendar.remind_min, 120);
    }

    #[test]
    fn widget_ids_are_unique_and_the_number_is_limited() {
        let s = sanitized(|s| s.appearance.widgets = (0..200).map(|_| widget("clock", "clock")).collect());
        let widgets = &s.appearance.widgets;
        assert_eq!(widgets.len(), MAX_WIDGETS);
        assert_eq!((widgets[0].id.as_str(), widgets[1].id.as_str()), ("clock", "clock-2"));
        assert_eq!(widgets.iter().map(|w| &w.id).collect::<HashSet<_>>().len(), MAX_WIDGETS);
    }

    #[test]
    fn long_repeated_ids_stay_valid() {
        let long = "a".repeat(MAX_ID);
        let s = sanitized(|s| s.appearance.widgets = (0..20).map(|_| widget(&long, "clock")).collect());
        assert!(s.appearance.widgets.iter().all(|w| is_id(&w.id)));
    }

    #[test]
    fn a_renamed_widget_does_not_collide_with_a_later_one() {
        let s = sanitized(|s| s.appearance.widgets = vec![widget("a", "note"), widget("a", "note"), widget("a-2", "note")]);
        let ids: Vec<_> = s.appearance.widgets.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(ids, ["a", "a-2", "a-2-2"]);
    }

    #[test]
    fn broken_widgets_are_repaired_or_dropped() {
        let s = sanitized(|s| {
            let mut far = widget("../x", "clock");
            (far.x, far.y, far.w, far.h, far.monitor) = (7.0, f32::NAN, 0.0, 1e9, 99);
            far.config.insert("junk".into(), json!("x".repeat(MAX_WIDGET_CONFIG_BYTES)));
            s.appearance.widgets = vec![far, widget("b", ""), widget("c", "<script>")];
        });
        assert_eq!(s.appearance.widgets.len(), 1, "widgets without a valid kind are gone");
        let w = &s.appearance.widgets[0];
        assert_eq!(
            (w.id.as_str(), w.x, w.y, w.w, w.h, w.monitor),
            ("clock", 1.0, 0.0, 240.0, 4000.0, 15)
        );
        assert!(w.config.is_empty());
    }

    #[test]
    fn small_widget_config_is_kept() {
        let s = sanitized(|s| {
            let mut w = widget("w", "worldClock");
            w.config.insert("zone".into(), json!("Europe/Berlin"));
            s.appearance.widgets = vec![w];
        });
        assert_eq!(s.appearance.widgets[0].config["zone"], "Europe/Berlin");
    }

    #[test]
    fn times_are_normalised() {
        let s = sanitized(|s| {
            s.night_light.from = "9:05".into();
            s.night_light.to = "25:00".into();
        });
        assert_eq!((s.night_light.from.as_str(), s.night_light.to.as_str()), ("09:05", "07:00"));
    }

    #[test]
    fn rules_are_cleaned() {
        let rule = |look: &str, from: &str, days: &[u8]| AutoLookRule {
            id: "r".into(),
            look_id: look.into(),
            from: from.into(),
            to: "8:00".into(),
            days: days.to_vec(),
        };
        let s = sanitized(|s| {
            s.auto_look.rules = vec![
                rule("a", "7:00", &[7, 1, 9, 1, 0]),
                rule("../b", "x", &[]),
                rule("c", "7:00", &[0, 8]),
            ]
        });
        let rules = &s.auto_look.rules;
        assert_eq!(rules.len(), 2, "a rule with only invalid days must not run every day");
        assert_eq!(
            (rules[0].from.as_str(), rules[0].to.as_str(), rules[0].days.as_slice()),
            ("07:00", "08:00", &[1, 7][..])
        );
        assert_eq!(
            (rules[1].id.as_str(), rules[1].look_id.as_str(), rules[1].from.as_str()),
            ("r-2", "", "")
        );
    }

    #[test]
    fn only_https_message_services_survive() {
        let service = |id: &str, url: &str| MessageService {
            id: id.into(),
            name: format!("{id}\u{202e}\n"),
            url: url.into(),
            enabled: true,
        };
        let s = sanitized(|s| {
            s.messages = vec![
                service("a", "https://chat.example.org/app"),
                service("b", "http://chat.example.org"),
                service("c", "javascript:alert(1)"),
                service("d", "file:///C:/Windows"),
                service("e", "https://web.whatsapp.com@evil.example/"),
                service("a", "HTTPS://example.com:8443/?x=1#y"),
            ];
        });
        let kept: Vec<_> = s.messages.iter().map(|m| (m.id.as_str(), m.name.as_str())).collect();
        assert_eq!(kept, [("a", "a"), ("a-2", "a")]);
    }

    #[test]
    fn web_addresses() {
        for url in [
            "http://example.com",
            "https://example.com./",
            "https://sub.example.com:443/a?b=c#d",
            "https://user.example/@name",
            "http://192.168.0.1/",
            "http://localhost:3000",
            "https://[2001:db8::1]:8080/",
            "https://münchen.example/",
        ] {
            assert!(is_web_url(url), "{url}");
        }
        for url in [
            "",
            "example.com",
            "https://",
            "https:///path",
            "https://a..b/",
            "https://example.com:99999",
            "https://example.com:+80",
            "https://exa mple.com",
            "https://example.com/\n",
            r"https://good.example\@evil.example",
            "https://user:pass@example.com",
            "https://[nonsense]/",
            "ftp://example.com",
            "https://<b>.example/",
        ] {
            assert!(!is_web_url(url), "{url}");
        }
        assert!(!is_web_url(&format!("https://example.com/{}", "a".repeat(MAX_URL))));
        assert!(!is_https_url("http://example.com"));
    }

    #[test]
    fn lists_are_trimmed_deduplicated_and_cut() {
        let s = sanitized(|s| {
            s.guard.keywords = vec!["  Reddit ".into(), "reddit".into(), " ".into(), "x".repeat(500), "9GAG".into()];
            s.clipboard.excluded_apps = (0..1000).map(|i| format!("app{i}.exe")).collect();
        });
        assert_eq!(s.guard.keywords, ["Reddit".to_owned(), "x".repeat(MAX_NAME), "9GAG".to_owned()]);
        assert_eq!(s.clipboard.excluded_apps.len(), MAX_LIST);
    }

    #[test]
    fn free_text_keeps_its_spaces_and_is_cut_between_characters() {
        let s = sanitized(|s| {
            s.appearance.companion.name = "Sir ".into();
            s.weather.label = "ü".repeat(300);
        });
        assert_eq!(s.appearance.companion.name, "Sir ");
        assert_eq!(s.weather.label.chars().count(), MAX_NAME);
    }

    #[test]
    fn pinned_apps_need_a_target_that_can_be_started() {
        let pin = |target: &str| PinnedApp {
            id: "x".into(),
            name: "X".into(),
            target: target.into(),
        };
        let good = [
            r"C:\Program Files\App\app.EXE",
            r"\\server\share\tool.exe",
            r"C:\Start\App.lnk",
            r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
            "workspace:00ff00ff00ff00ff",
        ];
        let bad = [
            "",
            "app.exe",
            r"C:\a.bat",
            r"C:\a.exe /silent",
            r"shell:AppsFolder\",
            "https://example.com/a.exe",
            "C:\\a\n.exe",
            "workspace:",
            r"workspace:..\x",
        ];
        let s = sanitized(|s| s.dock.pinned = good.iter().chain(&bad).map(|t| pin(t)).collect());
        let targets: Vec<_> = s.dock.pinned.iter().map(|p| p.target.as_str()).collect();
        assert_eq!(targets, good);
        assert_eq!(s.dock.pinned[3].id, "x-4");
    }

    #[test]
    fn relative_paths_and_foreign_ids_are_cleared() {
        let s = sanitized(|s| {
            s.appearance.wallpaper.path = r"..\..\secret.png".into();
            s.appearance.wallpaper.scene = "aurora'); drop".into();
            s.appearance.companion.skin = String::new();
            s.recorder.folder = "Videos".into();
            s.screenshot.folder = r"..\Pictures".into();
            s.active_look = Some("../../evil".into());
        });
        assert_eq!(s, Settings::default());
        let kept = sanitized(|s| s.recorder.folder = r"D:\Videos".into());
        assert_eq!(kept.recorder.folder, r"D:\Videos");
        let kept = sanitized(|s| s.screenshot.folder = r"D:\Bilder".into());
        assert_eq!(kept.screenshot.folder, r"D:\Bilder");
    }

    #[test]
    fn a_dock_is_always_on_some_monitor() {
        let monitors = |list: &[u32]| sanitized(|s| s.dock.monitors = list.to_vec()).dock.monitors;
        assert_eq!(monitors(&[99, 2, 2, 0]), [0, 2]);
        assert_eq!(monitors(&[]), [0]);
        assert_eq!(monitors(&[99]), [0]);
        assert_eq!(monitors(&[3, 1]), [1, 3]);
    }

    #[test]
    fn the_second_animal_is_cleaned_like_the_first() {
        let second = sanitized(|s| {
            let second = &mut s.companion.second;
            second.monitor = 99;
            second.look.size = 9.0;
            second.look.skin = String::new();
            second.look.name = format!("Mia\n{}", "a".repeat(100));
        })
        .companion
        .second;
        assert_eq!((second.monitor, second.look.size, second.look.skin.as_str()), (15, 2.5, "ginger"));
        assert_eq!(second.look.name.chars().count(), 40);
        assert!(second.look.name.starts_with("Miaaa"));
        assert_eq!(sanitized(|s| s.companion.second.look.size = f32::NAN), Settings::default());
    }

    #[test]
    fn profiles_of_games_are_cleaned() {
        let volume = |program: &str, volume| GameVolume {
            program: program.into(),
            volume,
        };
        let profile = |game: &str, look: &str, volumes: Vec<GameVolume>| GameProfile {
            game: game.into(),
            look_id: look.into(),
            volumes,
            ..GameProfile::default()
        };
        let games = sanitized(|s| {
            s.games.extra = vec!["my game".into()];
            s.games.profiles = vec![
                profile(
                    " VALORANT ",
                    "nordlicht",
                    vec![
                        volume(" Discord", 30),
                        volume("discord.exe", 90),
                        volume("System", 500),
                        volume("valorant-win64-shipping", 10),
                        volume("My Game.exe", 10),
                        volume("MSEdgeWebView2.exe", 10),
                        volume(r"C:\x.exe", 10),
                        volume(" ", 10),
                    ],
                ),
                profile("valorant", "forest", vec![]),
                profile("any", "../evil", vec![]),
                profile("", "forest", vec![]),
                profile("a/b.exe", "forest", vec![]),
                profile(&"x".repeat(MAX_FILE_NAME + 1), "forest", vec![]),
                profile("gone.exe", "", (0..40).map(|at| volume(&format!("app{at}"), at)).collect()),
            ];
        })
        .games;
        let kept: Vec<_> = games.profiles.iter().map(|p| (p.game.as_str(), p.look_id.as_str())).collect();
        assert_eq!(kept, [("valorant", "nordlicht"), ("any", ""), ("gone.exe", "")]);
        let volumes: Vec<_> = games.profiles[0].volumes.iter().map(|v| (v.program.as_str(), v.volume)).collect();
        assert_eq!(
            volumes,
            [("discord.exe", 30), ("system", 100)],
            "a game is never made louder or quieter"
        );
        assert_eq!(games.profiles[2].volumes.len(), MAX_VOLUMES);
        let many = sanitized(|s| s.games.profiles = (0..90).map(|at| profile(&format!("g{at}"), "", vec![])).collect());
        assert_eq!(many.games.profiles.len(), MAX_PROFILES);
    }

    #[test]
    fn the_view_beside_a_game_always_shows_something() {
        use BesideTile::*;
        let beside = |monitor, tiles: &[BesideTile]| {
            sanitized(|s| (s.games.beside.monitor, s.games.beside.tiles) = (monitor, tiles.to_vec()))
                .games
                .beside
        };
        assert_eq!(beside(99, &[Music, Clock, Music]).tiles, [Music, Clock]);
        assert_eq!(
            beside(99, &[]),
            BesideSettings {
                monitor: 15,
                ..BesideSettings::default()
            }
        );
    }

    #[test]
    fn a_valid_active_look_is_kept() {
        assert_eq!(
            sanitized(|s| s.active_look = Some("nordlicht".into())).active_look.as_deref(),
            Some("nordlicht")
        );
    }
}
