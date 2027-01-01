<script lang="ts">
  // What lies on the desktop, one click away while the icons of Windows are hidden.
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Pin from '@lucide/svelte/icons/pin';
  import Search from '@lucide/svelte/icons/search';
  import SquareArrowOutUpRight from '@lucide/svelte/icons/square-arrow-out-up-right';
  import Button from '$lib/components/Button.svelte';
  import { attempt, translated } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { DesktopItem } from '$lib/types';
  import { savePins } from '../../dock/data.svelte';
  import DockMenu from '../../dock/DockMenu.svelte';
  import type { MenuEntry } from '../../dock/menu';
  import Keys from '../Keys.svelte';
  import type { PanelProps } from '../panel';
  import { nextTile } from '../shelf/files';
  import DesktopTile from './DesktopTile.svelte';
  import { canPin, findTiles, type Tile } from './tiles';

  let { hide }: PanelProps = $props();

  const t = translator({
    search: ['Auf dem Desktop suchen', 'Search the desktop'],
    bin: ['Papierkorb', 'Recycle Bin'],
    open: ['Öffnen', 'Open'], reveal: ['Im Ordner zeigen', 'Show in folder'], pin: ['Ans Dock anheften', 'Pin to the dock'],
    openKey: ['öffnen', 'open'], revealKey: ['im Ordner zeigen', 'show in folder'], ctrl: ['Strg', 'Ctrl'],
    limit: ['Hier ist Platz für 500 Symbole.', 'There is room for 500 icons here.'],
    empty: ['Dein Desktop ist leer', 'Your desktop is empty'], emptyText: ['Was du auf den Desktop legst, findest du hier.', 'You find here what you put on the desktop.'],
    none: ['Nichts gefunden', 'Nothing found'], noneText: ['Auf dem Desktop heißt nichts so.', 'Nothing on the desktop has this name.'],
    reading: ['Der Desktop wird gelesen.', 'Reading the desktop.'],
    failed: ['Der Desktop lässt sich nicht lesen', 'The desktop cannot be read'], again: ['Erneut versuchen', 'Try again'],
  });
  const COLUMNS = 6;
  const PAGE = 90;
  const LIMIT = 500;

  let items = $state.raw<DesktopItem[]>();
  /** Why the desktop cannot be read, as far as it is known. */
  let problem = $state<string>();
  let query = $state('');
  let limit = $state(PAGE);
  let input = $state<HTMLInputElement>();
  let grid = $state<HTMLElement>();
  let body = $state({ width: 0, height: 0 });
  let menu = $state.raw<{ tile: Tile; from: HTMLElement; x: number; y: number }>();
  let menuSize = $state({ width: 0, height: 0 });

  const found = $derived(findTiles([{ kind: 'bin', name: t('bin'), path: '' }, ...(items ?? [])], query));
  const shown = $derived(found.slice(0, limit));

  async function load(): Promise<void> {
    try {
      items = await call('desktop_items');
      problem = undefined;
    } catch (e) {
      console.error('desktop_items', e);
      problem = translated(e instanceof Error ? e.message : String(e)) ?? '';
    }
  }
  $effect(() => void load());
  $effect(() => input?.focus());

  let busy = false;
  async function use(work: () => Promise<unknown>): Promise<void> {
    // Many people double-click on the desktop. That must not open it twice.
    if (busy) return;
    busy = true;
    if (await attempt(async () => (await work(), true))) hide();
    else void load();
    busy = false;
  }
  const open = (tile: Tile) => void use(() => (tile.kind === 'bin' ? call('recycle_bin_open') : call('file_open', { path: tile.path })));
  const reveal = ({ path }: Tile) => void (path && use(() => call('reveal_path', { path })));

  const entries = (tile: Tile): MenuEntry[] => [
    { kind: 'title', text: tile.name },
    { kind: 'action', label: t('open'), icon: SquareArrowOutUpRight, run: () => open(tile) },
    ...(tile.path ? [{ kind: 'action', label: t('reveal'), icon: FolderOpen, run: () => reveal(tile) } as const] : []),
    ...(enabled('dock') && canPin(tile, app.settings.dock.pinned)
      ? [{ kind: 'action', label: t('pin'), icon: Pin, run: () => savePins([...app.settings.dock.pinned, { id: crypto.randomUUID(), name: tile.name, target: tile.path }]) } as const]
      : []),
  ];
  function openMenu(e: MouseEvent & { currentTarget: HTMLElement }, tile: Tile): void {
    e.preventDefault();
    const box = grid!.getBoundingClientRect();
    menuSize = { width: 0, height: 0 };
    menu = { tile, from: e.currentTarget, x: e.clientX - box.left, y: e.clientY - box.top };
  }
  function closeMenu(): void {
    menu?.from.focus();
    menu = undefined;
  }

  function enter(e: KeyboardEvent, tile: Tile | undefined): void {
    e.preventDefault();
    if (tile && !e.repeat) (e.ctrlKey ? reveal : open)(tile);
  }
  function fieldKeys(e: KeyboardEvent): void {
    if (e.key === 'Enter') enter(e, query.trim() ? shown[0] : undefined);
    else if (e.key === 'ArrowDown') {
      e.preventDefault();
      (grid?.firstElementChild as HTMLElement | null)?.focus();
    }
  }
  function gridKeys(e: KeyboardEvent): void {
    const list = [...(grid?.children ?? [])] as HTMLElement[];
    const at = list.indexOf(document.activeElement as HTMLElement);
    const next = nextTile(e.key, at, shown.length, COLUMNS);
    if (e.key === 'Enter') enter(e, shown[at]);
    else if (e.key === 'ArrowUp' && at < COLUMNS) input?.focus();
    // What is typed here belongs into the field, and arrives there when it has the focus by now.
    else if (e.key === 'Backspace' || (e.key.length === 1 && e.key !== ' ' && !e.ctrlKey && !e.altKey && !e.metaKey)) return input?.focus();
    else if (next !== null) list[next]?.focus();
    else return;
    e.preventDefault();
  }
  function more(e: Event): void {
    const el = e.currentTarget as HTMLElement;
    if (limit < found.length && el.scrollTop + el.clientHeight > el.scrollHeight - 300) limit += PAGE;
  }
</script>

{#snippet message(title: string, text: string)}
  <div class="message" role="status">
    <h2>{title}</h2>
    {#if text}<p>{text}</p>{/if}
    {#if problem !== undefined}<Button variant="primary" onclick={() => void load()}>{t('again')}</Button>{/if}
  </div>
{/snippet}

<header>
  <label>
    <Search aria-hidden="true" />
    <input
      bind:this={input}
      bind:value={query}
      oninput={() => {
        limit = PAGE;
        grid?.scrollTo({ top: 0 });
      }}
      onkeydown={fieldKeys}
      placeholder={t('search')}
      aria-label={t('search')}
      autocomplete="off"
      spellcheck="false"
    />
  </label>
</header>

<div class="body" bind:clientWidth={body.width} bind:clientHeight={body.height}>
  {#if problem !== undefined}
    {@render message(t('failed'), problem)}
  {:else if items}
    {#if shown.length}
      <div class="grid" bind:this={grid} style:--columns={COLUMNS} role="listbox" aria-label="Desktop" tabindex="-1" onkeydown={gridKeys} onscroll={more}>
        {#each shown as tile, i (tile.path)}
          <DesktopTile {tile} next={i === 0 && query.trim() !== ''} tabindex={i ? -1 : 0} onopen={() => open(tile)} onmenu={(e) => openMenu(e, tile)} />
        {/each}
      </div>
    {/if}
    {#if !found.length}{@render message(t('none'), t('noneText'))}
    {:else if !items.length && !query.trim()}{@render message(t('empty'), t('emptyText'))}{/if}
  {:else}
    <p class="reading" role="status">{t('reading')}</p>
  {/if}
  {#if menu}
    <div class="outside" role="presentation" onclick={closeMenu} oncontextmenu={(e) => { e.preventDefault(); closeMenu(); }}></div>
    <div
      class={['menu', { ready: menuSize.width }]}
      style:left="{Math.max(6, Math.min(menu.x, body.width - menuSize.width - 6))}px"
      style:top="{Math.max(6, Math.min(menu.y, body.height - menuSize.height - 6))}px"
      bind:offsetWidth={null, (w) => (menuSize.width = w ?? 0)}
      bind:offsetHeight={null, (h) => (menuSize.height = h ?? 0)}
    >
      <DockMenu entries={entries(menu.tile)} label={menu.tile.name} onclose={closeMenu} />
    </div>
  {/if}
</div>

<footer>
  <Keys hints={[{ keys: 'Enter', text: t('openKey') }, { keys: `${t('ctrl')} Enter`, text: t('revealKey') }]} />
  {#if items && items.length >= LIMIT}<span>{t('limit')}</span>{/if}
</footer>

<style>
  header { padding: 14px 14px 10px; }
  label { display: flex; align-items: center; gap: 10px; padding: 0 6px; }
  label :global(svg) { flex: none; width: 18px; height: 18px; color: var(--muted); }
  input { flex: 1; min-width: 0; height: 30px; padding: 0; border: 0; background: transparent; font-size: 17px; outline: none; }
  input::placeholder { color: var(--muted); }
  .body { position: relative; flex: 1; display: flex; flex-direction: column; min-height: 0; }
  .grid { display: grid; grid-template-columns: repeat(var(--columns), minmax(0, 1fr)); align-content: start; gap: 2px; padding: 2px 12px 12px; overflow-y: auto; outline: none; }
  .message { flex: 1; display: grid; align-content: center; justify-items: start; gap: 6px; padding: 24px 32px 48px; }
  .message h2 { font: 650 19px/1.25 var(--font-display); }
  .message p { max-width: 42ch; color: var(--muted); }
  .message :global(button) { margin-top: 10px; }
  /* Only a desktop in the network takes long enough to see this. */
  .reading { margin: auto 32px; color: var(--muted); animation: appear 0.2s 0.5s backwards; }
  @keyframes appear { from { opacity: 0; } }
  .outside { position: fixed; inset: 0; }
  .menu { position: absolute; opacity: 0; }
  .ready { opacity: 1; }
  footer { display: flex; align-items: center; justify-content: space-between; gap: 14px; height: 46px; padding: 0 20px; border-top: 1px solid var(--line); }
  footer > span { color: var(--muted); font-size: 12.5px; white-space: nowrap; }
</style>
