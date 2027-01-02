import type { Locale } from '$lib/state/i18n.svelte';
import type { HubPage, LocalText } from '$lib/types';
import { widgetDefs } from '$lib/widgets/registry';
import { moduleInfos } from '../pages/settings/modules';
import { pages } from '../pages';

export interface Entry {
  name: LocalText;
  /** Other words people may type for the same thing. */
  words?: LocalText;
  page: HubPage;
  tab?: string;
  section?: string;
}

const e = (page: HubPage, target: string, de: string, en: string, wordsDe = '', wordsEn = ''): Entry => {
  const [tab, section] = target.includes('/') ? target.split('/') : ['', target];
  return { name: { de, en }, words: { de: wordsDe, en: wordsEn }, page, tab: tab || undefined, section: section || undefined };
};

const widgetNames = (language: Locale) => widgetDefs.map(({ name }) => (typeof name === 'string' ? name : name[language])).join(' ');

/** `tab/section` or only `section`. A test checks that all of them exist. */
const places: Entry[] = [
  e('looks', 'gallery/', 'Looks ansehen und anwenden', 'Browse and apply looks', 'Thema Design Vorlage Galerie', 'theme design preset gallery'),
  e('looks', 'auto/', 'Look nach Uhrzeit wechseln', 'Change look by time', 'automatisch Zeitplan Tag Nacht Regel', 'automatic schedule day night rule'),
  e('wallpaper', 'source', 'Szene, eigenes Bild oder Video', 'Scene, own picture or video', 'Hintergrundbild Foto Datei Tapete live', 'background photo file live'),
  e('wallpaper', 'mood', 'Tempo, Abdunklung und Unschärfe', 'Speed, dimming and blur', 'langsam dunkler verschwommen Seed Variante', 'slow darker blurred seed variation'),
  e('wallpaper', 'performance', 'Bilder pro Sekunde und Auflösung', 'Frames per second and resolution', 'fps Akku Vollbild pausieren', 'fps battery fullscreen pause'),
  e('surface', 'material/material', 'Material', 'Material', 'Glas Papier Metall Chrom Gold Carbon', 'glass paper metal chrome gold carbon'),
  e('surface', 'material/shape', 'Ecken und Deckkraft', 'Corners and opacity', 'Radius rund transparent durchsichtig', 'radius round transparent'),
  e('surface', 'material/font', 'Schrift', 'Font', 'Typografie Buchstaben', 'typeface letters typography'),
  e('surface', 'colors/palette', 'Farben', 'Colours', 'Palette Akzent hell dunkel Kontrast', 'palette accent light dark contrast colors'),
  e('surface', 'colors/extract', 'Farben aus einem Bild', 'Colours from a picture', 'extrahieren Foto', 'extract photo'),
  e('surface', 'effects/effect', 'Regen, Schnee und andere Effekte', 'Rain, snow and other effects', 'Partikel Wind Blätter Stärke', 'particles wind leaves intensity'),
  e('surface', 'pointer/pointer', 'Mauszeiger und Größe', 'Pointer and size', 'Cursor Maus', 'cursor mouse'),
  e('widgets', 'placed', 'Widgets anordnen', 'Arrange widgets', 'verschieben bearbeiten Raster', 'move edit grid'),
  e('widgets', 'add', 'Widget hinzufügen', 'Add a widget', `${widgetNames('de')} Zitat`, widgetNames('en')),
  e('widgets', 'own-widgets', 'Eigene Widgets', 'Custom widgets', 'selbst gemacht HTML Datei importieren noblewidget', 'own self made HTML file import noblewidget'),
  e('companion', 'first/animal', 'Tier aussuchen', 'Choose an animal', 'Katze Hund Fuchs Haustier', 'cat dog fox pet'),
  e('companion', 'first/character', 'Name, Verhalten und Größe des Begleiters', 'Name, behaviour and size of the companion', 'lebhaft ruhig', 'lively calm'),
  e('companion', 'first/wear', 'Hut, Brille, Schal und Schlafplatz', 'Hat, glasses, scarf and bed', 'anziehen Kleidung Accessoires Halsband Mütze Krone Korb Kissen Karton Weihnachten', 'dress clothes accessories collar crown basket cushion box christmas'),
  e('companion', 'where', 'Begleiter auf anderen Bildschirmen', 'Companion on other screens', 'Monitor wechseln Fenster klettern dahinter Hintergrund wach Spiel Akku', 'monitor switch windows climb behind background awake game battery'),
  e('companion', 'play', 'Mit dem Begleiter spielen', 'Play with the companion', 'Ball Wolle Tennisball Aufziehmaus Spielzeug Leckerli füttern Laserpointer', 'ball yarn tennis wind-up mouse toy treat feed laser pointer'),
  e('companion', 'second', 'Zweites Tier', 'Second animal', 'Freund zwei Katzen Hunde Bildschirm', 'friend two cats dogs screen'),
  e('companion', 'rewards', 'Belohnungen', 'Rewards', 'Leckerli sammeln freischalten Hut Medaille Spielzeug Fokus Wasser', 'treats earn unlock hat medal toy focus water'),
  e('dock', 'place', 'Dock: Seite und Größe', 'Dock: side and size', 'unten links rechts Vergrößerung Lupe', 'bottom left right magnify'),
  e('dock', 'place', 'Dock auf allen Bildschirmen', 'Dock on all screens', 'Monitor zweiter mehrere', 'monitor second several'),
  e('dock', 'pinned', 'Programme im Dock', 'Programs in the dock', 'anheften Reihenfolge Symbole', 'pin order icons'),
  e('dock', 'behavior', 'Taskleiste ausblenden', 'Hide the taskbar', 'Dock automatisch verstecken Windows', 'dock autohide windows'),
  e('dock', 'behavior', 'Dock bei maximierten Fenstern', 'Dock with maximised windows', 'schweben darüber Vollbild Rand ausblenden', 'float above maximized fullscreen edge hide'),
  e('dock', 'desktop', 'Desktop-Symbole ausblenden', 'Hide desktop icons', 'aufräumen verstecken Dateien Papierkorb Ordner', 'tidy clean up files recycle bin folders'),
  e('focus', 'timer/', 'Fokuszeit starten', 'Start a focus session', 'Pomodoro Sprint ADHS Timer Pause Aufgaben', 'pomodoro sprint adhd timer break tasks'),
  e('focus', 'guard/guard', 'Wächter gegen Ablenkung', 'Guard against distraction', 'Ablenkung schließen', 'distraction close'),
  e('focus', 'guard/keywords', 'Stichwörter des Wächters', 'Keywords of the guard', 'YouTube Reddit Titel', 'youtube reddit title'),
  e('focus', 'reminders/reminders', 'Erinnerungen', 'Reminders', 'Wecker Termin trinken', 'alarm appointment drink'),
  e('focus', 'habits/habits', 'Gewohnheiten', 'Habits', 'Routine Serie Wasser trinken Ziel täglich', 'routine streak water drink goal daily'),
  e('focus', 'night/nightlight', 'Nachtlicht', 'Night light', 'Blaulicht warm Abend Sonnenuntergang', 'blue light warm evening sunset'),
  e('notes', 'write/', 'Notizen schreiben', 'Write notes', 'Markdown Zettel Checkliste Bild', 'markdown checklist picture'),
  e('notes', 'week/', 'Woche planen', 'Plan the week', 'Kalender Wochenplan Termine Tag Status', 'calendar planner schedule appointments day stage'),
  e('notes', 'calendar/calendar-links', 'Kalender verbinden', 'Connect a calendar', 'Google Outlook Nextcloud ICS iCal Link Termine', 'Google Outlook Nextcloud ICS iCal link appointments'),
  e('notes', 'calendar/calendar-reminders', 'Vor Terminen erinnern', 'Remind before appointments', 'Kalender Treffen Meeting Minuten', 'calendar meeting minutes'),
  e('board', '', 'Bilder sammeln und zeichnen', 'Collect pictures and draw', 'Moodboard Pinnwand Ideen Skizze malen', 'moodboard mood board ideas sketch'),
  e('workspaces', 'workspaces', 'Programme und Fenster mit einem Klick', 'Programs and windows with one click', 'Arbeitsbereich starten Pentest', 'workspace start'),
  e('workspaces', 'workspace-new', 'Anordnung der Fenster merken', 'Remember the window layout', 'Arbeitsbereich aufnehmen speichern Position', 'workspace capture save position'),
  e('games', 'play/', 'Spielzeit und Spielmodus', 'Playtime and game mode', 'Valorant Roblox zocken Turbo Pause Statistik', 'Valorant Roblox gaming turbo break statistics'),
  e('games', 'play/games-known', 'Erkannte Spiele', 'Recognized games', 'eigenes Spiel hinzufügen exe', 'add own game exe'),
  e('games', 'play/second-screen', 'Zweiter Bildschirm beim Spielen', 'Second screen while playing', 'Monitor Mixer Musik Uhr', 'monitor mixer music clock'),
  e('games', 'profiles/', 'Profile für Spiele', 'Game profiles', 'Spielprofile Discord leiser Lautstärke Look', 'Discord quieter volume look'),
  e('games', 'crosshair/crosshairs', 'Fadenkreuze für VALORANT', 'Crosshairs for VALORANT', 'Crosshair Code Profil kopieren Punkt', 'crosshair code profile copy dot'),
  e('games', 'crosshair/crosshair-templates', 'Vorlagen für Fadenkreuze', 'Crosshair templates', 'Valorant Beispiele Muster', 'Valorant examples presets'),
  e('games', 'aim/sensitivity', 'Maus-Empfindlichkeit umrechnen', 'Convert the mouse sensitivity', 'eDPI cm 360 Sens DPI CS2 Apex', 'edpi cm 360 sens dpi cs2 apex'),
  e('games', 'agents/agents', 'Agenten auswürfeln', 'Roll an agent', 'Valorant Zufall Team Duellant Wächter', 'Valorant random team duelist sentinel'),
  e('downloads', '', 'Videos und Musik herunterladen', 'Download videos and music', 'YouTube Link Ton speichern', 'YouTube link sound save'),
  e('capture', 'record/recorder', 'Bildschirm aufnehmen', 'Record the screen', 'Video Ton Mikrofon Ordner', 'video sound microphone folder'),
  e('downloads', 'download-settings', 'Ordner für Downloads', 'Folder for downloads', 'yt-dlp ffmpeg Video speichern Update', 'yt-dlp ffmpeg save video update'),
  e('capture', 'shot/screenshot', 'Bildschirmfoto machen', 'Take a screenshot', 'Screenshot schwärzen verpixeln Pfeil Ordner', 'redact pixelate arrow folder'),
  e('capture', 'text/screen-text', 'Text vom Bildschirm kopieren', 'Copy text from the screen', 'OCR Texterkennung Bild abschreiben', 'OCR recognise picture'),
  e('capture', 'clipboard/clipboard', 'Verlauf der Zwischenablage', 'Clipboard history', 'kopieren einfügen leeren löschen', 'copy paste clear delete'),
  e('capture', 'clipboard/clipboard-privacy', 'Passwörter nicht merken', 'Do not remember passwords', 'geheim Ausnahme Zwischenablage', 'secret exception clipboard'),
  e('capture', 'snippets/snippets', 'Textbausteine', 'Text snippets', 'Vorlagen Befehle Platzhalter einfügen Payload', 'templates commands placeholders insert payload'),
  e('capture', 'shelf/shelf', 'Dateiablage', 'File shelf', 'Dateien ziehen ablegen', 'files drag drop'),
  e('capture', 'messages/messages', 'WhatsApp, Telegram und andere Dienste', 'WhatsApp, Telegram and other services', 'Chat Nachrichten Messenger', 'chat messages messenger'),
  e('cleanup', 'files/', 'Überflüssige Dateien löschen', 'Delete leftover files', 'temporär Cache Papierkorb Speicher', 'temporary cache recycle bin space'),
  e('cleanup', 'turbo/turbo', 'Turbo für Spiele', 'Turbo for games', 'Leistung schneller Energieplan', 'performance faster power plan'),
  e('cleanup', 'turbo/turbo-apps', 'Programme bei Turbo beenden', 'Quit programs for turbo', '', ''),
  e('disk', '', 'Große Ordner finden', 'Find large folders', 'Festplatte voll Laufwerk Treemap', 'drive full hard disk treemap'),
  e('apps', '', 'Programme deinstallieren', 'Uninstall programs', 'entfernen App Software', 'remove app software'),
  e('blocker', 'domains', 'Webseiten sperren', 'Block websites', 'hosts Domain Instagram TikTok', 'hosts domain instagram tiktok'),
  e('settings', 'general/language', 'Sprache', 'Language', 'Deutsch Englisch', 'german english'),
  e('settings', 'general/startup', 'Mit Windows starten', 'Start with Windows', 'Autostart Anmelden Updates', 'autostart sign in updates'),
  e('settings', 'general/weather', 'Ort und Wetter', 'Place and weather', 'Stadt Celsius Fahrenheit', 'town city celsius fahrenheit'),
  e('settings', 'modules/modules', 'Funktionen ein- und ausschalten', 'Switch features on and off', 'Module deaktivieren', 'modules disable'),
  e('settings', 'keys/hotkeys', 'Tastenkürzel', 'Hotkeys', 'Shortcut Tastatur Strg', 'shortcut keyboard ctrl'),
  e('settings', 'keys/hotkeys', 'Schnelleinstellungen', 'Quick settings', 'WLAN Bluetooth Helligkeit Ton ausschalten herunterfahren neu starten sperren Infobereich', 'wifi wi-fi bluetooth brightness sound power shut down restart lock tray'),
  e('settings', 'search/search-folders', 'Ordner der Dateisuche', 'Folders of the file search', 'Dateien finden Index einlesen Palette', 'find files index read palette'),
  e('settings', 'island/island', 'Insel am oberen Rand', 'Island at the top edge', 'Leiste Musik Anruf Maus oben', 'bar music call mouse top'),
  e('settings', 'island/lyrics', 'Songtexte', 'Lyrics', 'Karaoke mitlesen Lied Text', 'karaoke words song text'),
  e('settings', 'island/notifications', 'Benachrichtigungen von Windows', 'Windows notifications', 'Meldungen Hinweise', 'messages alerts'),
  e('settings', 'performance/performance', 'Leistung und Akku', 'Performance and battery', 'fps pausieren sparen', 'fps pause save'),
  e('settings', 'privacy/discreet', 'Diskret-Modus', 'Discreet mode', 'Präsentation Bildschirm teilen Anruf ausblenden', 'presentation share screen call hide'),
  e('settings', 'privacy/privacy', 'Datenschutz', 'Privacy', 'Daten Internet Verbindung Speicherort', 'data internet connection location'),
  e('settings', 'restore/backup', 'Sicherung erstellen und einspielen', 'Create and import a backup', 'Backup Export Import Umzug neuer PC', 'restore export move new pc'),
  e('settings', 'restore/restore', 'Windows zurücksetzen, wie es war', 'Put Windows back to how it was', 'wiederherstellen rückgängig', 'restore undo'),
  e('settings', 'restore/report', 'Problem melden', 'Report a problem', 'Bericht Absturz Protokoll Fehler', 'crash log error bug'),
  e('settings', 'restore/reset', 'Einstellungen zurücksetzen', 'Reset settings', 'Werkseinstellung Standard', 'factory default'),
  e('about', 'updates', 'Nach Updates suchen', 'Check for updates', 'neue Version aktualisieren GitHub', 'new version upgrade github'),
  e('about', 'licence', 'Lizenz und Quellcode', 'Licence and source code', 'MIT GitHub Version', 'mit github version license'),
];

export const entries: Entry[] = [
  ...pages.map((p) => ({ name: p.name, page: p.id })),
  ...places,
  ...moduleInfos
    .filter((m) => m.id === 'mixer' || m.id === 'media')
    .map((m) => ({ name: m.name, words: m.text, page: 'settings' as const, tab: 'modules', section: 'modules' })),
];

/** Shown before anything is typed. Things people look for that the navigation does not name. */
const HANDY = ['auto', 'palette', 'pointer', 'behavior', 'nightlight', 'clipboard', 'weather', 'hotkeys', 'startup', 'calendar-links', 'discreet', 'backup'];
export const suggestions: Entry[] = HANDY.flatMap((id) => places.find((p) => (p.section ?? p.tab) === id) ?? []);
