// Hats for holidays and a headset for games. They only fill an empty head, a hat of the user's own choice stays on.
import type { HeadWear, Wear } from '../types';

export function seasonalHead(date: Date): HeadWear {
  const day = date.getDate();
  switch (date.getMonth()) {
    case 0: return day === 1 ? 'party' : 'none';
    case 9: return day >= 25 ? 'witch' : 'none';
    case 11: return day === 31 ? 'party' : day <= 26 ? 'santa' : 'none';
    default: return 'none';
  }
}

/** What the animal really wears now. */
export function worn(wear: Wear, seasonal: boolean, date: Date, playing = false): Wear {
  const head = wear.head !== 'none' ? wear.head : playing ? 'headset' : seasonal ? seasonalHead(date) : 'none';
  return head === wear.head ? wear : { ...wear, head };
}
