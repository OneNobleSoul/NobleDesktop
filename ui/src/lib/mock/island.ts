import type { CallState } from '../types';
import type { Emit, Handlers } from './features';

/** `?call=<name>` starts with a call of that program. */
export function islandMock(_emit: Emit, _empty: boolean): Handlers<'call_state'> {
  const name = new URLSearchParams(typeof location === 'undefined' ? '' : location.search).get('call');
  const call: CallState = name === null
    ? { active: false, name: '', exe: '', since: 0 }
    : { active: true, name: name || 'Discord', exe: `C:\\Apps\\${name || 'Discord'}.exe`, since: Date.now() - 754_000 };
  return { call_state: () => ({ ...call }) };
}
