<script lang="ts">
  // One run of an own widget: from loading its page until it is removed, replaced or halted. The frame gets no
  // real mouse and no keyboard, and what it says goes through `GuestHost`.
  import { toast, translated } from '../../components/toast.svelte';
  import { call, on } from '../../ipc';
  import { app } from '../../state/app.svelte';
  import { local, locale, translator } from '../../state/i18n.svelte';
  import { themeVars } from '../../theme';
  import type { GuestStop, GuestWidget, WidgetInstance } from '../../types';
  import { readField } from '../config';
  import { usePaused } from '../data/sources';
  import { familiesOf, guestFonts } from './fonts';
  import { GuestHost, type GuestState } from './host';
  import { forward } from './pointer';

  interface Props {
    guest: GuestWidget;
    widget: WidgetInstance;
    /** This run is over. `unreadable`: the widget would write over what it has stored, so it must not start. */
    onstop: (reason: GuestStop | 'unreadable') => void;
  }
  let { guest, widget, onstop }: Props = $props();
  const t = translator({ unsaved: ['„{name}“ konnte nichts speichern. {reason}', '“{name}” could not store anything. {reason}'] });

  // svelte-ignore state_referenced_locally
  const [id, instance] = [guest.id, widget.id];
  const paused = usePaused();
  let box: HTMLElement;
  let frame = $state.raw<HTMLIFrameElement>();
  /** Set as soon as it is known what the widget has stored, because it gets that first. */
  let host = $state.raw<GuestHost>();
  let isReady = $state(false);
  let fault = $state('');
  /** A full disk is worth one message, not one every second. */
  let hasFailed = false;
  let isGone = false;

  async function save(value: unknown): Promise<void> {
    try {
      await call('save_guest_data', { id, instance, value });
      hasFailed = false;
    } catch (e) {
      console.error('save_guest_data', e);
      // When the widget was removed, nobody misses its last words.
      if (hasFailed || isGone) return;
      hasFailed = true;
      const reason = e instanceof Error ? e.message : String(e);
      toast(t('unsaved', { name: local(guest.name), reason: translated(reason) ?? reason }), { tone: 'error', ms: 7000 });
    }
  }
  function stop(reason: GuestStop): void {
    call('guest_stopped', { id, reason }).catch((e: unknown) => console.info('guest_stopped', e));
    onstop(reason);
  }

  $effect(() => {
    const mine = new GuestHost(() => frame?.contentWindow ?? null, {
      ready: () => (isReady = true), save: (value) => void save(value), error: (text) => (fault = text), stop,
    });
    const begin = (value: unknown) => {
      mine.store(value);
      host = mine;
    };
    const stops = [
      on('guest:data', (e) => e.id === id && e.instance !== instance && begin(e.value)),
      on('guest:flood', (e) => e.id === id && mine.halt('flood')),
    ];
    call('guest_data', { id }).then(
      // Another place may have saved in the meantime.
      (value) => host ?? begin(value),
      (e: unknown) => {
        console.error('guest_data', e);
        if (!isGone && !host) onstop('unreadable');
      },
    );
    return () => {
      isGone = true;
      stops.forEach((off) => off());
      mine.destroy();
    };
  });

  const look = $derived(themeVars(app.settings.appearance));
  /** The surface adapts its colours to the wallpaper behind it, so that texts stay readable. */
  let surface = $state.raw<Record<string, string>>({});
  $effect(() => {
    const glass = box.closest<HTMLElement>('.glass');
    if (!glass) return;
    const names = Object.keys(look);
    const read = () => (surface = Object.fromEntries(names.map((name) => [name, glass.style.getPropertyValue(name)]).filter(([, value]) => value)));
    read();
    const changes = new MutationObserver(read);
    changes.observe(glass, { attributeFilter: ['style'] });
    return () => changes.disconnect();
  });
  const theme = $derived({ ...look, ...surface });

  const families = $derived(familiesOf(theme).join());
  let loaded = $state.raw<{ families: string; fonts: GuestState['fonts'] }>();
  $effect(() => {
    const wanted = families;
    void guestFonts(wanted.split(',')).then((fonts) => wanted === families && (loaded = { families: wanted, fonts }));
  });

  $effect(() => {
    // Otherwise it would be drawn in another font first.
    if (loaded?.families !== families) return;
    host?.state({
      theme, scheme: theme['color-scheme'] === 'dark' ? 'dark' : 'light', language: locale.current,
      options: Object.fromEntries(guest.options.map((field) => [field.key, readField(field, widget.config)])),
      paused: paused.value, instance, fonts: loaded.fonts,
    });
  });
</script>

<div class="box" role="img" aria-label={local(guest.name)} bind:this={box} {@attach forward((event) => host?.pointer(event))}>
  <iframe
    bind:this={frame} class={{ isReady }} title={local(guest.name)} sandbox="allow-scripts" inert tabindex="-1" referrerpolicy="no-referrer"
    src="http://widget.w{guest.slot}.localhost/{guest.id}/index.html" onload={() => host?.loaded()}
  ></iframe>
</div>
{#if guest.linked && fault}<p title={fault}><span>{fault}</span></p>{/if}

<style>
  .box { height: 100%; touch-action: none; }
  /* A page is opaque when its colour scheme is another one than here. noble-1.js gives every page this one. */
  iframe { display: block; width: 100%; height: 100%; border: 0; pointer-events: none; color-scheme: only light; opacity: 0; transition: opacity 0.25s; }
  .isReady { opacity: 1; }
  /* Without a surface its texts lie on the wallpaper, like those of our own widgets. */
  :global(.bare) iframe { filter: drop-shadow(0 1px 3px rgb(var(--bg-rgb) / 0.55)); }
  /* For the one who is writing the widget. */
  p { position: absolute; inset: auto 6px 6px; padding: 5px 9px; border-radius: 8px; background: #e2485c; color: #fff; font-size: 12px; line-height: 1.35; text-shadow: none; }
  span { display: -webkit-box; overflow: hidden; overflow-wrap: anywhere; line-clamp: 3; -webkit-line-clamp: 3; -webkit-box-orient: vertical; }
  @container (max-height: 110px) { span { line-clamp: 1; -webkit-line-clamp: 1; } }
</style>
