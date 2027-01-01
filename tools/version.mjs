// Version of a release.
//   node tools/version.mjs next [tag ...]   prints the version that follows the released tags
//   node tools/version.mjs set 0.2.0        writes it to package.json and Cargo.toml
// `set` is for the build server. By hand only the two files are raised, and only for a bigger step.
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const parse = (text) => /^v?(\d+)\.(\d+)\.(\d+)$/.exec(text)?.slice(1).map(Number);
const compare = (a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];

/** The version in the repository when it is new, otherwise the last released one with the last number raised. */
export function next(current, tags) {
  const own = parse(current);
  if (!own) throw new Error(`not a version: ${current}`);
  const last = tags.map(parse).filter(Boolean).sort(compare).at(-1);
  return (!last || compare(own, last) > 0 ? own : [last[0], last[1], last[2] + 1]).join('.');
}

function replaceOnce(file, pattern, version) {
  const old = readFileSync(file, 'utf8');
  if (!pattern.test(old)) throw new Error(`no version in ${file}`);
  writeFileSync(file, old.replace(pattern, `$1${version}$2`));
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const [task, ...args] = process.argv.slice(2);
  if (task === 'next') {
    console.log(next(JSON.parse(readFileSync('package.json', 'utf8')).version, args));
  } else if (task === 'set' && parse(args[0] ?? '')) {
    replaceOnce('package.json', /^( {2}"version": ")[^"]+(")/m, args[0]);
    replaceOnce('Cargo.toml', /^(version = ")[^"]+(")/m, args[0]);
  } else {
    console.error('usage: node tools/version.mjs next [tag ...] | set <x.y.z>');
    process.exit(2);
  }
}
