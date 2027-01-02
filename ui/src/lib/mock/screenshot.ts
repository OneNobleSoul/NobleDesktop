import type { ShotInfo } from '../types';
import type { Emit, Handlers } from './features';
import { later, param } from './tools';

/** A dark terminal and a bright form, so marks can be tried on both. */
function sample(width: number, height: number): string {
  const canvas = Object.assign(document.createElement('canvas'), { width, height });
  const c = canvas.getContext('2d');
  if (!c) return '';
  const s = width / 1280;
  const box = (x: number, y: number, w: number, h: number, color: string) => {
    c.fillStyle = color;
    c.fillRect(x * s, y * s, w * s, h * s);
  };
  const write = (text: string, x: number, y: number, color: string, font: string) => {
    c.fillStyle = color;
    c.font = font.replace(/\d+/, (n) => String(Number(n) * s));
    c.fillText(text, x * s, y * s);
  };
  box(0, 0, 1280, 800, '#3d5a73');
  box(40, 50, 700, 480, '#10151c');
  box(40, 50, 700, 34, '#252d38');
  write('Terminal', 56, 73, '#c9d4e0', '15px sans-serif');
  ['$ ssh mira@192.0.2.24', 'Welcome to werkstatt', '$ nmap -sV scanme.example.org', '22/tcp   open  ssh', '80/tcp   open  http', '443/tcp  open  https', '$ export TOKEN=kr3ide-77-Fenster', '$'].forEach((line, i) =>
    write(line, 60, 124 + i * 34, line.startsWith('$') ? '#8fe3b0' : '#d7dee8', '19px monospace'));
  box(620, 260, 600, 470, '#f7f8fa');
  write('Konto', 656, 314, '#1d2430', '28px sans-serif');
  [['Name', 'Mira Beispiel'], ['E-Mail', 'mira@example.org'], ['IBAN', 'DE00 0000 0000 0000 0000 00'], ['Telefon', '+49 30 00000000']].forEach(([label, value], i) => {
    write(label!, 656, 362 + i * 84, '#667085', '15px sans-serif');
    box(656, 374 + i * 84, 528, 42, '#e6e9ef');
    write(value!, 670, 402 + i * 84, '#1d2430', '18px sans-serif');
  });
  return canvas.toDataURL('image/png');
}

/** `?shot=loading` never answers, `gone` has no picture any more, `error` can neither copy nor save, `large` is a 4K screen. */
export function screenshotMock(_emit: Emit, _empty: boolean): Handlers<'screenshot' | 'shot_open' | 'shot_copy' | 'shot_save' | 'shot_unsaved'> {
  const mode = param('shot');
  const done = <T>(value: T): Promise<T> => {
    if (mode === 'error') throw new Error('the picture arrived damaged');
    return later(value, 300);
  };
  return {
    screenshot: () => {},
    shot_open: () => {
      if (mode === 'loading') return new Promise<ShotInfo>(() => {});
      if (mode === 'gone') throw new Error('the picture is gone');
      const [width, height] = mode === 'large' ? [3840, 2400] : [1280, 800];
      return { url: sample(width!, height!), width: width!, height: height!, scale: mode === 'large' ? 1.5 : 1 };
    },
    shot_copy: () => done(undefined),
    shot_save: () => done('C:\\Users\\Demo\\Pictures\\NobleDesktop\\Bildschirmfoto 2027-01-02 14-05-09.png'),
    shot_unsaved: () => {},
  };
}
