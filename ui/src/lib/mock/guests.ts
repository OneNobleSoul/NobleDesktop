import type { GuestOffer, GuestWidget } from '../types';
import type { Emit, Handlers } from './features';
import { later, param } from './tools';

const picture = (body: string) => `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 220 220">${body}</svg>`)}`;
const previews: Record<string, string> = {
  sanduhr: picture('<rect width="220" height="220" fill="#1f2335"/><path d="M70 40h80c0 45-30 50-30 70s30 25 30 70H70c0-45 30-50 30-70S70 85 70 40z" fill="none" stroke="#e0af68" stroke-width="6"/><path d="M84 176c8-22 44-22 52 0z" fill="#e0af68"/>'),
  gezeiten: picture('<rect width="220" height="220" fill="#16324a"/><path d="M0 130c37-40 73-40 110 0s73 40 110 0v90H0z" fill="#4fa3c7"/><circle cx="160" cy="62" r="22" fill="#f2e9c9"/>'),
};

const guest = (id: string, slot: number, fields: Partial<GuestWidget>): GuestWidget => ({
  id, kind: `guest-${id}`, name: id, description: '', author: '', version: '1.0', size: { w: 220, h: 260 }, min: { w: 110, h: 130 }, max: { w: 440, h: 520 },
  surface: true, options: [], slot, revision: 1, linked: false, broken: null, ...fields,
});
const sanduhr = guest('sanduhr', 0, {
  name: { de: 'Sanduhr', en: 'Hourglass' }, description: { de: 'Läuft ab, so lange du willst. Ein Klick dreht sie um.', en: 'Runs as long as you like. A click turns it over.' },
  author: 'NobleDesktop', version: '1.2',
  options: [
    { key: 'minutes', type: 'number', label: { de: 'Minuten', en: 'Minutes' }, default: 5, min: 1, max: 60 },
    { key: 'sand', type: 'choice', label: { de: 'Sand', en: 'Sand' }, default: 'accent', options: [{ value: 'accent', label: { de: 'Farbe des Looks', en: 'Colour of the look' } }, { value: 'gold', label: 'Gold' }] },
    { key: 'repeat', type: 'toggle', label: { de: 'Von selbst umdrehen', en: 'Turn over by itself' }, default: false },
  ],
});
const gezeiten = guest('gezeiten', 3, {
  name: { de: 'Gezeiten', en: 'Tides' }, description: { de: 'Ebbe und Flut als ruhige Welle.', en: 'Low and high tide as a calm wave.' }, author: 'Küstenwerk', version: '0.4',
  size: { w: 320, h: 180 }, min: { w: 160, h: 90 }, max: { w: 640, h: 360 },
  options: [{ key: 'place', type: 'text', label: { de: 'Ort', en: 'Place' }, default: 'Husum' }],
});
const samples = [
  guest('kaputt', 2, { broken: 'index.html is missing' }),
  guest('mondphase', 1, {
    name: { de: 'Mondphase', en: 'Moon phase' }, description: { de: 'Der Mond, wie er heute aussieht.', en: 'The moon as it looks today.' }, surface: false, size: { w: 200, h: 200 }, min: { w: 100, h: 100 }, max: { w: 400, h: 400 },
  }),
  sanduhr,
];

/**
 * Opening a file offers a new widget, opening a folder a newer version of an installed one. A path with
 * `bad` in it is refused. `?guests=old` has a WebView2 that is too old.
 */
export function guestsMock(
  emit: Emit,
  empty: boolean,
): Handlers<
  | 'list_guests' | 'open_guest' | 'install_guest' | 'reload_guest' | 'remove_guest' | 'export_guest' | 'guest_preview' | 'guest_data' | 'save_guest_data' | 'guest_stopped'
> {
  const isOld = param('guests') === 'old';
  let widgets = empty ? [] : structuredClone(samples);
  let offer: GuestOffer | null = null;
  const stored = new Map<string, unknown>();
  const list = () => ({ supported: !isOld, webview: isOld ? '138.0.3351.55' : '152.0.3500.10', widgets });
  const tell = () => emit('guests', list());
  const find = (id: string) => {
    const found = widgets.find((w) => w.id === id);
    if (!found) throw new Error(`not found: ${id}`);
    return found;
  };
  const put = (widget: GuestWidget) => {
    widgets = [...widgets.filter((w) => w.id !== widget.id), widget].sort((a, b) => a.id.localeCompare(b.id));
    tell();
    return structuredClone(widget);
  };

  return {
    list_guests: () => structuredClone(list()),
    open_guest: async ({ path, folder }) => {
      await later(null, 300);
      if (path?.includes('bad')) throw new Error('widget.json: size: must be between 80 and 1200');
      const old = folder ? widgets.find((w) => w.id === 'sanduhr') : undefined;
      const widget = structuredClone(folder ? { ...sanduhr, version: '1.3', linked: true } : gezeiten);
      offer = {
        token: crypto.randomUUID(), widget, preview: previews[widget.id] ?? null, files: 4, bytes: 18_240, replaces: old ? { version: old.version, author: old.author } : null,
      };
      return structuredClone(offer);
    },
    install_guest: ({ token }) => {
      if (offer?.token !== token) throw new Error('not found: the widget is no longer open');
      const { widget } = offer;
      offer = null;
      return put({ ...widget, revision: (widgets.find((w) => w.id === widget.id)?.revision ?? 0) + 1 });
    },
    reload_guest: ({ id }) => {
      const widget = find(id);
      if (!widget.linked) throw new Error(`not found: ${id}`);
      return put({ ...widget, revision: widget.revision + 1 });
    },
    remove_guest: ({ id }) => {
      widgets = widgets.filter((w) => w.id !== id);
      stored.delete(id);
      tell();
    },
    export_guest: ({ id }) => `C:\\Users\\Demo\\Documents\\${find(id).id}.noblewidget`,
    guest_preview: ({ id }) => previews[id] ?? null,
    guest_data: ({ id }) => structuredClone(stored.get(id) ?? null),
    save_guest_data: ({ id, instance, value }) => {
      if ((JSON.stringify(value) ?? '').length > 16_384) throw new Error('refused: the data of a widget may have 16 KB');
      stored.set(id, structuredClone(value));
      emit('guest:data', { id: find(id).id, instance, value });
    },
    guest_stopped: () => {},
  };
}
