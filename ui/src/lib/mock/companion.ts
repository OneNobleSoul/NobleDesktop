// The companion in the browser. With &monitors=2 there is a second screen to the right, where nobody sees it:
// it visits that one and comes back after a few seconds.
import type { Arrival, MonitorInfo } from '../types';
import type { Emit, Handlers } from './features';
import { param } from './tools';

const VISIT_MS = 4000;
const hasSecond = (): boolean => param('monitors') === '2';

/** The screens beside the one of the preview. */
export const moreMonitors = (first: MonitorInfo): MonitorInfo[] =>
  hasSecond() ? [{ ...first, index: 1, name: 'Demo 2', x: first.x + first.width, primary: false, workX: first.x + first.width, workY: first.y, workWidth: first.width, workHeight: first.height }] : [];

export function companionMock(emit: Emit, _empty: boolean): Handlers<'companion_place' | 'companion_go' | 'companion_carry' | 'companion_do' | 'companion_nap' | 'companion_front'> {
  const here = (monitor: number, arrival: Arrival) => emit('companion:here', { monitor, arrival });
  return {
    companion_place: () => ({ monitor: 0, arrival: null }),
    companion_go: ({ to, arrival }) => {
      if (!hasSecond() || to !== 1) return false;
      here(to, arrival);
      setTimeout(() => here(0, { side: 'right' }), VISIT_MS);
      return true;
    },
    companion_carry: () => {},
    companion_nap: () => {},
    companion_front: () => {},
    companion_do: ({ act }) => emit('companion:do', act),
  };
}
