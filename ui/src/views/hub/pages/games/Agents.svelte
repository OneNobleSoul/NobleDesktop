<script lang="ts">
  import Copy from '@lucide/svelte/icons/copy';
  import Dices from '@lucide/svelte/icons/dices';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { pool, rollAgent, rollTeam, ROLES, TEAM, teamText, type Agent, type Role } from '$lib/games/agents';
  import { roleInfo } from '$lib/games/roles';
  import { Roller } from '$lib/games/roller.svelte';
  import { app } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import Pill from '../../parts/Pill.svelte';
  import Section from '../../parts/Section.svelte';
  import AgentPool from './AgentPool.svelte';
  import AgentTeam from './AgentTeam.svelte';
  import { copyText } from './copy';

  const t = translator({
    title: ['Agenten auswürfeln', 'Roll the agents'],
    mode: ['Für wen', 'For whom'], one: ['Nur für mich', 'Just for me'], team: ['Für ein Team', 'For a team'],
    ready: ['Wen spielst du?', 'Who do you play?'], readyTeam: ['Wer spielt wen?', 'Who plays whom?'],
    count: ['{n} Agenten sind dabei.', '{n} agents take part.'], single: ['Nur ein Agent ist dabei.', 'Only one agent takes part.'],
    none: ['Niemand ist dabei. Wähl unten Agenten aus.', 'Nobody takes part. Select agents below.'],
    nobody: ['So bleibt niemand übrig. Nimm eine Rolle dazu oder wähl unten Agenten aus.', 'This leaves nobody. Add a role or select agents below.'],
    few: ['Für {size} Spieler braucht ihr mindestens {size} Agenten. Wähl unten welche aus.', 'For {size} players you need at least {size} agents. Select some below.'],
    roll: ['Würfeln', 'Roll'], copy: ['Für den Chat kopieren', 'Copy for the chat'],
    roles: ['Rollen', 'Roles'], all: ['Alle Rollen', 'All roles'], noRole: ['Ohne Rolle', 'No role'],
    seat: ['Spieler {n}', 'Player {n}'],
  });

  let mode = $state<'one' | 'team'>('one');
  /** Empty means all of them. */
  let roles = $state<Role[]>([]);
  let size = $state<number>(TEAM.max);
  let names = $state<string[]>([]);
  const one = new Roller<Agent>();
  const team = new Roller<Agent[]>();
  $effect(() => () => {
    one.clear();
    team.clear();
  });

  const from = $derived(pool(app.settings.games, mode === 'one' && roles.length ? roles : undefined));
  const possible = $derived(from.length >= (mode === 'one' ? 1 : size));
  const rolling = $derived(mode === 'one' ? one.rolling : team.rolling);
  const roleOf = (agent: Agent) => (agent.role ? local(roleInfo[agent.role].name) : t('noRole'));
  const result = $derived.by(() => {
    if (rolling || !possible) return '';
    if (mode === 'team') return teamText(team.face ?? [], names, (n) => t('seat', { n }));
    return one.face ? `${one.face.name} (${roleOf(one.face)})` : '';
  });
  const title = $derived(mode === 'team' ? t('readyTeam') : ((possible && one.face?.name) || t('ready')));
  const text = $derived.by(() => {
    if (!possible) return mode === 'team' ? t('few', { size }) : t(roles.length ? 'nobody' : 'none');
    if (mode === 'one' && one.face) return roleOf(one.face);
    return from.length === 1 ? t('single') : t('count', { n: from.length });
  });

  function roll(): void {
    if (mode === 'team') return team.roll(rollTeam(from, size, team.last), () => rollTeam(from, size));
    one.roll(rollAgent(from, one.last?.name)!, () => rollAgent(from)!);
  }
  const toggle = (role: Role) => (roles = roles.includes(role) ? roles.filter((r) => r !== role) : [...roles, role]);
</script>

<Section title={t('title')} id="agents">
  {#snippet aside()}
    <Segmented label={t('mode')} value={mode} options={[{ value: 'one', label: t('one') }, { value: 'team', label: t('team') }]} onchange={(next) => (mode = next)} />
  {/snippet}
  <div class={['stage', { rolling }]}>
    <Dices />
    <div aria-hidden={rolling}>
      <strong>{title}</strong>
      <p>{text}</p>
    </div>
    {#if result}<IconButton size={44} label={t('copy')} onclick={() => copyText(result)}><Copy /></IconButton>{/if}
    <Button variant="primary" disabled={!possible} onclick={roll}>{t('roll')}</Button>
  </div>
  <p class="spoken" aria-live="polite">{result}</p>
  {#if mode === 'one'}
    <div class="roles" role="group" aria-label={t('roles')}>
      <Pill pressed={!roles.length} onclick={() => (roles = [])}>{t('all')}</Pill>
      {#each ROLES as role (role)}
        {const Icon = $derived(roleInfo[role].icon)}
        <Pill pressed={roles.includes(role)} onclick={() => toggle(role)}><Icon />{local(roleInfo[role].plural)}</Pill>
      {/each}
    </div>
  {:else}
    <AgentTeam team={team.face} rolling={team.rolling} {names} {size} onsize={(next) => { size = next; team.clear(); }} onname={(seat, name) => (names[seat] = name)} />
  {/if}
</Section>
<AgentPool />

<style>
  .stage { display: flex; align-items: center; gap: 24px; min-height: 96px; }
  .stage > :global(svg) { flex: none; width: 72px; height: 72px; padding: 16px; border-radius: 50%; background: rgb(var(--accent-rgb) / 0.16); color: color-mix(in srgb, var(--accent) 80%, var(--text)); stroke-width: 1.6; }
  .rolling > :global(svg) { animation: tumble 0.6s cubic-bezier(0.3, 0.2, 0.2, 1); }
  @keyframes tumble { 50% { scale: 1.12; } to { rotate: 360deg; } }
  .stage > div { flex: 1; min-width: 0; }
  strong { display: block; font: 720 34px/1.15 var(--font-display); letter-spacing: -0.015em; overflow-wrap: anywhere; }
  .stage p { max-width: 58ch; margin-top: 4px; color: var(--muted); font-size: 15px; text-wrap: pretty; }
  .stage :global(.btn) { height: 44px; padding: 0 26px; font-size: 15px; }
  .roles { display: flex; flex-wrap: wrap; gap: 6px; }
  .spoken { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  @container sheet (max-width: 800px) {
    .stage { gap: 20px; }
    strong { font-size: 28px; }
  }
</style>
