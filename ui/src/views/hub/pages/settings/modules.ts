import type { HubPage, LocalText, ModuleId } from '$lib/types';

export interface ModuleInfo { id: ModuleId; name: LocalText; text: LocalText; page: HubPage; tab?: string }

/** Every feature with one line on what it does and the page with its details. */
export const moduleInfos: ModuleInfo[] = [
  { id: 'wallpaper', name: { de: 'Hintergrund', en: 'Wallpaper' }, text: { de: 'Zeichnet Szenen, Bilder oder Videos hinter deine Symbole.', en: 'Draws scenes, pictures or videos behind your icons.' }, page: 'wallpaper' },
  { id: 'widgets', name: 'Widgets', text: { de: 'Uhr, Aufgaben, Wetter und mehr auf dem Desktop.', en: 'Clock, tasks, weather and more on the desktop.' }, page: 'widgets' },
  { id: 'dock', name: 'Dock', text: { de: 'Deine Programme am Bildschirmrand.', en: 'Your programs at the edge of the screen.' }, page: 'dock' },
  { id: 'effects', name: { de: 'Effekte', en: 'Effects' }, text: { de: 'Regen, Schnee oder Glühwürmchen über dem Desktop.', en: 'Rain, snow or fireflies above the desktop.' }, page: 'surface', tab: 'effects' },
  { id: 'companion', name: { de: 'Begleiter', en: 'Companion' }, text: { de: 'Ein Tier, das über deine Fenster läuft.', en: 'An animal that walks across your windows.' }, page: 'companion' },
  { id: 'cursor', name: { de: 'Mauszeiger', en: 'Pointer' }, text: { de: 'Ersetzt den Zeiger von Windows.', en: 'Replaces the pointer of Windows.' }, page: 'surface', tab: 'pointer' },
  { id: 'clipboard', name: { de: 'Zwischenablage', en: 'Clipboard' }, text: { de: 'Merkt sich, was du kopierst.', en: 'Remembers what you copy.' }, page: 'capture', tab: 'clipboard' },
  { id: 'shelf', name: { de: 'Dateiablage', en: 'File shelf' }, text: { de: 'Hält Dateien griffbereit, bis du sie brauchst.', en: 'Keeps files at hand until you need them.' }, page: 'capture', tab: 'shelf' },
  { id: 'mixer', name: { de: 'Lautstärkemixer', en: 'Volume mixer' }, text: { de: 'Regelt jedes Programm einzeln.', en: 'Controls each program on its own.' }, page: 'settings', tab: 'keys' },
  { id: 'focus', name: { de: 'Fokus', en: 'Focus' }, text: { de: 'Timer für konzentriertes Arbeiten mit Pausen.', en: 'Timer for focused work with breaks.' }, page: 'focus' },
  { id: 'guard', name: { de: 'Wächter', en: 'Guard' }, text: { de: 'Meldet sich, wenn du auf ablenkenden Seiten landest.', en: 'Speaks up when you end up on distracting sites.' }, page: 'focus', tab: 'guard' },
  { id: 'reminders', name: { de: 'Erinnerungen', en: 'Reminders' }, text: { de: 'Sagt zur richtigen Zeit Bescheid.', en: 'Tells you at the right time.' }, page: 'focus', tab: 'reminders' },
  { id: 'messages', name: { de: 'Nachrichten', en: 'Messages' }, text: { de: 'WhatsApp, Telegram und andere in eigenen Fenstern.', en: 'WhatsApp, Telegram and others in their own windows.' }, page: 'capture', tab: 'messages' },
  { id: 'nightLight', name: { de: 'Nachtlicht', en: 'Night light' }, text: { de: 'Macht das Bild am Abend wärmer.', en: 'Makes the screen warmer in the evening.' }, page: 'focus', tab: 'night' },
  { id: 'recorder', name: { de: 'Bildschirmaufnahme', en: 'Screen recording' }, text: { de: 'Nimmt Bildschirm oder Fenster als Video auf.', en: 'Records the screen or a window as video.' }, page: 'capture', tab: 'record' },
  { id: 'media', name: { de: 'Musiksteuerung', en: 'Music control' }, text: { de: 'Zeigt und steuert, was gerade läuft.', en: 'Shows and controls what is playing.' }, page: 'widgets' },
  { id: 'island', name: { de: 'Insel', en: 'Island' }, text: { de: 'Musik, Anrufe und Aufgaben am oberen Bildschirmrand.', en: 'Music, calls and tasks at the top of the screen.' }, page: 'settings', tab: 'island' },
  { id: 'quick', name: { de: 'Schnelleinstellungen', en: 'Quick settings' }, text: { de: 'WLAN, Bluetooth, Helligkeit und Ausschalten an einem Ort.', en: 'Wi-Fi, Bluetooth, brightness and power in one place.' }, page: 'settings', tab: 'keys' },
  { id: 'files', name: { de: 'Dateisuche', en: 'File search' }, text: { de: 'Findet Dateien in deinen Ordnern über ihren Namen.', en: 'Finds files in your folders by name.' }, page: 'settings', tab: 'search' },
  { id: 'board', name: { de: 'Pinnwand', en: 'Board' }, text: { de: 'Bilder sammeln, zeichnen und Ideen anheften.', en: 'Collect pictures, draw and pin ideas.' }, page: 'board' },
  { id: 'lyrics', name: { de: 'Songtexte', en: 'Lyrics' }, text: { de: 'Fragt lrclib.net nach dem Text. Dafür gehen Titel, Interpret, Album und Länge an den Dienst.', en: 'Asks lrclib.net for the words. Title, artist, album and length are sent to that service.' }, page: 'settings', tab: 'island' },
  { id: 'notifications', name: { de: 'Windows-Benachrichtigungen', en: 'Windows notifications' }, text: { de: 'Zeigt Benachrichtigungen anderer Programme. Sie bleiben auf diesem PC.', en: 'Shows notifications of other programs. They stay on this PC.' }, page: 'settings', tab: 'island' },
  { id: 'downloads', name: 'Downloads', text: { de: 'Speichert Videos und Ton über yt-dlp.', en: 'Saves videos and sound with yt-dlp.' }, page: 'downloads' },
  { id: 'calendar', name: { de: 'Kalender', en: 'Calendar' }, text: { de: 'Zeigt Termine aus deinen Kalendern. Es wird nur geladen, was du verbindest.', en: 'Shows appointments of your calendars. Only what you connect is loaded.' }, page: 'notes', tab: 'calendar' },
  { id: 'workspaces', name: { de: 'Arbeitsbereiche', en: 'Workspaces' }, text: { de: 'Programme und Fenster mit einem Klick.', en: 'Programs and windows with one click.' }, page: 'workspaces' },
  { id: 'games', name: { de: 'Spiele', en: 'Games' }, text: { de: 'Merkt, wenn ein Spiel läuft, und zählt die Zeit. Liest nur, welche Programme offen sind.', en: 'Notices when a game runs and counts the time. Only reads which programs are open.' }, page: 'games' },
];
