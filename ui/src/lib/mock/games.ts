import type { GameProfile, GamesState, PlayedDay } from '../types';
import type { Emit, Handlers } from './features';
import { param } from './tools';

const known: [id: string, name: string][] = [
  ['valorant', 'VALORANT'], ['cs2', 'Counter-Strike 2'], ['lol', 'League of Legends'], ['roblox', 'Roblox'], ['fortnite', 'Fortnite'], ['apex', 'Apex Legends'],
  ['overwatch', 'Overwatch 2'], ['siege', 'Rainbow Six Siege'], ['rivals', 'Marvel Rivals'], ['cod', 'Call of Duty'], ['pubg', 'PUBG'], ['rocketleague', 'Rocket League'],
  ['dota2', 'Dota 2'], ['gta', 'Grand Theft Auto V'], ['minecraft', 'Minecraft'], ['fc', 'EA SPORTS FC'], ['rust', 'Rust'], ['dbd', 'Dead by Daylight'],
  ['genshin', 'Genshin Impact'], ['eldenring', 'Elden Ring'], ['terraria', 'Terraria'], ['stardew', 'Stardew Valley'],
];
const games = known.map(([id, name]) => ({ id, name }));

/** Minutes of VALORANT, Roblox and a game the user has added, for each day back from today. */
const sample: [valorant: number, roblox: number, own: number][] = [
  [84, 0, 0], [0, 0, 0], [152, 35, 0], [47, 0, 0], [0, 61, 20], [205, 0, 0], [118, 0, 0], [66, 0, 0], [0, 0, 0], [93, 40, 0], [131, 0, 15], [0, 0, 0], [72, 0, 0], [188, 25, 0],
  [55, 0, 0], [0, 48, 0], [110, 0, 0], [0, 0, 0], [0, 0, 0], [97, 0, 30], [143, 12, 0], [61, 0, 0], [0, 0, 0], [80, 0, 0], [126, 33, 0], [0, 0, 0], [39, 0, 0], [170, 0, 0],
];

const iso = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;

function days(): PlayedDay[] {
  const now = new Date();
  return sample
    .map(([valorant, roblox, own], back) => ({
      date: iso(new Date(now.getFullYear(), now.getMonth(), now.getDate() - back)),
      games: [{ id: 'valorant', name: 'VALORANT', seconds: valorant * 60 }, { id: 'roblox', name: 'Roblox', seconds: roblox * 60 }, { id: 'kartfever.exe', name: 'kartfever', seconds: own * 60 }]
        .filter((g) => g.seconds > 0)
        .sort((a, b) => b.seconds - a.seconds),
    }))
    .filter((day) => day.games.length > 0)
    .reverse();
}

/** The profiles with `?set={"games":{"profiles":[…]}}`. Without a game none is in force. */
function profileOf(id: string): string | null {
  const set = JSON.parse(param('set') || '{}') as { games?: { profiles?: GameProfile[] } };
  const keys = set.games?.profiles?.map(({ game }) => game) ?? [];
  return [id, 'any'].find((key) => keys.includes(key)) ?? null;
}

/** `?game=valorant` has that game running since 84 minutes, `loading` never answers and `error` fails. */
export function gamesMock(emit: Emit, empty: boolean): Handlers<'games_state' | 'games_programs' | 'games_forget'> {
  const mode = param('game');
  const running = games.find((g) => g.id === mode);
  const state: GamesState = { running: running ? { ...running, since: Date.now() - 84 * 60_000 } : null, profile: running ? profileOf(running.id) : null, known: games, days: empty ? [] : days() };
  return {
    games_state: () => {
      if (mode === 'loading') return new Promise<GamesState>(() => {});
      if (mode === 'error') throw new Error('access denied');
      return structuredClone(state);
    },
    games_programs: () => ['chrome.exe', 'discord.exe', 'kartfever.exe', 'spotify.exe'],
    games_forget: () => {
      state.days = [];
      emit('games', state);
    },
  };
}
