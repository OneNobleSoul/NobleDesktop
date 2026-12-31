<script lang="ts">
  import Lock from '@lucide/svelte/icons/lock';
  import LogOut from '@lucide/svelte/icons/log-out';
  import MoonStar from '@lucide/svelte/icons/moon-star';
  import Power from '@lucide/svelte/icons/power';
  import RotateCw from '@lucide/svelte/icons/rotate-cw';
  import { tick, type Component } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import type { PowerAction } from '$lib/types';
  import { step } from '../panel';

  let { hide }: { hide: () => void } = $props();

  const t = translator({
    menu: ['Ausschalten und abmelden', 'Power and sign out'],
    lock: ['Sperren', 'Lock'], sleep: ['Energie sparen', 'Sleep'], signOut: ['Abmelden', 'Sign out'], restart: ['Neu starten', 'Restart'], shutdown: ['Herunterfahren', 'Shut down'],
    signOutAsk: ['Jetzt abmelden?', 'Sign out now?'], restartAsk: ['PC jetzt neu starten?', 'Restart the PC now?'], shutdownAsk: ['PC jetzt herunterfahren?', 'Shut down the PC now?'],
    closes: ['Alle Programme werden geschlossen. Speichere vorher, woran du arbeitest.', 'All programs will be closed. Save your work first.'],
    cancel: ['Abbrechen', 'Cancel'],
  });
  type Final = 'signOut' | 'restart' | 'shutdown';
  const actions: { id: PowerAction; icon: Component }[] = [
    { id: 'lock', icon: Lock }, { id: 'sleep', icon: MoonStar }, { id: 'signOut', icon: LogOut }, { id: 'restart', icon: RotateCw }, { id: 'shutdown', icon: Power },
  ];
  const isFinal = (id: PowerAction): id is Final => id !== 'lock' && id !== 'sleep';

  let open = $state(false);
  let asking = $state<Final>();
  let busy = $state(false);
  let root = $state<HTMLElement>();
  const button = () => root?.querySelector('button');
  const rows = () => [...(root?.querySelectorAll<HTMLElement>('.rows button') ?? [])];

  function toggle(): void {
    open = !open;
    asking = undefined;
  }
  function close(): void {
    open = false;
    asking = undefined;
    button()?.focus();
  }
  async function back(): Promise<void> {
    const from = actions.findIndex((a) => a.id === asking);
    asking = undefined;
    await tick();
    rows()[from]?.focus();
  }
  async function run(action: PowerAction): Promise<void> {
    busy = true;
    if (await attempt(() => call('power_action', { action }).then(() => true))) hide();
    busy = false;
  }
  function keys(e: KeyboardEvent): void {
    if (e.key === 'Escape' && open) {
      e.preventDefault();
      if (asking) void back();
      else close();
      return;
    }
    const list = rows();
    const to = list.length ? step(e, list.indexOf(document.activeElement as HTMLElement), list.length) : null;
    if (to === null) return;
    e.preventDefault();
    list[to]?.focus();
  }
</script>

<svelte:window onpointerdown={(e) => { if (open && !root?.contains(e.target as Node)) toggle(); }} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="power" bind:this={root} onkeydown={keys}>
  <IconButton label={t('menu')} size={36} active={open} aria-expanded={open} aria-haspopup="true" onclick={toggle}><Power /></IconButton>
  {#if open}
    <div class={['menu', { wide: asking }]} role="group" aria-label={t('menu')}>
      {#if asking}
        <div class="ask" role="alertdialog" aria-labelledby="power-ask" aria-describedby="power-closes">
          <h2 id="power-ask">{t(`${asking}Ask`)}</h2>
          <p id="power-closes">{t('closes')}</p>
          <span {@attach (span) => span.querySelector<HTMLElement>('.cancel')?.focus()}>
            <Button variant="danger" disabled={busy} onclick={() => void run(asking!)}>{t(asking)}</Button>
            <Button variant="ghost" class="cancel" onclick={() => void back()}>{t('cancel')}</Button>
          </span>
        </div>
      {:else}
        <div class="rows">
          {#each actions as { id, icon: Icon } (id)}
            <button type="button" disabled={busy} onclick={() => (isFinal(id) ? (asking = id) : void run(id))}><Icon />{t(id)}</button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .power { position: relative; flex: none; }
  .menu {
    position: absolute; top: calc(100% + 6px); right: 0; z-index: 2; width: 236px; padding: 6px; border-radius: min(var(--radius), 14px);
    background: var(--surface); box-shadow: 0 0 0 1px var(--line), 0 10px 28px rgb(0 0 0 / 0.34); transform-origin: top right; animation: open 0.14s var(--ease);
  }
  .wide { width: 290px; }
  .rows { display: grid; }
  .rows button {
    display: flex; align-items: center; gap: 12px; height: 36px; padding: 0 12px; border: 0; border-radius: min(var(--radius), 9px); background: transparent;
    font-size: 14px; font-weight: 550; text-align: left;
  }
  .rows button:is(:hover, :focus-visible) { background: var(--hover); }
  .rows button:focus-visible { outline-offset: -2px; }
  .rows button :global(svg) { width: 17px; height: 17px; color: var(--muted); }
  .ask { padding: 10px 10px 8px; }
  h2 { font: 650 17px/1.25 var(--font-display); }
  p { margin-top: 6px; font-size: 13.5px; line-height: 1.4; color: var(--muted); }
  span { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 14px; }
  @keyframes open { from { opacity: 0; transform: scale(0.96); } }
</style>
