import { describe, expect, it } from 'vitest';
import type { Appointment, CallState, FocusState, MediaState } from '$lib/types';
import type { Note } from './notes.svelte';
import { topicOf } from './topic';

const call = (active: boolean) => ({ active }) as CallState;
const focus = (running: boolean, phase: FocusState['phase'] = 'work') => ({ running, phase }) as FocusState;
const media = (playing: boolean, available = true) => ({ playing, available }) as MediaState;
const event = { id: 'a' } as Appointment;
const note: Note = { kind: 'message', subject: 'a', title: '', text: '', picture: '' };

const kind = (now: Partial<Parameters<typeof topicOf>[0]>) => topicOf({ call: call(false), note: undefined, event: undefined, focus: undefined, media: undefined, discreet: false, ...now })?.kind;

describe('topicOf', () => {
  it('shows the most urgent thing', () => {
    const all = { call: call(true), note, event, focus: focus(true), media: media(true), discreet: true };
    expect(kind(all)).toBe('note');
    expect(kind({ ...all, note: undefined })).toBe('call');
    expect(kind({ ...all, note: undefined, call: call(false) })).toBe('event');
    expect(kind({ ...all, note: undefined, call: call(false), event: undefined })).toBe('focus');
    expect(kind({ media: media(true) })).toBe('music');
  });
  it('shows nothing while nothing is going on', () => {
    expect(kind({})).toBeUndefined();
    expect(kind({ focus: focus(false), media: media(false) })).toBeUndefined();
    expect(kind({ focus: focus(true, 'idle'), media: media(true, false) })).toBeUndefined();
  });
  it('shows discreet mode alone only when there is nothing else', () => {
    expect(kind({ discreet: true })).toBe('discreet');
    expect(kind({ discreet: true, media: media(true) })).toBe('music');
  });
  it('lets music through while the timer is paused', () => {
    expect(kind({ focus: focus(false), media: media(true) })).toBe('music');
  });
});
