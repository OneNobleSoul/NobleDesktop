import type { Download } from '../types';
import type { Emit, Handlers } from './features';

export function downloadsMock(
  emit: Emit,
  empty: boolean,
): Handlers<'dl_tools' | 'dl_install' | 'dl_probe' | 'dl_start' | 'dl_cancel' | 'dl_list' | 'dl_clear'> {
  let list: Download[] = [];
  const change = (id: string, patch: Partial<Download>) => {
    list = list.map((d) => (d.id === id ? { ...d, ...patch } : d));
    emit('downloads', list);
  };
  return {
    dl_tools: () => ({ ytdlp: empty ? '' : '2026.12.01', ffmpeg: !empty, winget: true }),
    dl_install: () => {},
    dl_probe: ({ url }) => ({ url, title: 'Langsamer Morgen am See', uploader: 'Demo-Kanal', site: 'Vimeo', durationSec: 252, heights: [2160, 1440, 1080, 720], live: false }),
    dl_start: ({ info, quality }) => {
      const download: Download = {
        id: crypto.randomUUID(), url: info.url, title: info.title, quality, state: 'running', progress: 0, bytesPerSec: 12e6, etaSec: 8, path: '', error: '', startedAt: Date.now(),
      };
      list = [download, ...list];
      emit('downloads', list);
      let progress = 0;
      const tick = setInterval(() => {
        const now = list.find((d) => d.id === download.id);
        if (now?.state !== 'running') return clearInterval(tick);
        progress += 0.05;
        if (progress < 1) return change(download.id, { progress, etaSec: Math.round((1 - progress) * 8) });
        clearInterval(tick);
        change(download.id, { state: 'done', progress: 1, etaSec: 0, path: `C:\\Users\\Demo\\Videos\\NobleDesktop\\${info.title}.mp4` });
      }, 400);
      return download;
    },
    dl_cancel: ({ id }) => change(id, { state: 'cancelled' }),
    dl_list: () => structuredClone(list),
    dl_clear: () => {
      list = list.filter((d) => ['waiting', 'running', 'converting'].includes(d.state));
      emit('downloads', list);
    },
  };
}
