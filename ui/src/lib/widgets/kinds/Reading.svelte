<script lang="ts">
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
  import Bookmark from '@lucide/svelte/icons/bookmark';
  import Check from '@lucide/svelte/icons/check';
  import X from '@lucide/svelte/icons/x';
  import { attempt, toast } from '../../components/toast.svelte';
  import { call, items } from '../../ipc';
  import { translator } from '../../state/i18n.svelte';
  import type { ReadingItem } from '../../types';
  import { flag } from '../config';
  import { hostOf, parseLink } from '../data/links';
  import { useReading } from '../data/sources';
  import AddLine from '../parts/AddLine.svelte';
  import Head from '../parts/Head.svelte';
  import Hint from '../parts/Hint.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    title: ['Leseliste', 'Reading list'],
    unread: ['{n} ungelesen', '{n} unread'],
    empty: ['Leg hier Links ab, die du später lesen willst.', 'Keep links here that you want to read later.'],
    failed: ['Die Leseliste konnte nicht geladen werden.', 'The reading list could not be loaded.'],
    retry: ['Noch einmal', 'Try again'],
    add: ['Link hinzufügen', 'Add a link'],
    invalid: ['Das ist keine Webadresse.', 'That is not a web address.'],
    open: ['{title} im Browser öffnen', 'Open {title} in the browser'],
    read: ['{title} als gelesen markieren', 'Mark {title} as read'],
    again: ['{title} als ungelesen markieren', 'Mark {title} as unread'],
    remove: ['{title} löschen', 'Delete {title}'],
    removed: ['Link gelöscht', 'Link deleted'],
    undo: ['Rückgängig', 'Undo'],
  });

  const live = useReading();
  const store = items('reading');
  const unread = $derived(live.value.filter((x) => !x.read).length);
  const visible = $derived(live.value.filter((x) => flag(widget, 'read') || !x.read).sort((a, b) => Number(a.read) - Number(b.read) || b.createdAt - a.createdAt));
  let draft = $state('');
  let invalid = $state(false);

  function add(input: string): boolean {
    const link = parseLink(input);
    invalid = !link;
    if (link) void attempt(() => store.save({ ...link, read: false }));
    return link !== null;
  }
  const mark = (item: ReadingItem) => void attempt(() => store.save({ id: item.id, read: !item.read }));
  const open = (item: ReadingItem) => void attempt(() => call('open_url', { url: item.url }));
  async function remove({ id, ...rest }: ReadingItem): Promise<void> {
    await attempt(async () => {
      await store.remove(id);
      toast(t('removed'), { action: { label: t('undo'), run: () => void attempt(() => store.save(rest)) } });
    });
  }
</script>

<div class="reading">
  <Head title={t('title')} note={unread ? t('unread', { n: unread }) : ''} />
  {#if live.status === 'error'}
    <Hint icon={Bookmark} text={t('failed')} action={{ label: t('retry'), run: live.reload }} />
  {:else if !visible.length && live.status === 'ready'}
    <Hint icon={Bookmark} text={t('empty')} />
  {:else}
    <ul>
      {#each visible as item (item.id)}
        <li class={{ read: item.read }}>
          <button type="button" class="link" aria-label={t('open', { title: item.title })} onclick={() => open(item)}>
            <b>{item.title}</b>
            <span>{hostOf(item.url)}<ArrowUpRight aria-hidden="true" /></span>
          </button>
          <span class="tools">
            <button type="button" title={t(item.read ? 'again' : 'read', { title: item.title })} aria-label={t(item.read ? 'again' : 'read', { title: item.title })} onclick={() => mark(item)}><Check /></button>
            <button type="button" title={t('remove', { title: item.title })} aria-label={t('remove', { title: item.title })} onclick={() => remove(item)}><X /></button>
          </span>
        </li>
      {/each}
    </ul>
  {/if}
  <AddLine bind:value={draft} label={t('add')} placeholder={t('add')} onadd={add} />
  {#if invalid && draft}<p class="invalid" role="alert">{t('invalid')}</p>{/if}
</div>

<style>
  .reading { position: absolute; inset: 0; display: flex; flex-direction: column; gap: 10px; padding: var(--pad); }
  ul { flex: 1; min-height: 0; margin: 0 -8px; padding: 0 0 14px; list-style: none; overflow-y: auto; mask: linear-gradient(#000 calc(100% - 14px), transparent); }
  li { position: relative; border-radius: 10px; }
  li:hover, li:focus-within { background: var(--hover); }
  .link { display: grid; width: 100%; padding: 6px 8px; border: 0; border-radius: 10px; background: none; text-align: left; line-height: 1.3; }
  .link b { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .link span { display: flex; align-items: center; gap: 2px; font-size: 12.5px; color: var(--muted); }
  .link :global(svg) { width: 13px; height: 13px; opacity: 0; transition: opacity 0.15s; }
  li:hover .link :global(svg) { opacity: 1; }
  .read .link b { color: var(--muted); font-weight: 450; }
  .tools { position: absolute; right: 6px; top: 50%; translate: 0 -50%; display: flex; opacity: 0; border-radius: 8px; background: color-mix(in srgb, var(--surface) 88%, var(--text)); }
  li:hover .tools, li:focus-within .tools { opacity: 1; }
  .tools button { display: grid; place-items: center; width: 26px; height: 26px; padding: 0; border: 0; border-radius: 8px; background: none; color: var(--muted); }
  .read .tools button:first-child { color: var(--accent); }
  .tools button:hover { color: var(--text); background: var(--hover); }
  .tools :global(svg) { width: 15px; height: 15px; }
  .invalid { margin-top: -4px; padding-left: 12px; font-size: 13px; color: var(--muted); }
</style>
