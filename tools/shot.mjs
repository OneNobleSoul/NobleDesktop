// Screenshots of the browser demo. Needs a running `npm run dev`.
// node tools/shot.mjs <out.png> "<query string>" [width] [height] [waitMs] [js to evaluate before the shot]
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const { chromium } = (() => {
  try {
    return require('playwright');
  } catch {
    return require(`${process.env.PLAYWRIGHT_DIR ?? '/opt/node22/lib/node_modules'}/playwright`);
  }
})();

const [out, query = 'view=hub', width = '1280', height = '800', wait = '1200', js = ''] = process.argv.slice(2);
const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
const page = await browser.newPage({ viewport: { width: +width, height: +height }, locale: process.env.SHOT_LOCALE ?? 'de-DE' });
const problems = [];
page.on('console', (m) => ['error', 'warning'].includes(m.type()) && problems.push(`${m.type()}: ${m.text()}`));
page.on('pageerror', (e) => problems.push(`pageerror: ${e.message}`));
await page.goto(`${process.env.SHOT_URL ?? 'http://localhost:1420'}/?${query}`);
await page.waitForTimeout(+wait);
if (js) {
  await page.evaluate(js);
  await page.waitForTimeout(600);
}
await page.screenshot({ path: out });
await browser.close();
if (problems.length) console.log([...new Set(problems)].slice(0, 20).join('\n'));
console.log(`saved ${out}`);
