// What the closed island shows. Only one thing at a time, the most urgent one.
import type { Appointment, CallState, FocusState, MediaState } from '$lib/types';
import type { Note } from './notes.svelte';

export type Topic = { kind: 'call' } | { kind: 'note'; note: Note } | { kind: 'event'; event: Appointment } | { kind: 'focus' } | { kind: 'music' } | { kind: 'discreet' };

interface Now {
  call: CallState;
  note: Note | undefined;
  /** An appointment that begins soon. */
  event: Appointment | undefined;
  /** `undefined` while the module is switched off. */
  focus: FocusState | undefined;
  media: MediaState | undefined;
  /** Discreet mode is on. It stands beside everything else and alone when there is nothing else. */
  discreet: boolean;
}

export function topicOf({ call, note, event, focus, media, discreet }: Now): Topic | undefined {
  // It is gone after a few seconds, a call can last all evening.
  if (note) return { kind: 'note', note };
  if (call.active) return { kind: 'call' };
  if (event) return { kind: 'event', event };
  if (focus?.running && focus.phase !== 'idle') return { kind: 'focus' };
  if (media?.available && media.playing) return { kind: 'music' };
  return discreet ? { kind: 'discreet' } : undefined;
}
