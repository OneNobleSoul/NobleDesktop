// The companion in the browser. With &monitors=2 it visits the second screen and comes back after a few seconds.
// A second animal that lives apart moves for good.
import type { CompanionPlace } from '../types';
import type { Emit, Handlers } from './features';
import { hasSecond } from './monitors';

const VISIT_MS = 4000;

export function companionMock(emit: Emit, _empty: boolean): Handlers<'companion_place' | 'companion_go' | 'companion_carry' | 'companion_do' | 'companion_nap' | 'companion_front'> {
  let monitor = 0;
  const here = (place: Omit<CompanionPlace, 'monitor'>) => emit('companion:here', { monitor, ...place });
  return {
    companion_place: () => ({ monitor, arrival: null }),
    companion_go: async ({ to, arrival }) => {
      if (!hasSecond() || to > 1) return false;
      if (arrival.who === 'second') {
        const { patch } = await import('../state/app.svelte');
        here({ arrival: null, second: arrival });
        patch({ companion: { second: { monitor: to } } });
        return true;
      }
      monitor = to;
      here({ arrival });
      setTimeout(() => {
        monitor = 0;
        here({ arrival: { side: 'right' } });
      }, VISIT_MS);
      return true;
    },
    companion_carry: () => {},
    companion_nap: () => {},
    companion_front: () => {},
    companion_do: ({ act }) => emit('companion:do', act),
  };
}
