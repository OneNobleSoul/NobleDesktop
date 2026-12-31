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
];
