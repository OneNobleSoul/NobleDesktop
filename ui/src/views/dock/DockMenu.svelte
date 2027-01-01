<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import X from '@lucide/svelte/icons/x';
  import type { MenuEntry } from './menu';

  interface Props { entries: MenuEntry[]; label: string; onclose: (refocus: boolean) => void }
  let { entries, label, onclose }: Props = $props();
  let box: HTMLElement;

  $effect(() => {
    focusables()[0]?.focus({ preventScroll: true });
  });

  const focusables = () => [...box.querySelectorAll<HTMLElement>('button')];

  function keys(e: KeyboardEvent): void {
    const list = focusables();
    const at = list.indexOf(document.activeElement as HTMLElement);
    const next =
      e.key === 'ArrowDown' || e.key === 'ArrowRight' ? at + 1
      : e.key === 'ArrowUp' || e.key === 'ArrowLeft' ? at - 1
      : e.key === 'Home' ? 0
      : e.key === 'End' ? list.length - 1
      : null;
    if (e.key === 'Escape' || e.key === 'Tab') {
      e.preventDefault();
      e.stopPropagation();
      onclose(true);
    } else if (next !== null) {
      e.preventDefault();
      e.stopPropagation();
      list[(next + list.length) % list.length]?.focus();
    }
  }
  const choose = (run: () => void) => {
    onclose(false);
    run();
  };
</script>

<div class="menu" bind:this={box} role="menu" aria-label={label} tabindex="-1" onkeydown={keys} oncontextmenu={(e) => e.preventDefault()}>
  {#each entries as entry, i (i)}
    {#if entry.kind === 'line'}
      <hr />
    {:else if entry.kind === 'title'}
      <p>{entry.text}</p>
    {:else if entry.kind === 'choice'}
      <p>{entry.label}</p>
      <div class="choice" role="group" aria-label={entry.label}>
        {#each entry.options as option (option.label)}
          <button type="button" role="menuitemradio" aria-checked={option.active} onclick={() => choose(option.run)}>{option.label}</button>
        {/each}
      </div>
    {:else}
      <div class="row">
        <button type="button" class={['action', { muted: entry.muted }]} role={entry.checked === undefined ? 'menuitem' : 'menuitemcheckbox'} aria-checked={entry.checked} onclick={() => choose(entry.run)}>
          <span class="mark">{#if entry.checked}<Check />{:else if entry.icon}<entry.icon />{/if}</span>
          <span class="label">{entry.label}</span>
          {#if entry.count}<b>{entry.count}</b>{/if}
        </button>
        {#if entry.aside}
          <button type="button" class="aside" role="menuitem" aria-label={entry.aside.label} title={entry.aside.label} onclick={() => choose(entry.aside!.run)}><X /></button>
        {/if}
      </div>
    {/if}
  {/each}
</div>

<style>
  .menu {
    width: max-content; min-width: 208px; max-width: 300px; max-height: min(460px, 70vh); overflow-y: auto; padding: 6px;
    border-radius: min(var(--radius), 14px); background: var(--surface); color: var(--text); outline: none;
    box-shadow: 0 0 0 1px var(--line), 0 10px 28px rgb(0 0 0 / 0.34);
  }
  p { padding: 6px 10px 4px; color: var(--muted); font-size: 12.5px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  hr { height: 1px; margin: 5px 10px; border: 0; background: var(--line); }
  .row { display: flex; align-items: center; border-radius: min(var(--radius), 9px); }
  .row:hover, .row:focus-within { background: var(--hover); }
  button { border: 0; background: transparent; border-radius: min(var(--radius), 9px); text-align: left; }
  button:focus-visible { outline-offset: -2px; }
  .action { flex: 1; display: flex; align-items: center; gap: 10px; min-width: 0; height: 32px; padding: 0 12px 0 10px; font-size: 13.5px; font-weight: 500; }
  .mark { display: grid; place-items: center; flex: none; width: 16px; }
  .mark :global(svg) { width: 15px; height: 15px; }
  .muted { color: var(--muted); }
  .label { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  b { padding: 0 7px; border-radius: 9px; background: var(--accent); color: var(--on-accent); font-size: 12px; line-height: 18px; font-variant-numeric: tabular-nums; }
  .aside { display: grid; place-items: center; flex: none; width: 26px; height: 26px; margin-right: 3px; padding: 0; color: var(--muted); }
  .aside:hover { background: var(--press); color: var(--text); }
  .aside :global(svg) { width: 14px; height: 14px; }
  .choice { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 2px; margin: 2px 6px 6px; }
  .choice button { height: 30px; padding: 0 9px; font-size: 13px; font-weight: 550; text-align: center; background: var(--hover); }
  .choice button:hover { background: var(--press); }
  .choice [aria-checked='true'] { background: var(--accent); color: var(--on-accent); }
</style>
