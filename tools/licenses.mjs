// Collects the licenses of everything that ends up in the installer.
//   node tools/licenses.mjs          writes THIRD_PARTY.md and src-tauri/licenses/THIRD_PARTY_LICENSES.txt
//   node tools/licenses.mjs --check  fails when a license is not on the list below
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const ALLOWED = ['MIT', 'MIT-0', 'Apache-2.0', 'BSD-2-Clause', 'BSD-3-Clause', '0BSD', 'ISC', 'Zlib', 'Unicode-3.0', 'Unlicense', 'CC0-1.0', 'BSL-1.0', 'MPL-2.0', 'OFL-1.1'];
const TARGET = 'x86_64-pc-windows-msvc';
const cargo = (...args) => execFileSync('cargo', args, { encoding: 'utf8', maxBuffer: 1 << 28 });

/** True when the expression can be fulfilled with allowed licenses only. */
function allowed(expression) {
  const text = expression.replaceAll('/', ' OR ').replace(/[()]/g, ' ');
  const one = (id) => ALLOWED.includes(id.trim().replace(/ WITH .*/, ''));
  return text.split(' AND ').every((part) => part.split(' OR ').some(one));
}

function texts(dir) {
  return readdirSync(dir)
    .filter((name) => /^(licen[sc]e|copying|unlicense|notice)/i.test(name) && !/\.(rs|toml)$/i.test(name))
    .flatMap((name) => { try { return [readFileSync(join(dir, name), 'utf8').replace(/\r/g, '').trim()]; } catch { return []; } });
}

function rust() {
  const used = new Set(cargo('tree', '-p', 'nobledesktop', '--target', TARGET, '-e', 'normal', '--prefix', 'none', '-f', '{p}').split('\n').map((l) => l.split(' ').slice(0, 2).join(' ')));
  return JSON.parse(cargo('metadata', '--format-version', '1', '--filter-platform', TARGET))
    .packages.filter((p) => p.source && used.has(`${p.name} v${p.version}`))
    .map((p) => ({ name: p.name, version: p.version, license: p.license ?? '', url: p.repository ?? '', texts: texts(dirname(p.manifest_path)), kind: 'Rust' }));
}

function node() {
  const { dependencies } = JSON.parse(readFileSync('package.json', 'utf8'));
  return [...Object.keys(dependencies), 'svelte'].map((name) => {
    const dir = join('node_modules', name);
    const p = JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8'));
    const url = (typeof p.repository === 'string' ? p.repository : p.repository?.url ?? '').replace(/^git\+/, '').replace(/\.git$/, '');
    return { name, version: p.version, license: p.license, url, texts: texts(dir), kind: name.startsWith('@fontsource') ? 'Schrift' : 'Oberfläche' };
  });
}

/** The network that finds the subject of a picture. It is part of the program file. */
function models() {
  const dir = 'src-tauri/models';
  return [{ name: 'U2-Netp', version: 'rembg v0.0.0', license: 'Apache-2.0', url: 'https://github.com/xuebinqin/U-2-Net', texts: [readFileSync(join(dir, 'u2netp.LICENSE.txt'), 'utf8').trim()], kind: 'Modell' }];
}

const packages = [...node(), ...rust(), ...models()].sort((a, b) => a.kind.localeCompare(b.kind) || a.name.localeCompare(b.name));
const refused = packages.filter((p) => !allowed(p.license));
if (refused.length) {
  console.error('Lizenz prüfen:', refused.map((p) => `${p.name} (${p.license || 'keine Angabe'})`).join(', '));
  process.exit(1);
}
if (process.argv.includes('--check')) process.exit(0);

const byText = new Map();
for (const p of packages) for (const text of p.texts) byText.set(text, [...(byText.get(text) ?? []), `${p.name} ${p.version}`]);
const missing = packages.filter((p) => !p.texts.length);
const line = '='.repeat(80);
const file = 'src-tauri/licenses/THIRD_PARTY_LICENSES.txt';
if (!existsSync(dirname(file))) mkdirSync(dirname(file));
writeFileSync(file, `${[
  'NobleDesktop contains the following software, fonts and one trained network.',
  ...[...byText].map(([text, names]) => `${line}\n${names.join(', ')}\n${line}\n\n${text}`),
  ...(missing.length ? [`${line}\nPackages without a license file of their own\n${line}\n\n${missing.map((p) => `${p.name} ${p.version}: ${p.license} ${p.url}`).join('\n')}`] : []),
].join('\n\n')}\n`);

const table = (kind) => packages.filter((p) => p.kind === kind).map((p) => `| ${p.url.startsWith('http') ? `[${p.name}](${p.url})` : p.name} | ${p.version} | ${p.license} |`).join('\n');
writeFileSync('THIRD_PARTY.md', `# Lizenzen der Bestandteile

Erzeugt mit \`node tools/licenses.mjs\`. Die vollständigen Texte stehen in
[${file}](${file}) und liegen der installierten App bei.

${Object.entries({ Schrift: 'Schriften', Oberfläche: 'Oberfläche', Modell: 'Modell zum Freistellen', Rust: 'Rust' }).map(([kind, title]) => `## ${title}\n\n| Name | Version | Lizenz |\n| --- | --- | --- |\n${table(kind)}`).join('\n\n')}
`);
console.log(`${packages.length} Pakete, ${byText.size} Lizenztexte, ${missing.length} ohne eigene Datei`);
