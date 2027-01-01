import type { CallState } from '../types';
import type { Emit, Handlers } from './features';

/** `?call=<name>` starts with a call of that program. */
export function islandMock(emit: Emit, _empty: boolean): Handlers<'call_state' | 'call_mute'> {
  const name = new URLSearchParams(typeof location === 'undefined' ? '' : location.search).get('call');
  const call: CallState = name === null
    ? { active: false, name: '', exe: '', since: 0, muted: false }
    : { active: true, name: name || 'Discord', exe: `C:\\Apps\\${name || 'Discord'}.exe`, since: Date.now() - 754_000, muted: false };
  return {
    call_state: () => ({ ...call }),
    call_mute: ({ muted }) => {
      call.muted = muted;
      emit('call', { ...call });
    },
  };
}
