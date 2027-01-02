// The companion in the browser. With &monitors=2 it visits the second screen and comes back after a few seconds.
import type { Arrival } from '../types';
import type { Emit, Handlers } from './features';
import { hasSecond } from './monitors';

const VISIT_MS = 4000;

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
