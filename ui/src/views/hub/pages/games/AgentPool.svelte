<script lang="ts">
  // Which agents take part, and names the game got after this version.
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Select from '$lib/components/Select.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { addAgent, allAgents, isSkipped, NAME_LENGTH, pool, readAgent, ROLES, type Role } from '$lib/games/agents';
  import { roleInfo } from '$lib/games/roles';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import Pill from '../../parts/Pill.svelte';
  import Section from '../../parts/Section.svelte';
  import { focusRow } from '../../parts/focusRow.svelte';

  const t = translator({
    title: ['Wer ist dabei?', 'Who takes part?'],
    hint: ['Klick an, wen du nicht hast oder nicht spielen willst. Dabei: {n} von {all}.', 'Click who you do not have or do not want to play. Taking part: {n} of {all}.'],
    everyone: ['Alle auswählen', 'Select all'], nobody: ['Alle abwählen', 'Deselect all'], everyoneOf: ['Alle {role} auswählen', 'Select all {role}'], nobodyOf: ['Alle {role} abwählen', 'Deselect all {role}'],
    noRole: ['Ohne Rolle', 'No role'],
    missing: ['Fehlt jemand?', 'Is somebody missing?'],
    missingHint: ['VALORANT bekommt immer wieder neue Agenten. Trag sie hier selbst ein.', 'VALORANT gets new agents every now and then. Enter them here yourself.'],
    name: ['Name des Agenten', 'Name of the agent'], role: ['Rolle', 'Role'], add: ['Hinzufügen', 'Add'], known: ['Den Agenten gibt es hier schon.', 'This agent is here already.'],
    added: ['Selbst eingetragen', 'Entered by you'], remove: ['{name} entfernen', 'Remove {name}'],
  });

  const g = $derived(app.settings.games);
  const agents = $derived(allAgents(g.agentsExtra));
  const groups = $derived(
    [...ROLES.map((role) => ({ id: role as string, icon: roleInfo[role].icon, name: local(roleInfo[role].plural), list: agents.filter((a) => a.role === role) })),
      { id: 'none', icon: undefined, name: t('noRole'), list: agents.filter((a) => !a.role) }].filter((group) => group.list.length),
  );

  const isIn = (name: string) => !isSkipped(name, g.agentsSkip);
  function take(names: string[], on: boolean): void {
    const others = g.agentsSkip.filter((name) => !isSkipped(name, names));
    patch({ games: { agentsSkip: on ? others : [...others, ...names] } });
  }

  let draft = $state('');
  let role = $state<Role | 'none'>('duelist');
  let error = $state('');
  const choices = $derived([...ROLES.map((id) => ({ value: id as Role | 'none', label: local(roleInfo[id].name) })), { value: 'none' as const, label: t('noRole') }]);

  function add(e: SubmitEvent): void {
    e.preventDefault();
    const agentsExtra = addAgent(g.agentsExtra, { name: draft, role: role === 'none' ? null : role });
    if (!agentsExtra) return void (error = t('known'));
    draft = '';
    patch({ games: { agentsExtra } });
  }
  let added = $state<HTMLElement>();
  function remove(entry: string): void {
    void focusRow(added, g.agentsExtra.indexOf(entry));
    const agentsExtra = g.agentsExtra.filter((other) => other !== entry);
    const left = allAgents(agentsExtra).map((a) => a.name);
    // An agent the game list knows by now stays skipped.
    patch({ games: { agentsExtra, agentsSkip: g.agentsSkip.filter((name) => isSkipped(name, left) || !isSkipped(name, [readAgent(entry).name])) } });
  }
</script>

<Section title={t('title')} hint={t('hint', { n: pool(g).length, all: agents.length })}>
  <div class="groups">
    {#each groups as { id, icon: Icon, name, list } (id)}
      {const all = $derived(list.every((a) => isIn(a.name)))}
      <div role="group" aria-label={name}>
        <header>
          {#if Icon}<Icon />{/if}<h3>{name}</h3>
          <button type="button" aria-label={t(all ? 'nobodyOf' : 'everyoneOf', { role: name })} onclick={() => take(list.map((a) => a.name), !all)}>{t(all ? 'nobody' : 'everyone')}</button>
        </header>
        <div class="names">
          {#each list as agent (agent.name)}<Pill pressed={isIn(agent.name)} onclick={() => take([agent.name], !isIn(agent.name))}>{agent.name}</Pill>{/each}
        </div>
      </div>
    {/each}
  </div>
</Section>

<Section title={t('missing')} hint={t('missingHint')}>
  <form onsubmit={add}>
    <TextField bind:value={draft} label={t('name')} placeholder={t('name')} maxlength={NAME_LENGTH} {error} oninput={() => (error = '')} />
    <Select label={t('role')} value={role} options={choices} onchange={(next) => (role = next)} />
    <Button type="submit" disabled={!draft.trim()}><Plus />{t('add')}</Button>
  </form>
  {#if g.agentsExtra.length}
    <ul bind:this={added} aria-label={t('added')}>
      {#each g.agentsExtra as entry (entry)}
        {const agent = $derived(readAgent(entry))}
        <li>{agent.name}<button type="button" aria-label={t('remove', { name: agent.name })} onclick={() => remove(entry)}><X /></button></li>
      {/each}
    </ul>
  {/if}
</Section>

<style>
  .groups { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 24px 56px; margin-top: 4px; }
  header { display: flex; align-items: center; gap: 8px; margin-bottom: 10px; }
  header :global(svg) { width: 17px; height: 17px; color: var(--muted); }
  h3 { flex: 1; font-weight: 650; }
  header button { height: 26px; margin-right: -8px; padding: 0 8px; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font-size: 13px; font-weight: 600; white-space: nowrap; }
  header button:hover { background: var(--hover); color: var(--text); }
  .names { display: flex; flex-wrap: wrap; gap: 6px; }
  form { display: flex; align-items: flex-start; gap: 8px; }
  form :global(.field) { flex: 1; max-width: 320px; }
  ul { display: flex; flex-wrap: wrap; gap: 6px; margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; height: 32px; padding-left: 12px; border-radius: 16px; background: var(--hover); font-weight: 550; }
  li button { display: grid; place-items: center; width: 30px; height: 32px; padding: 0; border: 0; border-radius: 16px; background: transparent; color: var(--muted); }
  li button:hover { color: var(--bad); }
  li button :global(svg) { width: 14px; height: 14px; }
  @container sheet (min-width: 1100px) { .groups { grid-template-columns: repeat(4, minmax(0, 1fr)); column-gap: 32px; } }
  @container sheet (max-width: 800px) { .groups { column-gap: 32px; } }
</style>
