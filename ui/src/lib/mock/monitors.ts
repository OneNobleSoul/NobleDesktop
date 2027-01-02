// The screens of the browser preview. With `?monitors=2` there is a second one to the right, where nobody sees it.
import { hasDock } from '../tools/screens';
import type { Env, Rect, Settings } from '../types';
import { param } from './tools';

export const hasSecond = (): boolean => param('monitors') === '2';

/** The strip of a dock stays free for our own views, also below a dock that floats. */
export function screens(settings: Settings): Pick<Env, 'monitors' | 'workAreas'> {
  const { edge, iconSize } = settings.appearance.dock;
  const workAreas = (hasSecond() ? [0, innerWidth] : [0]).map((x): Rect => ({ x, y: 0, w: innerWidth, h: innerHeight }));
  const monitors = workAreas.map(({ x, y, w, h }, index) => {
    const strip = hasDock(settings, index, workAreas.length) && !settings.dock.autohide ? iconSize + 28 : 0;
    const across = edge === 'left' || edge === 'right';
    return {
      index, name: index ? `Demo ${index + 1}` : 'Demo', x, y, width: w, height: h, scale: devicePixelRatio, primary: index === 0,
      workX: x + (edge === 'left' ? strip : 0), workY: y + (edge === 'top' ? strip : 0),
      workWidth: w - (across ? strip : 0), workHeight: h - (across ? 0 : strip),
    };
  });
  return { monitors, workAreas };
}
