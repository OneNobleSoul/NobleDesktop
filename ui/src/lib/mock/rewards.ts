import type { RewardsState } from '../types';
import type { Emit, Handlers } from './features';
import { param } from './tools';

/** As in crates/noble-core/src/rewards.rs. */
const unlocks: RewardsState['unlocks'] = [
  { id: 'beret', at: 5 }, { id: 'tennis', at: 15 }, { id: 'propeller', at: 30 }, { id: 'pirate', at: 50 }, { id: 'mouse', at: 75 }, { id: 'medal', at: 105 }, { id: 'graduate', at: 140 },
];

/** `?rewards=48` has earned that many treats, `loading` never answers and `error` fails. */
export function rewardsMock(_emit: Emit, empty: boolean): Handlers<'rewards_state'> {
  const mode = param('rewards');
  return {
    rewards_state: () => {
      if (mode === 'loading') return new Promise<RewardsState>(() => {});
      if (mode === 'error') throw new Error('access denied');
      return { total: mode ? Number(mode) || 0 : empty ? 0 : 37, unlocks: structuredClone(unlocks), gained: 0, fresh: [] };
    },
  };
}
