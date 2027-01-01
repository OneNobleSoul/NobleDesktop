// Own widgets from files, as far as the rest of the UI needs to know them.
import Puzzle from '@lucide/svelte/icons/puzzle';
import { call } from '../ipc';
import { live } from '../tools/live';
import type { GuestList, GuestWidget } from '../types';
import { toggle } from './defs/fields';
import type { WidgetDef } from './registry';

const PREFIX = 'guest-';

/** What is installed. Read it anywhere, `watchGuests` keeps it fresh. */
export const guests = $state<GuestList>({ supported: false, webview: '', widgets: [] });

/** Loads the list once and follows its event. Returns a function that stops it. A failure leaves the list empty. */
export const watchGuests = (): (() => void) => live('guests', () => call('list_guests'), (list) => Object.assign(guests, list));

/** Whether a kind of widget belongs to a file, also when that is not installed here. */
export const isGuest = (kind: string): boolean => kind.startsWith(PREFIX);

const define = (guest: GuestWidget): WidgetDef => ({
  kind: guest.kind, name: guest.name, description: guest.description, icon: Puzzle, size: guest.size, min: guest.min, max: guest.max,
  config: [...guest.options, toggle('surface', 'Hintergrund', 'Background', guest.surface)],
  guest,
  load: () => import('./guest/GuestWidget.svelte'),
});

/** Definitions for the galleries, without the files that cannot be used. */
export const guestDefs = (): WidgetDef[] => guests.widgets.filter((g) => !g.broken).map(define);

/** Definition of an installed widget by its kind. */
export function guestDef(kind: string): WidgetDef | undefined {
  const guest = guests.widgets.find((g) => g.kind === kind && !g.broken);
  return guest && define(guest);
}
