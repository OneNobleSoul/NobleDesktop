// Own widgets from files, as far as the rest of the UI needs to know them.
import Puzzle from '@lucide/svelte/icons/puzzle';
import { call } from '../ipc';
import { live } from '../tools/live';
import type { GuestList, GuestWidget } from '../types';
import { toggle } from './defs/fields';
import type { WidgetDef } from './registry';

const PREFIX = 'guest-';

interface Guests extends GuestList {
  /** False until the backend has answered. Until then nobody can say that a widget is missing. */
  known: boolean;
}

/** What is installed. Read it anywhere, `watchGuests` keeps it fresh. */
export const guests = $state<Guests>({ known: false, supported: false, webview: '', widgets: [] });

/** Loads the list once and follows its event. Returns a function that stops it. A failure leaves the list empty. */
export const watchGuests = (): (() => void) =>
  live('guests', () => call('list_guests'), (list) => Object.assign(guests, list, { known: true }));

/** The id of a widget from a file, also of one that is not installed here. */
export const guestId = (kind: string): string | undefined => (kind.startsWith(PREFIX) ? kind.slice(PREFIX.length) : undefined);

const define = (guest: GuestWidget): WidgetDef => ({
  kind: guest.kind, name: guest.name, description: guest.description, icon: Puzzle, size: guest.size, min: guest.min, max: guest.max,
  config: [...guest.options, toggle('surface', 'Hintergrund', 'Background', guest.surface)],
  guest,
  load: () => import('./guest/GuestWidget.svelte'),
});
const defs = $derived(guests.widgets.filter((g) => !g.broken).map(define));

/** Definitions for the galleries, without the files that cannot be used. */
export const guestDefs = (): WidgetDef[] => defs;

/** Definition of an installed widget by its kind. */
export const guestDef = (kind: string): WidgetDef | undefined => defs.find((d) => d.kind === kind);

const pictures = new Map<string, { revision: number; url: Promise<string | null> }>();

/** Picture from the file as data URL, loaded once per version. Null when it has none. */
export function guestPicture({ id, revision }: GuestWidget): Promise<string | null> {
  const known = pictures.get(id);
  if (known?.revision === revision) return known.url;
  const url = call('guest_preview', { id }).catch((e: unknown) => {
    // The card with its name does as well.
    console.info('guest_preview', e);
    return null;
  });
  pictures.set(id, { revision, url });
  return url;
}
