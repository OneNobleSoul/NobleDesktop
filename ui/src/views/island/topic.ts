// What the closed island shows. Only one thing at a time, the most urgent one.
import type { CallState, FocusState, MediaState } from '$lib/types';
import type { Note } from './notes.svelte';

export type Topic = { kind: 'call' } | { kind: 'note'; note: Note } | { kind: 'focus' } | { kind: 'music' };

interface Now {
  call: CallState;
  note: Note | undefined;
  /** `undefined` while the module is switched off. */
  focus: FocusState | undefined;
  media: MediaState | undefined;
}

export function topicOf({ call, note, focus, media }: Now): Topic | undefined {
  // It is gone after a few seconds, a call can last all evening.
  if (note) return { kind: 'note', note };
  if (call.active) return { kind: 'call' };
  if (focus?.running && focus.phase !== 'idle') return { kind: 'focus' };
  if (media?.available && media.playing) return { kind: 'music' };
  return undefined;
}
