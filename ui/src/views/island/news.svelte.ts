// Turns what the backend reports into notes for the island.
import { attempt } from '$lib/components/toast.svelte';
import { call, on, type Events } from '$lib/ipc';
import { app, enabled } from '$lib/state/app.svelte';
import { translator } from '$lib/state/i18n.svelte';
import type { AppNotification, DueAppointment, UnreadState } from '$lib/types';
import { freshMessages } from '../overlay/speech.svelte';
import { freshNotifications, type Note, type Notes } from './notes.svelte';

const t = translator({
  one: ['1 ungelesene Nachricht', '1 unread message'],
  many: ['{n} ungelesene Nachrichten', '{n} unread messages'],
  reminder: ['Erinnerung', 'Reminder'],
  soon: ['In {n} Minuten', 'In {n} minutes'],
  soonOne: ['In 1 Minute', 'In 1 minute'],
  untitled: ['Termin ohne Titel', 'Appointment without a title'],
});

/** The first list after Windows allows reading it, or after a game, brings days of old ones along. */
const NEWS_MS = 60_000;

/** Hands over the state before and after each event. What was there at the start is no news. */
function changes<E extends keyof Events>(event: E, load: () => Promise<Events[E]>, tell: (before: Events[E], now: Events[E]) => void): () => void {
  let before: Events[E] | undefined;
  load().then((state) => (before ??= state), () => {});
  return on(event, (now) => {
    if (before !== undefined) tell(before, now);
    before = now;
  });
}

const message = ({ id, name, count }: UnreadState): Note => ({
  kind: 'message',
  subject: `message-${id}`,
  title: name,
  text: count === 1 ? t('one') : t('many', { n: count }),
  picture: '',
  run: () => void attempt(() => call('messages_open', { id })),
});

const notification = ({ id, app: from, title, text, icon }: AppNotification): Note => ({
  kind: 'notification',
  subject: `notification-${id}`,
  // The icon says where it comes from, if there is one.
  title: icon ? title || from : [from, title].filter(Boolean).join(': '),
  text,
  picture: icon,
  run: enabled('quick') ? () => void attempt(() => call('flyout_toggle', { id: 'quick' })) : undefined,
});

const reminder = (id: string, text: string): Note => ({
  kind: 'reminder',
  subject: `reminder-${id}`,
  title: t('reminder'),
  text,
  picture: '',
  run: () => void attempt(() => call('open_hub', { page: 'focus', tab: 'reminders' })),
});

const appointment = ({ id, title, minutes }: DueAppointment): Note => ({
  kind: 'appointment',
  subject: `appointment-${id}`,
  title: minutes === 1 ? t('soonOne') : t('soon', { n: minutes }),
  text: title || t('untitled'),
  picture: '',
  run: () => void attempt(() => call('open_hub', { page: 'notes', tab: 'week' })),
});

/** Call it while a component starts. */
export function watchNews(notes: Notes): void {
  // Every save brings new settings. Only this one may clear what is on show.
  const announce = $derived(app.settings.island.announce);
  $effect(() => {
    if (!announce) return;
    const stops = [
      changes('messages:unread', () => call('messages_unread'), (before, now) => freshMessages(before, now).forEach((s) => notes.add(message(s)))),
      changes('notifications', () => call('notifications_state'), (before, now) => freshNotifications(before.items, now.items, Date.now() - NEWS_MS).forEach((n) => notes.add(notification(n)))),
      on('reminder:due', ({ id, text }) => notes.add(reminder(id, text))),
      on('appointment:due', (due) => notes.add(appointment(due))),
    ];
    return () => {
      stops.forEach((stop) => stop());
      notes.clear();
    };
  });
}
