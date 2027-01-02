<script lang="ts">
  import Pin from '@lucide/svelte/icons/pin';
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Select from '$lib/components/Select.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { hasDock } from '$lib/tools/screens';
  import type { DockStyle, PinnedApp, Settings, StartApp } from '$lib/types';
  import AppIcon from '../../parts/AppIcon.svelte';
  import Empty from '../../parts/Empty.svelte';
  import Keys from '../../parts/Keys.svelte';
  import Note from '../../parts/Note.svelte';
  import Range from '../../parts/Range.svelte';
  import Section from '../../parts/Section.svelte';
  import Sortable from '../../parts/Sortable.svelte';
  import StylePage from '../../parts/StylePage.svelte';
  import { hideIconsHint, hideIconsName } from '../../names';
  import { pixels } from '../../util/format';
  import { open } from '../../state/hub.svelte';
  import AppPicker from './AppPicker.svelte';
  import EdgePicker from './EdgePicker.svelte';
  import { maximizedOf, maximizedPatch, type Maximized } from './maximized';
  import Screens from './Screens.svelte';

  const t = translator({
    title: ['Dock', 'Dock'],
    lead: ['Deine wichtigsten Programme am Bildschirmrand.', 'Your most important programs at the edge of the screen.'],
    place: ['Platz und Größe', 'Place and size'],
    edge: ['Bildschirmrand', 'Screen edge'],
    size: ['Symbolgröße', 'Icon size'],
    magnify: ['Unter der Maus vergrößern', 'Grow under the mouse'],
    clock: ['Uhr anzeigen', 'Show clock'],
    pinned: ['Angeheftet', 'Pinned'],
    pinnedHint: ['Die Reihenfolge hier ist die Reihenfolge im Dock.', 'The order here is the order in the dock.'],
    add: ['Programm anheften', 'Pin a program'],
    empty: ['Noch nichts angeheftet', 'Nothing pinned yet'], emptyText: ['Laufende Programme zeigt das Dock trotzdem.', 'The dock still shows running programs.'],
    unpin: ['{name} lösen', 'Unpin {name}'],
    behavior: ['Verhalten', 'Behaviour'],
    running: ['Laufende Programme zeigen', 'Show running programs'],
    own: ['Nur Fenster vom selben Bildschirm', 'Only windows on the same screen'],
    ownHint: ['Sonst zeigt jedes Dock alle offenen Programme. Angeheftete stehen immer überall.', 'Otherwise every dock shows all open programs. Pinned ones are always everywhere.'],
    maximized: ['Maximierte Fenster', 'Maximised windows'],
    below: ['Dock schwebt darüber', 'Dock floats above them'], belowHint: ['Die Fenster reichen bis unter das Dock.', 'The windows reach underneath the dock.'],
    end: ['Enden am Dock', 'End at the dock'], endHint: ['Das Dock verdeckt sie nicht. Neben ihm bleibt ein Streifen Hintergrund.', 'The dock does not cover them. A strip of wallpaper stays beside it.'],
    hide: ['Dock blendet sich aus', 'Dock hides itself'], hideHint: ['Es ist immer versteckt und kommt zurück, sobald die Maus den Rand berührt.', 'It is always hidden and comes back as soon as the mouse touches the edge.'],
    desktop: ['Desktop', 'Desktop'],
    taskbar: ['Windows-Taskleiste ausblenden', 'Hide the Windows taskbar'],
    taskbarHint: ['Startmenü und Benachrichtigungen erreichst du weiter mit der Windows-Taste.', 'You still reach the Start menu and notifications with the Windows key.'],
    taskbarAll: ['Gilt für alle Bildschirme, auch die ohne Dock.', 'Applies to all screens, also those without a dock.'],
    back: ['So holst du die Taskleiste jederzeit zurück:', 'How to bring the taskbar back at any time:'],
    backText: ['drücken, hier ausschalten oder NobleDesktop beenden.', 'press it, switch it off here or quit NobleDesktop.'],
    backNoKey: ['hier ausschalten oder NobleDesktop beenden.', 'switch it off here or quit NobleDesktop.'],
    dockOff: ['Ohne Dock und ohne Taskleiste fehlt dir ein Weg zu deinen Fenstern. Schalte das Dock ein, bevor du die Taskleiste ausblendest.', 'Without the dock and the taskbar you have no way to reach your windows. Switch on the dock before you hide the taskbar.'],
    setKey: ['Taste festlegen', 'Set a key'],
  });

  const style = $derived(app.settings.appearance.dock);
  const dock = $derived(app.settings.dock);
  const key = $derived(app.settings.hotkeys.hideAll);
  const setStyle = (part: Partial<DockStyle>) => patch({ appearance: { dock: part } });
  const set = (part: Partial<Settings['dock']>) => patch({ dock: part });
  const setPinned = (pinned: PinnedApp[]) => set({ pinned: $state.snapshot(pinned) });
  const maximized = $derived(maximizedOf(dock));
  const choices: Maximized[] = ['below', 'end', 'hide'];
  const bare = $derived(app.settings.modules.dock && app.env.monitors.some((m) => !hasDock(app.settings, m.index, app.env.monitors.length)));
  let picking = $state(false);

  function pin(picked: StartApp): void {
    if (!dock.pinned.some((p) => p.target === picked.target)) setPinned([...dock.pinned, { id: crypto.randomUUID(), name: picked.name, target: picked.target }]);
  }
</script>

<StylePage title={t('title')} lead={t('lead')} module="dock">
  <Section title={t('place')} id="place">
    <div>
      <Screens />
      <Field label={t('edge')}><EdgePicker label={t('edge')} value={style.edge} onchange={(edge) => setStyle({ edge })} /></Field>
      <Field label={t('size')}><Range label={t('size')} value={style.iconSize} min={28} max={80} step={2} format={pixels} oninput={(iconSize) => setStyle({ iconSize })} /></Field>
      <Field label={t('magnify')}><Toggle checked={style.magnify} label={t('magnify')} onchange={(magnify) => setStyle({ magnify })} /></Field>
      <Field label={t('clock')}><Toggle checked={style.showClock} label={t('clock')} onchange={(showClock) => setStyle({ showClock })} /></Field>
    </div>
  </Section>

  <Section title={t('pinned')} hint={dock.pinned.length > 1 ? t('pinnedHint') : ''} id="pinned">
    {#snippet aside()}{#if dock.pinned.length}<Button onclick={() => (picking = true)}><Plus />{t('add')}</Button>{/if}{/snippet}
    {#if dock.pinned.length}
      <Sortable items={dock.pinned} label={t('pinned')} name={(p) => p.name} onmove={setPinned}>
        {#snippet row(p)}
          <AppIcon name={p.name} target={p.target} size={30} />
          <span class="name">{p.name}</span>
          <IconButton label={t('unpin', { name: p.name })} onclick={() => setPinned(dock.pinned.filter((x) => x.id !== p.id))}><X /></IconButton>
        {/snippet}
      </Sortable>
    {:else}
      <Empty icon={Pin} title={t('empty')} text={t('emptyText')}><Button variant="primary" onclick={() => (picking = true)}><Plus />{t('add')}</Button></Empty>
    {/if}
  </Section>

  <Section title={t('behavior')} id="behavior">
    <div>
      <Field label={t('running')}><Toggle checked={dock.showRunning} label={t('running')} onchange={(showRunning) => set({ showRunning })} /></Field>
      {#if dock.screens !== 'main'}
        <Field label={t('own')} hint={t('ownHint')}><Toggle checked={dock.ownWindows} label={t('own')} onchange={(ownWindows) => set({ ownWindows })} /></Field>
      {/if}
      <Field label={t('maximized')} hint={t(`${maximized}Hint`)}>
        <Select value={maximized} label={t('maximized')} options={choices.map((value) => ({ value, label: t(value) }))} onchange={(choice) => set(maximizedPatch(choice))} />
      </Field>
      <Field label={t('taskbar')} hint={bare ? `${t('taskbarHint')} ${t('taskbarAll')}` : t('taskbarHint')}>
        <Toggle checked={dock.hideTaskbar} label={t('taskbar')} disabled={!app.settings.modules.dock && !dock.hideTaskbar} onchange={(hideTaskbar) => set({ hideTaskbar })} />
      </Field>
    </div>
    {#if !app.settings.modules.dock}
      <Note tone="warn">{t('dockOff')}</Note>
    {:else}
      <Note>
        <strong>{t('back')}</strong><br />
        {#if key}<Keys keys={key} /> {t('backText')}{:else}{t('backNoKey')}{/if}
        {#snippet action()}{#if !key}<Button size="sm" onclick={() => open('settings', { tab: 'keys' })}>{t('setKey')}</Button>{/if}{/snippet}
      </Note>
    {/if}
  </Section>

  <Section title={t('desktop')} id="desktop">
    <Field label={local(hideIconsName)} hint={local(hideIconsHint(app.settings.modules.dock))}>
      <Toggle checked={app.settings.desktop.hideIcons} label={local(hideIconsName)} onchange={(hideIcons) => patch({ desktop: { hideIcons } })} />
    </Field>
  </Section>
</StylePage>
{#if picking}<AppPicker pinned={dock.pinned.map((p) => p.target)} onpick={pin} onclose={() => (picking = false)} />{/if}

<style>
  .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
</style>
