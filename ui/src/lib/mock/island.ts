import type { CallState } from '../types';
import type { Emit, Handlers } from './features';

export function islandMock(_emit: Emit, _empty: boolean): Handlers<'call_state'> {
  const call: CallState = { active: false, name: '', exe: '', since: 0 };
  return { call_state: () => ({ ...call }) };
}
