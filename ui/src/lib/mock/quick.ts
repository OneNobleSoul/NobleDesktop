import type { AppNotification, NotificationState, QuickState } from '../types';
import type { Emit, Handlers } from './features';

export function quickMock(
  emit: Emit,
  empty: boolean,
): Handlers<
  | 'quick_state' | 'radio_set' | 'brightness_set' | 'power_action' | 'taskbar_peek' | 'open_windows_settings'
  | 'notifications_state' | 'notifications_request' | 'notifications_clear'
> {
  const quick: QuickState = {
    wifi: { available: true, on: true, name: 'Werkstatt' }, bluetooth: { available: true, on: false }, brightness: { available: true, level: 0.7 },
  };
  const note = (id: number, app: string, title: string, text: string, minutes: number): AppNotification =>
    ({ id, app, title, text, at: Date.now() - minutes * 60_000, icon: '' });
  const notes: NotificationState = {
    access: empty ? 'unknown' : 'allowed',
    items: empty
      ? []
      : [
          note(9, 'Discord', 'Jona', 'Kommst du noch in den Call?', 1),
          note(8, 'Discord', 'Mira', 'Die Entwürfe liegen im Ordner. Sag Bescheid, wenn du sie durch hast.', 6),
          note(7, 'Outlook', 'Rechnung 2041', 'Die Rechnung für Dezember ist da.', 25),
          note(6, 'Discord', 'Lesekreis', 'Nächstes Treffen am Dienstag um 19 Uhr', 48),
          note(5, 'Discord', 'Jona', 'Bis später', 95),
          note(4, 'Obsidian', 'Sicherung fertig', '214 Notizen gesichert', 170),
          note(3, 'Outlook', 'Terminänderung: Werkstattgespräch', 'Neuer Beginn 14:30 Uhr, Raum 2', 26 * 60),
        ],
  };
  const tell = () => emit('notifications', structuredClone(notes));
  return {
    quick_state: () => structuredClone(quick),
    radio_set: ({ kind, on }) => void (quick[kind].on = on),
    brightness_set: ({ level }) => void (quick.brightness.level = level),
    power_action: () => {},
    taskbar_peek: () => {},
    open_windows_settings: () => {},
    notifications_state: () => structuredClone(notes),
    notifications_request: () => {
      notes.access = 'allowed';
      tell();
      return structuredClone(notes);
    },
    notifications_clear: ({ ids }) => {
      notes.items = ids ? notes.items.filter((n) => !ids.includes(n.id)) : [];
      tell();
    },
  };
}
