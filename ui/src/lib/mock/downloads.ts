import type { Download, DownloadInfo, DownloadTools } from '../types';
import type { Emit, Handlers } from './features';

const FOLDER = 'C:\\Users\\Demo\\Videos\\NobleDesktop';
const later = <T>(value: T, ms: number) => new Promise<T>((done) => setTimeout(() => done(value), ms));

const sample: Download = { id: '', url: '', title: '', quality: 'best', state: 'waiting', progress: 0, bytesPerSec: 0, etaSec: 0, path: '', error: '', startedAt: 0 };
const samples: Partial<Download>[] = [
  { title: 'Langsamer Morgen am See', quality: '1080', state: 'running', progress: 0.38, bytesPerSec: 12.4e6, etaSec: 74 },
  { title: 'Drohnenflug über die Dünen', state: 'converting', progress: 0.62, etaSec: 210 },
  { title: 'Werkstattgespräch, Folge 12', quality: 'audio' },
  { title: 'Brot backen ohne Hefe', quality: '720', state: 'failed', error: 'offline' },
  { title: 'Lampe aus Birkenholz bauen', quality: '1080', state: 'done', progress: 1, path: `${FOLDER}\\Lampe aus Birkenholz bauen.mp4` },
  { title: 'Regen auf dem Zeltdach', quality: 'audio', state: 'done', progress: 1, path: `${FOLDER}\\Regen auf dem Zeltdach.m4a` },
];

const info: DownloadInfo = {
  url: '', title: 'Mit dem Nachtzug nach Norden', uploader: 'Fernweh im Fenster', site: 'video.example', durationSec: 1512, live: false, audioOnly: false,
  heights: [2160, 1440, 1080, 720, 360], h264Heights: [1080, 720, 360],
};

/**
 * A link with the code of a problem in it, such as `https://a.example/login`, fails that way.
 * `/sound` has no picture and `/file` hides its formats.
 */
export function downloadsMock(
  emit: Emit,
  empty: boolean,
): Handlers<'dl_tools' | 'dl_install' | 'dl_probe' | 'dl_start' | 'dl_cancel' | 'dl_list' | 'dl_clear'> {
  let tools: DownloadTools = { ytdlp: empty ? '' : '2026.12.12', ffmpeg: !empty, winget: true };
  let list: Download[] = empty ? [] : samples.map((s, i) => ({ ...sample, id: `sample${i}`, url: `https://video.example/${i}`, startedAt: Date.now() - i * 6e5, ...s }));
  let clock: ReturnType<typeof setInterval> | undefined;

  const step = (d: Download): Download => {
    if (d.state !== 'running') return d;
    const progress = d.progress + 0.02;
    if (progress < 1) return { ...d, progress, bytesPerSec: 12e6, etaSec: Math.round((1 - progress) * 25) };
    return { ...d, state: 'done', progress: 1, bytesPerSec: 0, etaSec: 0, path: `${FOLDER}\\${d.title}.${d.quality === 'audio' ? 'm4a' : 'mp4'}` };
  };
  const tick = () => {
    list = list.map(step);
    const free = 2 - list.filter((d) => ['running', 'converting'].includes(d.state)).length;
    const next = list.filter((d) => d.state === 'waiting').slice(-1);
    if (free > 0 && next[0]) list = list.map((d) => (d === next[0] ? { ...d, state: 'running' } : d));
    emit('downloads', list);
    if (!list.some((d) => d.state === 'running')) {
      clearInterval(clock);
      clock = undefined;
    }
  };
  const run = () => (clock ??= setInterval(tick, 500));

  return {
    dl_tools: () => ({ ...tools }),
    dl_install: async () => {
      await later(null, 1500);
      tools = { ...tools, ytdlp: '2026.12.12', ffmpeg: true };
    },
    dl_probe: async ({ url }) => {
      await later(null, 900);
      const kind = new URL(url).pathname.slice(1);
      if (kind === 'sound') return { ...info, url, audioOnly: true, heights: [], h264Heights: [] };
      if (kind === 'file') return { ...info, url, title: 'clip', uploader: '', durationSec: 0, heights: [], h264Heights: [] };
      if (/^[a-z]+$/.test(kind) && kind !== 'v') throw new Error(kind);
      return { ...info, url };
    },
    dl_start: ({ info: { url, title }, quality }) => {
      const download: Download = { ...sample, id: crypto.randomUUID(), url, title, quality, startedAt: Date.now() };
      list = [download, ...list.filter((d) => d.url !== url || d.quality !== quality || !['failed', 'cancelled'].includes(d.state))];
      emit('downloads', list);
      run();
      return download;
    },
    dl_cancel: ({ id }) => {
      list = list.map((d) => (d.id === id ? { ...d, state: 'cancelled', progress: 0, bytesPerSec: 0, etaSec: 0 } : d));
      emit('downloads', list);
    },
    dl_list: () => {
      if (list.some((d) => d.state === 'running')) run();
      return structuredClone(list);
    },
    dl_clear: () => {
      list = list.filter((d) => ['waiting', 'running', 'converting'].includes(d.state));
      emit('downloads', list);
    },
  };
}
