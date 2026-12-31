import type { Effects } from '$lib/types';
import type { Condition } from '$lib/widgets/weather';

type Sky = Pick<Effects, 'kind' | 'intensity'>;
const SKIES: Partial<Record<Condition, Sky>> = {
  fog: { kind: 'fog', intensity: 0.6 }, drizzle: { kind: 'rain', intensity: 0.3 }, rain: { kind: 'rain', intensity: 0.6 },
  showers: { kind: 'rain', intensity: 0.8 }, thunder: { kind: 'rain', intensity: 1 }, sleet: { kind: 'snow', intensity: 0.3 },
  snow: { kind: 'snow', intensity: 0.6 }, snowShowers: { kind: 'snow', intensity: 0.9 },
};

/** Rain and snow outside replace the effect of the look. In dry weather the look keeps its own. */
export function weatherEffect(base: Effects, condition: Condition, windKmh: number): Pick<Effects, 'kind' | 'intensity' | 'wind'> {
  const sky = SKIES[condition];
  if (!sky) return base;
  const direction = base.wind < 0 ? -1 : 1;
  return { ...sky, wind: direction * Math.min(1, windKmh / 50) };
}
