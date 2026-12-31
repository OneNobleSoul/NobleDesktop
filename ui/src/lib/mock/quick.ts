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
    items: empty ? [] : [note(1, 'Discord', 'Jona', 'Kommst du noch in den Call?', 1), note(2, 'Outlook', 'Rechnung 2041', 'Die Rechnung für Dezember ist da.', 25)],
  };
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
      emit('notifications', notes);
      return structuredClone(notes);
    },
    notifications_clear: ({ ids }) => {
      notes.items = ids ? notes.items.filter((n) => !ids.includes(n.id)) : [];
      emit('notifications', notes);
    },
  };
}
