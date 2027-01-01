// The card that other sites show for a link to the repository: one desktop that runs through four looks.
// What matters stays 80 pixels away from the edges, as GitHub recommends. It takes pictures of up to 1 MB.
//   npm run dev     (in another terminal)
//   npx --package=playwright node docs/bilder/karte.mjs
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)('playwright');
const size = { width: 1280, height: 640 };
const address = process.env.NOBLE_PREVIEW ?? 'http://localhost:1420';
/** Lifts the dock out of the edge that may be cut off. */
const LIFT = 76;
/** How far the cuts between the looks lean over, in pixels for each pixel of height. */
const SLANT = 0.2;
/** Where a look begins and its animal stands, both at the height of the dock. */
const looks = [
  { id: 'nordlicht', from: -200, animal: 470 },
  { id: 'kirschgarten', from: 612, animal: 715 },
  { id: 'rootshell', from: 838, animal: 905 },
  { id: 'papierwerk', from: 992, animal: 1085 },
];
const DOCK = 524;
const cards = [
  { file: 'karte', text: 'Live-Hintergründe, Widgets, Dock<br>und ein Begleiter für Windows' },
  { file: 'karte.en', text: 'Live wallpapers, widgets, a dock<br>and a companion for Windows' },
];

const data = (path, type) => `data:${type};base64,${readFileSync(path, 'base64')}`;
const font = (name) => data(`node_modules/@fontsource-variable/${name}/files/${name}-latin-wght-normal.woff2`, 'font/woff2');

const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
const open = (scale) => browser.newPage({ viewport: size, deviceScaleFactor: scale, locale: 'de-DE' });

async function picture({ id, animal }) {
  const page = await open(2);
  const set = { modules: { widgets: false, island: false }, appearance: { dock: { edge: 'bottom', iconSize: 44 } } };
  await page.goto(`${address}/?view=preview&windows=0&icons=0&look=${id}&set=${encodeURIComponent(JSON.stringify(set))}`);
  await page.waitForTimeout(10000);
  await page.evaluate(
    ([lift, x]) => {
      document.querySelector('.dock-layer').style.transform = `translateY(${-lift}px)`;
      const companion = document.querySelector('svg[data-pose]');
      const { left, width } = companion.getBoundingClientRect();
      companion.style.transform = `translate(${x - left - width / 2}px, ${-lift}px)`;
    },
    [LIFT, animal],
  );
  const image = await page.screenshot();
  await page.close();
  return `data:image/png;base64,${image.toString('base64')}`;
}

const pictures = await Promise.all(looks.map(picture));
const edge = (at, y) => `${at + (DOCK - y) * SLANT}px ${y}px`;
const layers = looks.map(({ from }, i) => {
  const shape = `polygon(${edge(from, 0)}, 1500px 0, 1500px 640px, ${edge(from, 640)})`;
  return `<img src="${pictures[i]}" style="clip-path: ${shape}">`;
});

const card = await open(1);
await card.setContent(`<!doctype html><style>
  @font-face { font-family: Display; src: url(${font('bricolage-grotesque')}); font-weight: 200 800; }
  @font-face { font-family: Text; src: url(${font('hanken-grotesk')}); font-weight: 100 900; }
  body { margin: 0; width: 1280px; height: 640px; position: relative; overflow: hidden; color: #f2f5ff; }
  img { position: absolute; width: 1280px; height: 640px; }
  .shade { position: absolute; inset: 0; background: linear-gradient(100deg, rgb(9 12 38 / 0.82) 15%, rgb(9 12 38 / 0) 54%); clip-path: polygon(0 0, ${edge(612, 0)}, ${edge(612, 640)}, 0 640px); mask: linear-gradient(#000 370px, transparent 430px); }
  header { position: absolute; left: 80px; top: 92px; }
  header svg { display: block; width: 76px; }
  h1 { margin: 28px 0 0 -3px; font: 700 80px/1 Display; letter-spacing: -0.025em; }
  p { margin: 20px 0 0; font: 500 32px/1.32 Text; }
</style>${layers[0]}<div class="shade"></div>${layers.slice(1).join('')}
<header>${readFileSync('src-tauri/icons/icon.svg', 'utf8')}<h1>NobleDesktop</h1><p></p></header>`);
await card.evaluate(() => Promise.all([document.fonts.ready, ...[...document.images].map((image) => image.decode())]));
for (const { file, text } of cards) {
  await card.evaluate((html) => (document.querySelector('p').innerHTML = html), text);
  await card.screenshot({ path: `docs/bilder/${file}.jpg`, type: 'jpeg', quality: 92 });
}
await browser.close();
