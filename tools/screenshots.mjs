// Pictures for the README, taken from the preview in the browser with sample data.
//   npm run dev     (in another terminal)
//   npx --package=playwright node tools/screenshots.mjs
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)('playwright');
const pictures = [
  ['desktop', 'view=preview&windows=0'],
  ['papierwerk', 'view=preview&windows=0&look=papierwerk'],
  ['looks', 'view=hub&page=looks'],
];

const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
await Promise.all(
  pictures.map(async ([name, query]) => {
    const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 2, locale: 'de-DE' });
    await page.goto(`http://localhost:1420/?${query}`);
    await page.waitForTimeout(12000);
    await page.screenshot({ path: `docs/bilder/${name}.jpg`, type: 'jpeg', quality: 82 });
  }),
);
await browser.close();
