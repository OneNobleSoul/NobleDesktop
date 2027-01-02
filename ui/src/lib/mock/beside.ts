import type { BesideState } from '../types';
import type { Emit, Handlers } from './features';
import { hasSecond } from './monitors';
import { later, param } from './tools';

/** With `?beside=game` the view for a second screen is open for a game, with `hand` the user has opened it, and `waits` has no free screen. */
export function besideMock(emit: Emit, _empty: boolean): Handlers<'beside_state' | 'beside_show'> {
  const mode = param('beside');
  const at = hasSecond() ? 1 : 0;
  let state: BesideState = { monitor: ['game', 'hand'].includes(mode) ? at : null, byHand: ['hand', 'waits'].includes(mode) };
  return {
    beside_state: () => ({ ...state }),
    beside_show: ({ on }) => {
      state = { monitor: on ? at : null, byHand: on };
      void later(state, 300).then((now) => emit('beside', now));
    },
  };
}
