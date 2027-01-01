import { describe, expect, it } from 'vitest';
import { addAgent, allAgents, NAME_LENGTH, pool, readAgent, rollAgent, rollTeam, ROLES, teamText, writeAgent, type Agent, type Random } from './agents';

/** Always the same numbers, so a failure can be repeated. */
function seeded(seed: number): Random {
  return (max) => {
    seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff;
    return Math.floor((seed / 0x80000000) * max);
  };
}
const all = allAgents([]);
const of = (role: Agent['role'], count: number): Agent[] => Array.from({ length: count }, (_, i) => ({ name: `${role}${i}`, role }));

describe('the list', () => {
  it('has every agent once', () => {
    expect(all).toHaveLength(30);
    expect(new Set(all.map((a) => a.name.toLowerCase())).size).toBe(30);
  });
  it('reads back what it writes', () => {
    for (const agent of [...all, { name: 'KAY/O', role: null }, { name: 'Vela', role: null }]) expect(readAgent(writeAgent(agent))).toEqual(agent);
    expect(readAgent('/duelist')).toEqual({ name: '/duelist', role: null });
  });
  it('adds new ones and refuses known ones', () => {
    expect(addAgent([], { name: '  New   One ', role: 'sentinel' })).toEqual(['New One/sentinel']);
    expect(addAgent(['Vela/duelist'], { name: 'VELA', role: null })).toBeUndefined();
    expect(addAgent([], { name: 'jett', role: null })).toBeUndefined();
    expect(addAgent([], { name: '  ', role: 'duelist' })).toBeUndefined();
    expect(addAgent([], { name: 'x'.repeat(300), role: 'controller' })![0]!.length).toBeLessThanOrEqual(NAME_LENGTH + 11);
  });
  it('leaves out the skipped ones and filters by role', () => {
    const settings = { agentsSkip: ['JETT', 'Vela'], agentsExtra: ['Vela/duelist', 'Nox', 'sova'] };
    expect(pool(settings)).toHaveLength(30);
    expect(pool(settings).map((a) => a.name)).not.toContain('Jett');
    expect(pool(settings, ['duelist'])).toHaveLength(8);
    expect(pool(settings, ROLES).map((a) => a.name)).not.toContain('Nox');
  });
});

describe('one agent', () => {
  it('avoids the last one when there is a choice', () => {
    const two = all.slice(0, 2);
    expect(rollAgent(two, 'Jett', () => 0)?.name).toBe('Phoenix');
    expect(rollAgent([two[0]!], 'Jett', () => 0)?.name).toBe('Jett');
    expect(rollAgent([])).toBeUndefined();
  });
  it('reaches everybody', () => {
    const random = seeded(1);
    expect(new Set(Array.from({ length: 1000 }, () => rollAgent(all, undefined, random)!.name)).size).toBe(30);
  });
});

describe('a team', () => {
  it('has nobody twice and all roles from four players on', () => {
    const random = seeded(7);
    let last: Agent[] = [];
    for (let i = 0; i < 600; i++) {
      const size = 2 + (i % 4);
      const team = rollTeam(all, size, last, random);
      expect(new Set(team.map((a) => a.name)).size).toBe(size);
      if (size >= 4) expect(new Set(team.map((a) => a.role)).size).toBe(4);
      expect(team.some((a, seat) => a.name === last[seat]?.name)).toBe(false);
      last = team;
    }
  });
  it('mixes the roles between the seats', () => {
    const random = seeded(3);
    expect(new Set(Array.from({ length: 200 }, () => rollTeam(all, 4, [], random)[0]!.role)).size).toBe(4);
  });
  it('fills up when roles are missing', () => {
    const team = rollTeam([...of('duelist', 9), ...of('sentinel', 1), ...of(null, 1)], 5, [], seeded(2));
    expect(team).toHaveLength(5);
    expect(team.map((a) => a.role)).toContain('sentinel');
  });
  it('is empty when there are too few agents, and ends when nothing else is possible', () => {
    expect(rollTeam(all.slice(0, 3), 4)).toEqual([]);
    const two = all.slice(0, 2);
    expect(rollTeam(two, 2, two, () => 1)).toHaveLength(2);
  });
  it('can be written into the chat', () => {
    const team = [all[0]!, all[9]!, all[12]!];
    const seat = (n: number) => `Player ${n}`;
    expect(teamText(team, [], seat)).toBe('Jett, Sova, KAY/O');
    expect(teamText(team, ['Mia', ' ', 'Tom '], seat)).toBe('Mia: Jett, Player 2: Sova, Tom: KAY/O');
  });
});
