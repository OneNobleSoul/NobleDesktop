// Mouse sensitivity: distance for a full turn and the same feeling in another game.

export const GAMES = ['valorant', 'cs2', 'apex', 'overwatch', 'cod', 'fortnite', 'siege'] as const;
export type SensGame = (typeof GAMES)[number];

interface Rule {
  name: string;
  /** Degrees per count of the mouse at sensitivity 1. */
  yaw: number;
  /** Decimal places the settings of the game take. */
  digits: number;
  min?: number;
  max?: number;
  /** The game shows its value in percent. */
  percent?: boolean;
}

export const rules: Record<SensGame, Rule> = {
  valorant: { name: 'VALORANT', yaw: 0.07, digits: 3 },
  cs2: { name: 'Counter-Strike 2', yaw: 0.022, digits: 3 },
  apex: { name: 'Apex Legends', yaw: 0.022, digits: 2 },
  overwatch: { name: 'Overwatch 2', yaw: 0.0066, digits: 2, max: 100 },
  cod: { name: 'Call of Duty', yaw: 0.0066, digits: 2 },
  fortnite: { name: 'Fortnite', yaw: 0.005555, digits: 1, max: 100, percent: true },
  // With the multiplier of 0.02 the game starts with.
  siege: { name: 'Rainbow Six Siege', yaw: 0.00572957795, digits: 0, min: 1, max: 100 },
};

export const sensGame = (id: string): SensGame => GAMES.find((game) => game === id) ?? 'valorant';

export const DPI = { min: 50, max: 64_000 } as const;
export const SENS = { min: 0.0001, max: 1000 } as const;
export const CM = { min: 1, max: 1000 } as const;
export const INCH = 2.54;
/** Common width of a mouse pad. */
export const PAD_CM = 45;

export const edpi = (sens: number, dpi: number): number => sens * dpi;
export const cmPerTurn = (game: SensGame, sens: number, dpi: number): number => (360 * INCH) / (rules[game].yaw * sens * dpi);
/** How often the mouse has to be lifted and put back for a full turn. */
export const lifts = (cm: number, pad = PAD_CM): number => Math.max(0, Math.ceil(cm / pad - 1e-9) - 1);

export interface Match {
  /** What can be entered in the game. */
  value: number;
  /** How much faster the game turns than wanted, as a fraction. Below 0 it is slower. */
  off: number;
}
/** Anything above is felt, so it is shown. */
const TOLERANCE = 0.01;
export const isOff = (match: Match): boolean => Math.abs(match.off) > TOLERANCE;

/** The value in the game that comes closest to this distance for a full turn. */
export function sensFor(game: SensGame, cm: number, dpi: number): Match {
  const { yaw, digits, min = 10 ** -digits, max = SENS.max } = rules[game];
  const exact = (360 * INCH) / (yaw * cm * dpi);
  const value = Math.min(max, Math.max(min, Number(exact.toFixed(digits))));
  return { value, off: value / exact - 1 };
}

/** Decimal places a number needs. */
export const decimals = (n: number): number => String(n).split('.')[1]?.length ?? 0;
/** Decimal places for a rounded number. Below 0.1 as many as it takes to leave something of it. */
export const places = (n: number): number => (n >= 1000 ? 0 : n >= 0.1 || n <= 0 ? 1 : Math.ceil(-Math.log10(n)));

export interface Limits { min: number; max: number; whole?: boolean }
export type Problem = 'empty' | 'number' | 'range';
/** Reads what somebody has typed, with a comma or a point as decimal separator. */
export function readNumber(text: string, { min, max, whole = false }: Limits): number | Problem {
  let plain = text.trim();
  if (!plain) return 'empty';
  // In a whole number they can only group the digits: 1.600 DPI.
  if (whole) plain = plain.replace(/(?<=\d)[.,\s](?=\d{3}(?!\d))/g, '');
  plain = plain.replace(',', '.');
  if (!/^(\d+\.?\d*|\.\d+)$/.test(plain)) return 'number';
  const value = Number(plain);
  if (whole && !Number.isInteger(value)) return 'number';
  return value < min || value > max ? 'range' : value;
}
