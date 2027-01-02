<script lang="ts">
  import MessageCircle from '@lucide/svelte/icons/message-circle';
  import { attempt } from '../../components/toast.svelte';
  import { call } from '../../ipc';
  import { app, enabled } from '../../state/app.svelte';
  import { translator } from '../../state/i18n.svelte';
  import { isPreview, isQuiet } from '../context';
  import { useUnread } from '../data/sources';
  import Hint from '../parts/Hint.svelte';
  import ModuleGate from '../parts/ModuleGate.svelte';
  import type { WidgetProps } from '../registry';

  let {}: WidgetProps = $props();
  const t = translator({
    off: ['Nachrichten sind ausgeschaltet.', 'Messages are switched off.'],
    none: ['Kein Dienst eingerichtet.', 'No service set up.'],
    setup: ['Dienste wählen', 'Choose services'],
    open: ['{name} öffnen, {n} ungelesen', 'Open {name}, {n} unread'],
    quiet: ['nichts Neues', 'nothing new'],
    unknown: ['Stand unbekannt', 'count unknown'],
    unread: ['{n} ungelesen', '{n} unread'],
  });
  const live = useUnread(() => enabled('messages'));
  const preview = isPreview();
  const quiet = isQuiet();
  const services = $derived(
    preview
      ? live.value
      : app.settings.messages.filter((m) => m.enabled).map((m) => ({ id: m.id, name: m.name, count: live.value.find((u) => u.id === m.id)?.count ?? 0 })),
  );
  const badge = (n: number): string => (n > 99 ? '99+' : String(n));
</script>

{#snippet service({ name, count }: { name: string; count: number })}
  <span class="count">{count ? badge(count) : ''}<MessageCircle aria-hidden="true" /></span>
  <span class="name"><b>{name}</b><small>{count ? t('unread', { n: count }) : t(live.status === 'error' ? 'unknown' : 'quiet')}</small></span>
{/snippet}

<ModuleGate module="messages" icon={MessageCircle} off={t('off')}>
  {#if services.length}
    <div class="messages">
      {#each services as s (s.id)}
        {#if quiet}
          <div class={['row', { unread: s.count > 0 }]}>{@render service(s)}</div>
        {:else}
          <button type="button" class={['row', { unread: s.count > 0 }]} aria-label={t('open', { name: s.name, n: s.count })} onclick={() => attempt(() => call('messages_open', { id: s.id }))}>{@render service(s)}</button>
        {/if}
      {/each}
    </div>
  {:else}
    <div class="empty"><Hint icon={MessageCircle} text={t('none')} action={quiet ? undefined : { label: t('setup'), run: () => void attempt(() => call('open_hub', { page: 'capture', tab: 'messages' })) }} /></div>
  {/if}
</ModuleGate>

<style>
  .empty { position: absolute; inset: 0; display: flex; padding: var(--pad); }
  .messages { position: absolute; inset: 0; display: grid; grid-auto-rows: minmax(44px, 1fr); align-content: stretch; padding: calc(var(--pad) * 0.55); overflow-y: auto; }
  .row { display: flex; align-items: center; gap: 14px; min-width: 0; padding: 2px calc(var(--pad) * 0.5); border: 0; border-radius: calc(var(--radius) * 0.6); background: none; text-align: left; }
  button:hover { background: var(--hover); }
  .count { position: relative; flex: none; display: grid; place-items: center; width: 40px; height: 40px; font: 700 17px/1 var(--font-display); font-variant-numeric: tabular-nums; color: var(--muted); }
  .count :global(svg) { position: absolute; inset: 0; width: 100%; height: 100%; stroke-width: 1.4; opacity: 0.6; }
  .unread .count { color: var(--on-accent); isolation: isolate; }
  .unread .count :global(svg) { z-index: -1; fill: var(--accent); stroke: var(--accent); opacity: 1; }
  .name { min-width: 0; display: grid; line-height: 1.3; }
  b, small { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  b { font: 650 16px/1.3 var(--font-display); }
  small { font-size: 13px; color: var(--muted); }
  .unread small { color: var(--accent); }
  @container (max-width: 160px) {
    .messages { grid-auto-flow: row; }
    .row { justify-content: center; }
    .name { display: none; }
  }
</style>
