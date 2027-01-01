import type { FocusMode, FocusState, Settings } from '$lib/types';

export interface PlanBlock { kind: 'work' | 'break' | 'longBreak'; minutes: number }

/** Whole session of a mode as a row of blocks. */
export function sessionPlan(mode: FocusMode, f: Settings['focus']): PlanBlock[] {
  if (mode === 'deep') return [{ kind: 'work', minutes: f.deepMin }, { kind: 'longBreak', minutes: f.longBreakMin }];
  const [work, rest] = mode === 'sprint' ? [f.sprintMin, f.sprintBreakMin] : [f.workMin, f.breakMin];
  return Array.from({ length: Math.max(1, f.rounds) }, (_, i): PlanBlock[] => {
    const last = i === Math.max(1, f.rounds) - 1;
    return [{ kind: 'work', minutes: work }, last ? { kind: 'longBreak', minutes: f.longBreakMin } : { kind: 'break', minutes: rest }];
  }).flat();
}

/** Block that runs now, or -1 when nothing runs. */
export function currentBlock(plan: readonly PlanBlock[], state: Pick<FocusState, 'phase' | 'round'>): number {
  if (state.phase === 'idle') return -1;
  if (state.phase === 'longBreak') return plan.length - 1;
  const index = (Math.max(1, state.round) - 1) * 2 + (state.phase === 'break' ? 1 : 0);
  return Math.min(index, plan.length - 1);
}

export const remaining = (state: Pick<FocusState, 'running' | 'endsAt' | 'remainingMs'>, now: number): number =>
  Math.max(0, state.running ? state.endsAt - now : state.remainingMs);
