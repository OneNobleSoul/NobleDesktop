//! Shared data model. Every type here is mirrored in `ui/src/lib/types.ts`.
//! JSON uses camelCase. Unknown fields are ignored, missing fields fall back to defaults,
//! so older and newer files stay readable.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SETTINGS_VERSION: u32 = 1;

macro_rules! str_enum {
    ($(#[$m:meta])* $name:ident { $($(#[$vm:meta])* $var:ident),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Default)]
        #[serde(rename_all = "camelCase")]
        pub enum $name { $($(#[$vm])* $var),+ }
    };
}

str_enum!(Language {
    #[default]
    Auto,
    De,
    En
});
str_enum!(Scheme {
    #[default]
    Dark,
    Light
});
str_enum!(WallpaperKind {
    #[default]
    Scene,
    Image,
    Video,
    Color
});
str_enum!(Fit {
    #[default]
    Cover,
    Contain,
    Stretch,
    Center
});
str_enum!(
    /// Surface materials for widgets, dock and flyouts.
    Material {
        #[default]
        ClearGlass,
        FrostedGlass,
        SmokedGlass,
        TintedGlass,
        LiquidGlass,
        PrismGlass,
        Paper,
        BrushedMetal,
        Chrome,
        Gold,
        Carbon,
        Flat
    }
);
str_enum!(FontFamily {
    #[default]
    Sans,
    Rounded,
    Serif,
    Mono,
    Pixel
});
str_enum!(EffectKind {
    #[default]
    None,
    Rain,
    Snow,
    Fog,
    Fireflies,
    Sakura,
    Leaves,
    Stars,
    Embers,
    Bubbles,
    Confetti,
    Dust,
    Matrix
});
str_enum!(CompanionBehavior {
    #[default]
    Roam,
    FollowMouse,
    Sleep
});
str_enum!(HeadWear {
    #[default]
    None,
    Party,
    Santa,
    Witch,
    Crown,
    TopHat,
    Beanie,
    Flower,
    Headset,
    Beret,
    Propeller,
    Pirate,
    Graduate
});
str_enum!(FaceWear {
    #[default]
    None,
    Glasses,
    Sunglasses,
    Hearts,
    Monocle
});
str_enum!(NeckWear {
    #[default]
    None,
    Collar,
    Bow,
    Scarf,
    Bandana,
    Medal
});
str_enum!(CompanionBed {
    None,
    #[default]
    Cushion,
    Basket,
    Box
});
str_enum!(
    /// What is thrown for the animal.
    CompanionToy {
        #[default]
        Yarn,
        Tennis,
        Mouse
    }
);
str_enum!(CursorShape {
    #[default]
    System,
    Arrow,
    Heart,
    Star,
    Paw,
    Dot,
    Crosshair,
    Pixel,
    Blade
});
str_enum!(
    /// Which monitors have a dock.
    DockScreens {
        #[default]
        Main,
        All,
        Chosen
    }
);
str_enum!(DockEdge {
    #[default]
    Bottom,
    Left,
    Right,
    Top
});
str_enum!(FocusMode {
    #[default]
    Pomodoro,
    Sprint,
    Deep
});
str_enum!(GuardAction {
    #[default]
    Nudge,
    CloseTab,
    Minimize
});
str_enum!(NightMode {
    #[default]
    Manual,
    Schedule,
    Sun
});
str_enum!(TempUnit {
    #[default]
    Celsius,
    Fahrenheit
});
str_enum!(
    /// Parts of an [`Appearance`] that can be kept when another look is applied.
    AppearancePart {
        #[default]
        Wallpaper,
        Palette,
        Material,
        Effects,
        Companion,
        Cursor,
        Dock,
        Widgets
    }
);
str_enum!(
    /// Features that can be switched off completely.
    ModuleId {
        #[default]
        Wallpaper,
        Widgets,
        Dock,
        Effects,
        Companion,
        Cursor,
        Clipboard,
        Shelf,
        Mixer,
        Focus,
        Guard,
        Reminders,
        Messages,
        NightLight,
        Recorder,
        Media,
        /// Bar at the top edge with music, calls, tasks and more.
        Island,
        /// Quick settings.
        Quick,
        /// Search for files in the palette.
        Files,
        /// Mood boards.
        Board,
        /// Song texts from lrclib.net.
        Lyrics,
        /// Notifications of Windows in quick settings and island.
        Notifications,
        /// Downloads with yt-dlp.
        Downloads,
        /// Appointments from calendars the user has added.
        Calendar,
        /// Programs and their windows, started together.
        Workspaces,
        /// Games: playtime, turbo and things for players.
        Games
    }
);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Wallpaper {
    pub kind: WallpaperKind,
    /// Scene id from `ui/src/lib/scenes`.
    pub scene: String,
    /// Absolute path for `image` and `video`.
    pub path: String,
    pub fit: Fit,
    /// 0.0..=3.0
    pub speed: f32,
    pub seed: u32,
    /// 0.0..=1.0
    pub dim: f32,
    /// Blur in CSS pixels, 0..=60.
    pub blur: f32,
    /// Scene reacts to the mouse pointer.
    pub parallax: bool,
}
impl Default for Wallpaper {
    fn default() -> Self {
        Self {
            kind: WallpaperKind::Scene,
            scene: "aurora".into(),
            path: String::new(),
            fit: Fit::Cover,
            speed: 1.0,
            seed: 1,
            dim: 0.0,
            blur: 0.0,
            parallax: true,
        }
    }
}

/// Colours as `#rrggbb`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Palette {
    pub scheme: Scheme,
    pub bg: String,
    pub surface: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub accent2: String,
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            scheme: Scheme::Dark,
            bg: "#0b1020".into(),
            surface: "#151c33".into(),
            text: "#eef2ff".into(),
            muted: "#97a3c7".into(),
            accent: "#6ee7c7".into(),
            accent2: "#8b7bff".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SurfaceStyle {
    pub material: Material,
    /// Corner radius in px, 0..=40.
    pub radius: f32,
    /// 0.0..=1.0, how opaque surfaces are.
    pub opacity: f32,
    pub font: FontFamily,
}
impl Default for SurfaceStyle {
    fn default() -> Self {
        Self {
            material: Material::FrostedGlass,
            radius: 20.0,
            opacity: 0.55,
            font: FontFamily::Sans,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Effects {
    pub kind: EffectKind,
    /// 0.0..=1.0
    pub intensity: f32,
    /// -1.0..=1.0, negative blows left.
    pub wind: f32,
    /// Follow the real weather when weather data is available.
    pub follow_weather: bool,
}
impl Default for Effects {
    fn default() -> Self {
        Self {
            kind: EffectKind::None,
            intensity: 0.4,
            wind: 0.1,
            follow_weather: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Companion {
    /// Skin id from `ui/src/lib/companion/skins.ts`.
    pub skin: String,
    pub name: String,
    pub behavior: CompanionBehavior,
    /// 0.5..=2.5
    pub size: f32,
    pub wear: Wear,
    /// Appears under the animal while it sleeps.
    pub bed: CompanionBed,
}
impl Default for Companion {
    fn default() -> Self {
        Self {
            skin: "midnight".into(),
            name: "Noble".into(),
            behavior: CompanionBehavior::Roam,
            size: 1.0,
            wear: Wear::default(),
            bed: CompanionBed::default(),
        }
    }
}

/// What the animal wears. The colour of cloth comes from the palette.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Wear {
    pub head: HeadWear,
    pub face: FaceWear,
    pub neck: NeckWear,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Cursor {
    pub shape: CursorShape,
    pub color: String,
    /// 24..=96 px
    pub size: u32,
}
impl Default for Cursor {
    fn default() -> Self {
        Self {
            shape: CursorShape::System,
            color: "#6ee7c7".into(),
            size: 32,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DockStyle {
    pub edge: DockEdge,
    /// Icon size in px, 28..=80.
    pub icon_size: u32,
    /// Icons grow under the pointer.
    pub magnify: bool,
    pub show_clock: bool,
}
impl Default for DockStyle {
    fn default() -> Self {
        Self {
            edge: DockEdge::Bottom,
            icon_size: 44,
            magnify: true,
            show_clock: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WidgetInstance {
    pub id: String,
    /// Widget type from `ui/src/lib/widgets/registry.ts`, or `guest-<id>` for an installed one.
    pub kind: String,
    /// Index into the monitor list, primary is 0.
    pub monitor: u32,
    /// Top left corner as a fraction of the work area, 0.0..=1.0.
    pub x: f32,
    pub y: f32,
    /// Size in CSS pixels.
    pub w: f32,
    pub h: f32,
    /// Widget specific options.
    pub config: serde_json::Map<String, serde_json::Value>,
}

/// Everything a look controls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Appearance {
    pub wallpaper: Wallpaper,
    pub palette: Palette,
    pub surface: SurfaceStyle,
    pub effects: Effects,
    pub companion: Companion,
    pub cursor: Cursor,
    pub dock: DockStyle,
    pub widgets: Vec<WidgetInstance>,
}

/// Text in both supported languages. A plain string is accepted for custom looks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LocalText {
    Plain(String),
    Localized { de: String, en: String },
}
impl Default for LocalText {
    fn default() -> Self {
        LocalText::Plain(String::new())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Look {
    /// Format marker of exported files, always 1.
    pub format: u32,
    /// `[a-z0-9-]{1,48}`
    pub id: String,
    pub name: LocalText,
    pub description: LocalText,
    pub author: String,
    pub tags: Vec<String>,
    pub appearance: Appearance,
    /// Set by the app, not by files.
    #[serde(skip_deserializing)]
    pub builtin: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AutoLookRule {
    pub id: String,
    pub look_id: String,
    /// `HH:MM`, may wrap over midnight.
    pub from: String,
    pub to: String,
    /// 1 = Monday .. 7 = Sunday. Empty means every day.
    pub days: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AutoLook {
    pub enabled: bool,
    pub rules: Vec<AutoLookRule>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Performance {
    /// 10..=120
    pub wallpaper_fps: u32,
    /// 0.25..=1.0
    pub render_scale: f32,
    pub pause_on_fullscreen: bool,
    pub pause_on_battery: bool,
    pub pause_when_covered: bool,
}
impl Default for Performance {
    fn default() -> Self {
        Self {
            wallpaper_fps: 30,
            render_scale: 0.75,
            pause_on_fullscreen: true,
            pause_on_battery: true,
            pause_when_covered: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct PinnedApp {
    pub id: String,
    pub name: String,
    /// `.exe`, `.lnk`, `shell:AppsFolder\...` or `workspace:<id>`
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DockSettings {
    pub pinned: Vec<PinnedApp>,
    pub hide_taskbar: bool,
    pub autohide: bool,
    /// Maximized windows end at the dock. Otherwise it floats above them. Without meaning while
    /// the dock hides itself.
    pub reserve: bool,
    pub show_running: bool,
    pub screens: DockScreens,
    /// For `Chosen`: places in the list of monitors, 0 is the main one. While none of them is
    /// connected, the main one has the dock.
    pub monitors: Vec<u32>,
    /// Each dock lists only the windows on its own monitor.
    pub own_windows: bool,
}
impl Default for DockSettings {
    fn default() -> Self {
        Self {
            pinned: vec![],
            hide_taskbar: false,
            autohide: false,
            reserve: false,
            show_running: true,
            screens: DockScreens::Main,
            monitors: vec![0],
            own_windows: false,
        }
    }
}

/// Habits of the companion that stay the same with every look.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CompanionSettings {
    /// The monitor it lives on, 0 is the main one. It waits there when this one is not connected.
    pub monitor: u32,
    /// It visits the other monitors, too.
    pub everywhere: bool,
    /// It jumps onto windows. Otherwise it stays on the ground.
    pub climb: bool,
    /// It lives on the desktop, and programs cover it.
    pub behind: bool,
    /// It goes on in turbo and on battery, and beside a fullscreen program on its monitor.
    pub awake: bool,
    /// It puts on a hat on a few days of the year, unless it wears one already.
    pub seasonal: bool,
    /// Focus, water and habits are counted and bring new things to wear and to play with.
    pub rewards: bool,
    pub toy: CompanionToy,
    pub second: SecondCompanion,
}
impl Default for CompanionSettings {
    fn default() -> Self {
        Self {
            monitor: 0,
            everywhere: false,
            climb: true,
            behind: false,
            awake: false,
            seasonal: true,
            rewards: true,
            toy: CompanionToy::Yarn,
            second: SecondCompanion::default(),
        }
    }
}

/// A second animal. It belongs to the user and stays the same with every look.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SecondCompanion {
    pub enabled: bool,
    /// It has a monitor of its own. Otherwise it is always with the first one.
    pub apart: bool,
    /// Only with `apart`. While that one is not connected it is with the first animal.
    pub monitor: u32,
    pub look: Companion,
}
impl Default for SecondCompanion {
    fn default() -> Self {
        Self {
            enabled: false,
            apart: false,
            monitor: 1,
            look: Companion {
                skin: "ginger".into(),
                name: "Mia".into(),
                size: 0.8,
                ..Companion::default()
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DesktopSettings {
    /// Hides the icons of Windows. The files stay where they are.
    pub hide_icons: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ClipboardSettings {
    /// 10..=2000, pinned entries do not count.
    pub max_entries: u32,
    /// 0 keeps entries until the limit is reached.
    pub retention_days: u32,
    /// Process names such as `keepassxc.exe`.
    pub excluded_apps: Vec<String>,
    pub skip_secrets: bool,
    pub capture_images: bool,
}
impl Default for ClipboardSettings {
    fn default() -> Self {
        Self {
            max_entries: 500,
            retention_days: 30,
            excluded_apps: [
                "keepass.exe",
                "keepassxc.exe",
                "1password.exe",
                "bitwarden.exe",
                "protonpass.exe",
                "enpass.exe",
            ]
            .map(String::from)
            .to_vec(),
            skip_secrets: true,
            capture_images: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FocusSettings {
    pub work_min: u32,
    pub break_min: u32,
    pub long_break_min: u32,
    /// Work phases before a long break.
    pub rounds: u32,
    pub sprint_min: u32,
    pub sprint_break_min: u32,
    pub deep_min: u32,
    pub sound: bool,
}
impl Default for FocusSettings {
    fn default() -> Self {
        Self {
            work_min: 25,
            break_min: 5,
            long_break_min: 15,
            rounds: 4,
            sprint_min: 10,
            sprint_break_min: 3,
            deep_min: 90,
            sound: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GuardSettings {
    /// Case insensitive, matched against window titles.
    pub keywords: Vec<String>,
    pub processes: Vec<String>,
    pub action: GuardAction,
    /// 3..=120
    pub grace_sec: u32,
    pub only_during_focus: bool,
}
impl Default for GuardSettings {
    fn default() -> Self {
        Self {
            keywords: ["YouTube", "Instagram", "TikTok", "Facebook", "Reddit", "Netflix", "Twitch"]
                .map(String::from)
                .to_vec(),
            processes: vec![],
            action: GuardAction::Nudge,
            grace_sec: 10,
            only_during_focus: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BlockerSettings {
    /// Domains the user wants to block. Active only after `blocker_apply`.
    pub domains: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NightLightSettings {
    pub enabled: bool,
    pub mode: NightMode,
    /// Kelvin, 1900..=6500.
    pub temperature: u32,
    pub from: String,
    pub to: String,
}
impl Default for NightLightSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: NightMode::Schedule,
            temperature: 3800,
            from: "21:00".into(),
            to: "07:00".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TurboSettings {
    pub high_performance_plan: bool,
    pub pause_visuals: bool,
    /// Process names that get a polite close request.
    pub close_apps: Vec<String>,
    /// Turn on while a fullscreen app is in the foreground.
    pub auto_fullscreen: bool,
}
impl Default for TurboSettings {
    fn default() -> Self {
        Self {
            high_performance_plan: true,
            pause_visuals: true,
            close_apps: vec![],
            auto_fullscreen: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct WeatherSettings {
    /// Off by default: the coordinates go to Open-Meteo.
    pub enabled: bool,
    pub label: String,
    pub lat: f64,
    pub lon: f64,
    pub unit: TempUnit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MessageService {
    pub id: String,
    pub name: String,
    /// `https` only.
    pub url: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RecorderSettings {
    pub fps: u32,
    pub system_audio: bool,
    pub microphone: bool,
    /// Empty uses the user's video folder.
    pub folder: String,
}
impl Default for RecorderSettings {
    fn default() -> Self {
        Self {
            fps: 30,
            system_audio: true,
            microphone: false,
            folder: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct StartupSettings {
    pub autostart: bool,
    pub start_hidden: bool,
    /// Off by default: asks GitHub once a day for a new version.
    pub check_updates: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct IslandSettings {
    /// Opens when the pointer rests at the top edge. Otherwise it needs a click.
    pub hover: bool,
    /// Announces new messages, reminders and notifications.
    pub announce: bool,
    /// Shrinks to a thin line above maximized windows.
    pub quiet_when_covered: bool,
}

impl Default for IslandSettings {
    fn default() -> Self {
        Self {
            hover: true,
            announce: true,
            quiet_when_covered: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct FileSearchSettings {
    /// Folders to search. Empty means the personal folders of the user.
    pub folders: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DownloadSettings {
    /// Empty means `Videos\\NobleDesktop`.
    pub folder: String,
    /// H.264 and AAC, so editing programs can open the file.
    pub compatible: bool,
}

impl Default for DownloadSettings {
    fn default() -> Self {
        Self {
            folder: String::new(),
            compatible: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DiscreetSettings {
    /// Own windows are left out of screenshots and shared screens.
    pub enabled: bool,
    /// Turns on by itself while another program uses the microphone.
    pub auto: bool,
}

/// What the discreet mode does right now. Not stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DiscreetState {
    pub status: DiscreetStatus,
    /// `Manual` wins over `Call`.
    pub reason: Option<DiscreetReason>,
    /// Program of the call, otherwise empty.
    pub app: String,
    /// Labels of the windows that stay hidden, because Windows would show them to others.
    pub hidden: Vec<String>,
    /// False before build 22621, where a window is left out only most of the time.
    pub proven: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum DiscreetStatus {
    #[default]
    Off,
    /// Every visible window of ours was read back as left out.
    On,
    Partly,
    /// Windows before version 2004.
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DiscreetReason {
    Manual,
    Call,
    Game,
}

/// PNG as data URL with its size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScreenPicture {
    pub image: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ScreenTextSettings {
    /// Language tag such as `de-DE`. Empty takes the languages of Windows.
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ScreenshotSettings {
    /// Empty means `Pictures\NobleDesktop`.
    pub folder: String,
    /// Dock, island and companion stay on the picture.
    pub keep_own: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CalendarSettings {
    /// Minutes before an appointment, 0..=120. 0 reminds of none.
    pub remind_min: u32,
}

impl Default for CalendarSettings {
    fn default() -> Self {
        Self { remind_min: 10 }
    }
}

/// A crosshair of VALORANT, as the game exports it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Crosshair {
    pub id: String,
    pub name: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GamesSettings {
    /// Programs that count as games besides the known ones, such as `game.exe`.
    pub extra: Vec<String>,
    /// Ids of known games that do not count.
    pub skip: Vec<String>,
    /// Turbo while a game runs.
    pub turbo: bool,
    /// Remind of a break after so many minutes. 0 is never.
    pub break_min: u32,
    /// The companion wears a headset while a game runs.
    pub headset: bool,
    pub dpi: u32,
    /// Sensitivity in `sens_game`.
    pub sens: f64,
    /// Id from `ui/src/lib/games/sensitivity.ts`.
    pub sens_game: String,
    pub crosshairs: Vec<Crosshair>,
    /// Agents the dice leave out, and names it does not know yet.
    pub agents_skip: Vec<String>,
    pub agents_extra: Vec<String>,
    pub profiles: Vec<GameProfile>,
    pub beside: BesideSettings,
}
impl Default for GamesSettings {
    fn default() -> Self {
        Self {
            extra: vec![],
            skip: vec![],
            turbo: false,
            break_min: 120,
            headset: true,
            dpi: 800,
            sens: 0.4,
            sens_game: "valorant".into(),
            crosshairs: vec![],
            agents_skip: vec![],
            agents_extra: vec![],
            profiles: vec![],
            beside: BesideSettings::default(),
        }
    }
}

/// What is set while a game runs. Everything off or empty leaves things as they are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GameProfile {
    /// Id as in `games::Game`, or `any` for every game without a profile of its own.
    pub game: String,
    /// Empty keeps the look.
    pub look_id: String,
    /// Not read in the profile `any`, where `GamesSettings::turbo` counts.
    pub turbo: bool,
    /// The night light pauses.
    pub true_colors: bool,
    pub discreet: bool,
    pub volumes: Vec<GameVolume>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GameVolume {
    /// File name such as `discord.exe`, or `system` for the sounds of Windows.
    pub program: String,
    /// Percent, 0 to 100.
    pub volume: u32,
}

str_enum!(BesideTile {
    #[default]
    Clock,
    Music,
    Mixer,
    Messages,
    Playtime
});

/// The view for another monitor while a game runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BesideSettings {
    /// Opens by itself while a game fills a monitor.
    pub auto: bool,
    /// Where it opens, 0 is the main monitor.
    pub monitor: u32,
    pub tiles: Vec<BesideTile>,
}
impl Default for BesideSettings {
    fn default() -> Self {
        use BesideTile::*;
        Self {
            auto: false,
            monitor: 1,
            tiles: vec![Clock, Music, Mixer, Messages, Playtime],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub version: u32,
    pub onboarded: bool,
    pub language: Language,
    pub modules: BTreeMap<ModuleId, bool>,
    /// Look the current appearance came from. `None` after manual changes.
    pub active_look: Option<String>,
    pub appearance: Appearance,
    pub auto_look: AutoLook,
    pub performance: Performance,
    pub dock: DockSettings,
    pub desktop: DesktopSettings,
    pub companion: CompanionSettings,
    pub clipboard: ClipboardSettings,
    pub focus: FocusSettings,
    pub guard: GuardSettings,
    pub blocker: BlockerSettings,
    pub night_light: NightLightSettings,
    pub turbo: TurboSettings,
    pub weather: WeatherSettings,
    pub messages: Vec<MessageService>,
    /// Action name to accelerator, for example `palette` to `Ctrl+Alt+Space`. Empty disables.
    pub hotkeys: BTreeMap<String, String>,
    pub recorder: RecorderSettings,
    pub startup: StartupSettings,
    pub island: IslandSettings,
    pub files: FileSearchSettings,
    pub downloads: DownloadSettings,
    pub discreet: DiscreetSettings,
    pub screen_text: ScreenTextSettings,
    pub screenshot: ScreenshotSettings,
    pub calendar: CalendarSettings,
    pub games: GamesSettings,
}

/// `Ctrl+Alt` is `AltGr`. Letters that write a character on a German keyboard (Q, E, M) stay free.
pub const HOTKEY_ACTIONS: [(&str, &str); 12] = [
    ("palette", "Ctrl+Alt+Space"),
    ("clipboard", "Ctrl+Alt+V"),
    ("shelf", "Ctrl+Alt+S"),
    ("mixer", "Ctrl+Alt+A"),
    ("quick", "Ctrl+Alt+C"),
    ("board", "Ctrl+Alt+B"),
    ("focus", "Ctrl+Alt+F"),
    ("nextLook", "Ctrl+Alt+L"),
    ("hideAll", "Ctrl+Alt+H"),
    ("discreet", "Ctrl+Alt+G"),
    ("screenText", "Ctrl+Alt+X"),
    ("screenshot", "Ctrl+Alt+P"),
];

impl Default for Settings {
    fn default() -> Self {
        use ModuleId::*;
        // Guard and Messages change how other apps behave or load remote pages, Lyrics tells a
        // service what is playing and Notifications reads what other apps show. They start off.
        let modules = [
            Wallpaper,
            Widgets,
            Dock,
            Effects,
            Companion,
            Cursor,
            Clipboard,
            Shelf,
            Mixer,
            Focus,
            Guard,
            Reminders,
            Messages,
            NightLight,
            Recorder,
            Media,
            Island,
            Quick,
            Files,
            Board,
            Lyrics,
            Notifications,
            Downloads,
            Calendar,
            Workspaces,
            Games,
        ]
        .into_iter()
        .map(|m| (m, !matches!(m, Guard | Messages | Lyrics | Notifications)))
        .collect();
        let service = |id: &str, name: &str, url: &str| MessageService {
            id: id.into(),
            name: name.into(),
            url: url.into(),
            enabled: true,
        };
        Self {
            version: SETTINGS_VERSION,
            onboarded: false,
            language: Language::Auto,
            modules,
            active_look: None,
            appearance: Appearance::default(),
            auto_look: AutoLook::default(),
            performance: Performance::default(),
            dock: DockSettings::default(),
            desktop: DesktopSettings::default(),
            companion: CompanionSettings::default(),
            clipboard: ClipboardSettings::default(),
            focus: FocusSettings::default(),
            guard: GuardSettings::default(),
            blocker: BlockerSettings::default(),
            night_light: NightLightSettings::default(),
            turbo: TurboSettings::default(),
            weather: WeatherSettings::default(),
            messages: vec![
                service("whatsapp", "WhatsApp", "https://web.whatsapp.com/"),
                service("telegram", "Telegram", "https://web.telegram.org/a/"),
            ],
            hotkeys: HOTKEY_ACTIONS.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            recorder: RecorderSettings::default(),
            startup: StartupSettings::default(),
            island: IslandSettings::default(),
            files: FileSearchSettings::default(),
            downloads: DownloadSettings::default(),
            discreet: DiscreetSettings::default(),
            screen_text: ScreenTextSettings::default(),
            screenshot: ScreenshotSettings::default(),
            calendar: CalendarSettings::default(),
            games: GamesSettings::default(),
        }
    }
}

// ---------------------------------------------------------------------------
// Collections. Every item has an `id`, created by the store when empty.
// Timestamps are Unix milliseconds.

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub done: bool,
    /// `YYYY-MM-DD` or empty.
    pub due: String,
    pub order: f64,
    pub created_at: i64,
    pub done_at: i64,
}

str_enum!(
    /// How far the plan behind a note is.
    NoteStage {
        #[default]
        None,
        Idea,
        Doing,
        Ready,
        Done
    }
);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Note {
    pub id: String,
    pub title: String,
    /// Markdown.
    pub body: String,
    pub color: String,
    pub pinned: bool,
    pub created_at: i64,
    pub updated_at: i64,
    /// Day in the week plan, `YYYY-MM-DD` or empty.
    pub day: String,
    pub stage: NoteStage,
    /// Picture on top: `scene:<id>:<seed>`, `file:<path>` or empty.
    pub cover: String,
}

/// Something the user wants to do every day. Drinking water is a habit with a goal of several times.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Habit {
    pub id: String,
    pub title: String,
    /// Name of a glyph the UI knows, for example `heart` or `drop`.
    pub icon: String,
    /// `#rrggbb`, or empty for the accent colour.
    pub color: String,
    /// Times per day, at least 1.
    pub goal: u32,
    /// `YYYY-MM-DD` to the count of that day.
    pub log: BTreeMap<String, u32>,
    pub order: f64,
    pub created_at: i64,
}

/// A text the user keeps to insert it again. `{ziel}` is replaced when the name is in `fields`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct TextSnippet {
    pub id: String,
    pub title: String,
    /// Base64 in the file, so a virus scanner does not take the whole list because of one text.
    #[serde(rename = "text64", with = "crate::snippets::base64_text")]
    pub text: String,
    pub keywords: String,
    /// Names in lower case without braces. All others stay in the text as they are.
    pub fields: Vec<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

str_enum!(Repeat {
    #[default]
    None,
    Daily,
    Weekdays,
    Weekly,
    Monthly
});

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Reminder {
    pub id: String,
    pub text: String,
    /// Local wall clock time `YYYY-MM-DDTHH:MM`, so it survives time zone changes.
    pub at: String,
    pub repeat: Repeat,
    pub enabled: bool,
    pub last_fired: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ReadingItem {
    pub id: String,
    pub title: String,
    /// `http` or `https`.
    pub url: String,
    pub read: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ShelfItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub added_at: i64,
    /// False when the file was moved or deleted.
    pub exists: bool,
}

str_enum!(ClipKind {
    #[default]
    Text,
    Link,
    Color,
    Code,
    Image,
    Files
});

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ClipEntry {
    pub id: String,
    pub kind: ClipKind,
    /// Full text, or one path per line for files, empty for images.
    pub text: String,
    /// File name inside the clipboard image folder.
    pub image: String,
    pub width: u32,
    pub height: u32,
    pub source_app: String,
    pub pinned: bool,
    pub created_at: i64,
}
