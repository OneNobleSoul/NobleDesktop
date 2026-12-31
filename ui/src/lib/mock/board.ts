import type { BoardDoc, BoardImage, BoardInfo, BoardItem, Palette } from '../types';
import type { Emit, Handlers } from './features';

// Pictures for the demo, drawn right here.
const svg = (w: number, h: number, body: string) => `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${body}</svg>`)}`;
const sky = (id: string, from: string, to: string) => `<linearGradient id="${id}" x2="0" y2="1"><stop stop-color="${from}"/><stop offset="1" stop-color="${to}"/></linearGradient>`;

const DEMO: Record<string, { url: string; w: number; h: number }> = {
  dunes: { w: 640, h: 440, url: svg(640, 440, `${sky('a', '#f7c59f', '#ef8f6b')}<rect width="640" height="440" fill="url(#a)"/><circle cx="455" cy="150" r="54" fill="#fff1d6"/><path d="M0 300q160-110 330-30t310-50v220H0z" fill="#c8553d"/><path d="M0 360q190-80 360-10t280-20v110H0z" fill="#8f3a33"/>`) },
  fjord: { w: 480, h: 640, url: svg(480, 640, `${sky('b', '#9ec7d8', '#e7f0ea')}<rect width="480" height="640" fill="url(#b)"/><path d="M0 330L130 150l90 120 80-90 180 210v250H0z" fill="#4d7387"/><path d="M130 150l34 46-30 20-34-14zM300 180l30 36-34 16-22-20z" fill="#f4f8f8"/><path d="M0 430q240-60 480 0v210H0z" fill="#2c4f61"/><path d="M60 500h130M250 540h160M120 590h220" stroke="#7fa8b8" stroke-width="5" stroke-linecap="round"/>`) },
  night: { w: 640, h: 420, url: svg(640, 420, `${sky('c', '#141a3c', '#4a3f77')}<rect width="640" height="420" fill="url(#c)"/><circle cx="150" cy="110" r="40" fill="#f6edcf"/><circle cx="168" cy="98" r="36" fill="#1b2147"/><g fill="#fff"><circle cx="300" cy="70" r="3"/><circle cx="420" cy="120" r="2"/><circle cx="520" cy="60" r="3"/><circle cx="70" cy="200" r="2"/><circle cx="580" cy="170" r="2"/></g><path d="M0 330l90-60 80 40 120-90 130 110 90-50 130 80v60H0z" fill="#10132b"/><rect x="306" y="300" width="16" height="22" fill="#ffd27a"/>`) },
  leaves: { w: 440, h: 560, url: svg(440, 560, `<rect width="440" height="560" fill="#e9ede1"/><g fill="#3f7156"><path d="M220 520C80 420 60 260 120 150c90 60 130 200 100 370z"/><path d="M220 520c10-160 60-260 180-300 10 130-60 240-180 300z" fill="#5f9270"/><path d="M220 520C150 380 170 180 260 50c60 130 60 330-40 470z" fill="#2c5642"/></g><path d="M222 520C216 360 226 210 258 70" stroke="#87b394" stroke-width="4" fill="none"/>`) },
  poster: { w: 420, h: 520, url: svg(420, 520, `<rect width="420" height="520" fill="#f3e9d8"/><circle cx="210" cy="190" r="130" fill="#d9573f"/><path d="M80 190a130 130 0 0 0 260 0z" fill="#26547c"/><rect x="60" y="370" width="300" height="26" fill="#1f2430"/><rect x="60" y="414" width="190" height="14" fill="#ef9f3b"/><rect x="60" y="440" width="240" height="14" fill="#ef9f3b"/>`) },
  lamp: { w: 420, h: 560, url: svg(420, 560, `<rect width="420" height="560" fill="#2f3a45"/><path d="M120 60h180l70 190H50z" fill="#f4c667"/><path d="M50 250h320l50 310H0z" fill="#f4c667" opacity=".16"/><path d="M210 250v220" stroke="#d8dde2" stroke-width="12"/><rect x="130" y="466" width="160" height="18" rx="9" fill="#d8dde2"/>`) },
};

const DAY = 864e5;
const place = (id: string, x: number, y: number, w: number, name: string): BoardItem => {
  const { w: width, h: height } = DEMO[name]!;
  return { id, type: 'image', x, y, w, h: Math.round((w * height) / width), file: `${name}.png`, source: name === 'fjord' ? 'https://example.org/fjord' : '' };
};
/** A hand-drawn line around an ellipse, not quite closed. */
const ring = (rx: number, ry: number) => Array.from({ length: 46 }, (_, i) => {
  const a = -2 + (i / 45) * 6.6;
  const wobble = 1 + Math.sin(i * 0.7) * 0.02 + i * 0.0012;
  return [rx + Math.cos(a) * rx * wobble, ry + Math.sin(a) * ry * wobble, 0.35 + 0.3 * Math.sin((i / 45) * Math.PI)].map((n) => Math.round(n * 100) / 100);
}).flat();

const demoBoards = (): BoardDoc[] => [
  {
    id: 'demo', name: 'Neues Wohnzimmer', paper: 'glass', createdAt: Date.now() - 9 * DAY, updatedAt: Date.now() - 36e5, preview: '', view: { x: 505, y: 335, zoom: 0.78 },
    items: [
      place('d1', 0, 60, 330, 'dunes'), place('d2', 350, 0, 260, 'leaves'), place('d3', 630, 60, 250, 'lamp'), place('d4', 40, 306, 250, 'poster'),
      { id: 'd5', type: 'text', x: 0, y: 0, w: 0, text: 'Warm, ruhig, viel Holz', color: 'ink', size: 30 },
      { id: 'd6', type: 'sticky', x: 372, y: 372, w: 210, text: 'Sofa ausmessen!\nTür ist nur 82 cm breit', color: 'yellow', size: 21 },
      { id: 'd7', type: 'sticky', x: 912, y: 150, w: 180, text: 'Lampe über den Esstisch?', color: 'pink', size: 20 },
      { id: 'd8', type: 'arrow', x: 905, y: 250, w: -74, h: 26, color: 'red', size: 6, filled: false },
      { id: 'd9', type: 'stroke', x: 80, y: 340, points: ring(84, 84), color: 'blue', size: 7 },
      { id: 'd10', type: 'text', x: 640, y: 440, w: 300, text: 'Farben: Terrakotta an der langen Wand, Rest bleibt weiß.', color: 'ink', size: 22 },
    ],
  },
  {
    id: 'demo2', name: 'Reise in den Norden', paper: 'blueprint', createdAt: Date.now() - 20 * DAY, updatedAt: Date.now() - 2 * DAY, preview: '', view: { x: 360, y: 260, zoom: 0.8 },
    items: [
      place('n1', 0, 0, 300, 'fjord'), place('n2', 340, 0, 400, 'night'),
      { id: 'n3', type: 'rect', x: 340, y: 300, w: 400, h: 100, color: 'yellow', size: 5, filled: true },
      { id: 'n4', type: 'text', x: 366, y: 326, w: 350, text: 'Bergen, dann mit dem Schiff', color: 'ink', size: 26 },
      { id: 'n5', type: 'ellipse', x: 60, y: 90, w: 130, h: 90, color: 'orange', size: 6, filled: false },
    ],
  },
  {
    id: 'demo3', name: 'Skizzen', paper: 'dots', createdAt: Date.now() - 40 * DAY, updatedAt: Date.now() - 12 * DAY, preview: '', view: { x: 200, y: 130, zoom: 1 },
    items: [
      { id: 's1', type: 'stroke', x: 0, y: 0, points: ring(90, 90), color: 'red', size: 14 }, { id: 's2', type: 'stroke', x: 120, y: 40, points: ring(100, 60), color: 'blue', size: 9 },
      { id: 's3', type: 'arrow', x: 340, y: 110, w: 120, h: -50, color: 'ink', size: 6, filled: false }, { id: 's4', type: 'text', x: 470, y: 30, w: 0, text: 'Logo?', color: 'violet', size: 44 },
    ],
  },
];

export function boardMock(
  emit: Emit,
  empty: boolean,
): Handlers<
  | 'board_list' | 'board_load' | 'board_save' | 'board_delete' | 'board_inbox' | 'board_image_add' | 'board_image_url' | 'board_image_save'
  | 'board_image_copy' | 'board_image_cutout' | 'board_image_enlarge' | 'board_export' | 'web_open'
> {
  const boards = new Map((empty ? [] : demoBoards()).map((doc) => [doc.id, doc]));
  const pictures = new Map(Object.entries(DEMO).map(([name, { url }]) => [`${name}.png`, url]));
  const names = Object.keys(DEMO);
  let inbox: BoardImage[] = [];
  let added = 0;

  const measure = (url: string) =>
    new Promise<{ width: number; height: number }>((done, fail) => {
      const image = new Image();
      image.onload = () => done({ width: image.naturalWidth, height: image.naturalHeight });
      image.onerror = () => fail(new Error('this is not a picture that can be read'));
      image.src = url;
    });
  /** The browser only knows the names of dropped files, so they become pictures of the demo. */
  async function add(data: string | undefined, source: string): Promise<BoardImage> {
    const url = data ?? DEMO[names[added++ % names.length]!]!.url;
    const file = `${crypto.randomUUID()}.png`;
    const size = await measure(url);
    pictures.set(file, url);
    return { file, ...size, source };
  }
  const later = <T>(ms: number, work: () => T) => new Promise<T>((done) => setTimeout(() => done(work()), ms));
  const again = (file: string, scale: number) =>
    later(2200, async () => {
      const { width, height, ...image } = await add(pictures.get(file), '');
      return { ...image, width: width * scale, height: height * scale };
    }).then((image) => image);

  /** The app draws this when a board is saved. The boards of the demo never were. */
  async function preview(doc: BoardDoc): Promise<string> {
    const [{ drawPreview }, { paperStyle }, { fontOf }, { app }] = await Promise.all([
      import('../../views/hub/pages/board/draw'), import('../../views/hub/pages/board/ink'), import('../../views/hub/pages/board/text'), import('../state/app.svelte'),
    ]);
    await document.fonts?.load(fontOf(20));
    const images = new Map<string, HTMLImageElement>();
    for (const item of doc.items) {
      if (item.type !== 'image') continue;
      const image = new Image();
      image.src = pictures.get(item.file) ?? '';
      await image.decode().then(() => images.set(item.id, image), () => undefined);
    }
    const palette: Palette = app.settings.appearance.palette;
    return drawPreview(doc.items, paperStyle(doc.paper, palette), ({ id }) => images.get(id)) ?? '';
  }
  const infoOf = ({ id, name, paper, createdAt, updatedAt, preview: picture }: BoardDoc): BoardInfo => ({ id, name, paper, createdAt, updatedAt, preview: picture });

  return {
    board_list: async () => {
      for (const doc of boards.values()) if (!doc.preview && doc.items.length) doc.preview = await preview(doc).catch(() => '');
      return [...boards.values()].sort((a, b) => b.updatedAt - a.updatedAt).map(infoOf);
    },
    board_load: ({ id }) => {
      const doc = boards.get(id);
      if (!doc) throw new Error(`not found: ${id}`);
      return structuredClone(doc);
    },
    board_save: ({ doc }) => {
      const saved = { ...structuredClone(doc), id: doc.id || crypto.randomUUID(), createdAt: doc.createdAt || Date.now(), updatedAt: Date.now() };
      boards.set(saved.id, saved);
      emit('boards', null);
      return infoOf(saved);
    },
    board_delete: ({ id }) => {
      boards.delete(id);
      emit('boards', null);
    },
    board_inbox: () => inbox.splice(0),
    board_image_add: ({ data, source }) => add(data, source),
    board_image_url: ({ file }) => {
      const url = pictures.get(file);
      if (!url) throw new Error(`not found: ${file}`);
      return url;
    },
    board_image_save: () => null,
    board_image_copy: () => {},
    board_image_cutout: ({ file }) => again(file, 1),
    board_image_enlarge: ({ file }) => again(file, 2),
    board_export: () => null,
    // The demo has no second window. A moment later a picture arrives, as if someone had chosen it there.
    web_open: ({ url }) =>
      void later(1200, async () => {
        inbox = [...inbox, await add(undefined, url)];
        emit('board:inbox', null);
      }),
  };
}
