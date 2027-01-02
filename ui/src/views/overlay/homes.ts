// Which animals are in a window, and how they get there.
import type { Arrival, Companion, CompanionPlace, Settings, Wear, Who } from '$lib/types';

/** An animal in this window. */
export interface Animal {
  who: Who;
  look: Companion;
  wear: Wear;
  /** Null when it was here before. */
  arrival: Arrival | null;
  /** It comes in right behind the other one. */
  behind: boolean;
  /** It goes where the first one goes. */
  follows: boolean;
}

/** The monitor of a second animal that lives apart. Null while that is not connected. */
export const secondHome = ({ second }: Pick<Settings['companion'], 'second'>, monitors: number): number | null =>
  second.enabled && second.apart && second.monitor < monitors ? second.monitor : null;

/** Where the second animal is, null without one. The same rule as `second_at` in src-tauri/src/companion.rs. */
export function secondAt(companion: Pick<Settings['companion'], 'second'>, monitors: number, { monitor, guest }: Pick<CompanionPlace, 'monitor' | 'guest'>): number | null {
  if (!companion.second.enabled) return null;
  return (guest ? null : secondHome(companion, monitors)) ?? monitor;
}

/** The animals on one monitor, the first one at the front. `width` is that of its window. */
export function animalsOn(monitor: number, place: CompanionPlace, { appearance, companion }: Pick<Settings, 'appearance' | 'companion'>, monitors: number, wear: Record<Who, Wear>, width: number): Animal[] {
  const list: Animal[] = [];
  const { arrival } = place;
  const hand = arrival?.side === 'hand' ? (arrival.who ?? 'first') : undefined;
  // The other one walks in, from the side where that is not so far.
  const walks: Arrival = { side: (arrival?.x ?? 0) < width / 2 ? 'left' : 'right' };
  if (place.monitor === monitor) {
    list.push({ who: 'first', look: appearance.companion, wear: wear.first, arrival: hand === 'second' ? walks : arrival, behind: false, follows: true });
  }
  if (secondAt(companion, monitors, place) === monitor) {
    const follows = place.guest === true || secondHome(companion, monitors) === null;
    const own = follows ? (hand === 'first' ? walks : arrival) : place.second;
    list.push({ who: 'second', look: companion.second.look, wear: wear.second, arrival: own ?? { side: 'right' }, behind: follows && arrival !== null && !hand, follows });
  }
  return list;
}
