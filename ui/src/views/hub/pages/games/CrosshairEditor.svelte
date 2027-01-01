<script lang="ts">
  import { untrack } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { Copier } from '$lib/games/copier.svelte';
  import { format, hasSection, parse, read, type Key, type Profile, type Ring } from '$lib/games/crosshair';
  import CrosshairScene from '$lib/games/CrosshairScene.svelte';
  import CrosshairView from '$lib/games/CrosshairView.svelte';
  import type { Scene } from '$lib/games/scenes';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Crosshair } from '$lib/types';
  import Confirm from '../../parts/Confirm.svelte';
  import CrosshairColor from './CrosshairColor.svelte';
  import CrosshairCopy from './CrosshairCopy.svelte';
  import CrosshairGroup from './CrosshairGroup.svelte';

  interface Props {
    /** A new one has no id. */
    crosshair: Crosshair;
    scene: Scene;
    scenes: { value: Scene; label: string }[];
    sceneLabel: string;
    onscene: (scene: Scene) => void;
    onsave: (crosshair: Crosshair) => void;
    onclose: () => void;
  }
  let { crosshair, scene, scenes, sceneLabel, onscene, onsave, onclose }: Props = $props();
  const t = translator({
    title: ['Fadenkreuz bearbeiten', 'Edit crosshair'], fresh: ['Neues Fadenkreuz', 'New crosshair'], name: ['Name', 'Name'],
    size: ['Ungefähr so groß ist es im Spiel bei 1080p.', 'This is about its size in the game at 1080p.'],
    others: ['Was im Code für das Zielen und für Scharfschützengewehre steht, bleibt unverändert.', 'What the code says about aiming down sights and sniper rifles stays as it is.'],
    outline: ['Umriss', 'Outline'], dot: ['Punkt in der Mitte', 'Centre dot'], inner: ['Innere Linien', 'Inner lines'], outer: ['Äußere Linien', 'Outer lines'],
    thickness: ['Dicke', 'Thickness'], opacity: ['Deckkraft', 'Opacity'], length: ['Länge', 'Length'], width: ['Länge waagerecht', 'Horizontal length'], height: ['Länge senkrecht', 'Vertical length'],
    split: ['Senkrecht anders lang', 'Separate vertical length'], offset: ['Abstand', 'Offset'], firing: ['Geht beim Schießen auf', 'Opens while firing'], moving: ['Geht beim Laufen auf', 'Opens while moving'],
    cancel: ['Abbrechen', 'Cancel'], save: ['Speichern', 'Save'],
    discard: ['Änderungen verwerfen?', 'Discard the changes?'], discardText: ['Was du hier geändert hast, ist noch nicht gespeichert.', 'What you have changed here is not saved yet.'], discardDo: ['Verwerfen', 'Discard'],
  });

  const before = untrack(() => crosshair);
  let name = $state(before.name);
  let profile = $state.raw<Profile>(parse(before.code) ?? parse('0')!);
  let leaving = $state(false);
  const code = $derived(format(profile));
  const copier = new Copier();

  const change = (next: Profile) => (profile = next);
  const lines = (ring: Ring): { key: Key; label: string }[] => {
    const split = read(profile, `${ring}g`) === 1;
    return [
      { key: `${ring}l`, label: t(split ? 'width' : 'length') },
      ...(split ? [{ key: `${ring}v` as const, label: t('height') }] : []),
      { key: `${ring}t`, label: t('thickness') }, { key: `${ring}o`, label: t('offset') }, { key: `${ring}a`, label: t('opacity') },
      { key: `${ring}g`, label: t('split') }, { key: `${ring}f`, label: t('firing') }, { key: `${ring}m`, label: t('moving') },
    ];
  };

  const close = () => (code === before.code && name === before.name ? onclose() : (leaving = true));
  function save(e: SubmitEvent): void {
    e.preventDefault();
    if (name.trim()) onsave({ id: before.id, name: name.trim(), code });
  }
</script>

<Modal title={t(before.id ? 'title' : 'fresh')} wide onclose={close}>
  <form id="crosshair" onsubmit={save}>
    <div class="left">
      <div class="big"><CrosshairScene {scene}><CrosshairView {profile} zoom={10} /></CrosshairScene></div>
      <Segmented label={sceneLabel} value={scene} options={scenes} onchange={onscene} />
      <div class="real">
        <div class="small"><CrosshairScene {scene}><CrosshairView {profile} /></CrosshairScene></div>
        <p>{t('size')}</p>
      </div>
      {#if hasSection(profile, 'A') || hasSection(profile, 'S')}<p>{t('others')}</p>{/if}
    </div>
    <div class="right">
      <!-- svelte-ignore a11y_autofocus -->
      <TextField bind:value={name} label={t('name')} placeholder={t('name')} maxlength={60} autofocus />
      <CrosshairColor {profile} onchange={change} />
      <CrosshairGroup title={t('outline')} {profile} main="h" rows={[{ key: 't', label: t('thickness') }, { key: 'o', label: t('opacity') }]} onchange={change} />
      <CrosshairGroup title={t('dot')} {profile} main="d" rows={[{ key: 'z', label: t('thickness') }, { key: 'a', label: t('opacity') }]} onchange={change} />
      <CrosshairGroup title={t('inner')} {profile} main="0b" rows={lines('0')} onchange={change} />
      <CrosshairGroup title={t('outer')} {profile} main="1b" rows={lines('1')} onchange={change} />
    </div>
  </form>
  {#snippet actions()}
    <CrosshairCopy copied={copier.done !== ''} oncopy={() => copier.copy('draft', code)} />
    <Button variant="ghost" onclick={close}>{t('cancel')}</Button>
    <Button type="submit" form="crosshair" variant="primary" disabled={!name.trim()}>{t('save')}</Button>
  {/snippet}
</Modal>
{#if leaving}<Confirm title={t('discard')} text={t('discardText')} confirm={t('discardDo')} danger onconfirm={onclose} onclose={() => (leaving = false)} />{/if}

<style>
  form { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr); align-items: start; gap: 28px; }
  .left { position: sticky; top: 0; display: grid; grid-template-columns: minmax(0, 1fr); justify-items: start; gap: 12px; }
  .big { position: relative; width: 100%; height: 260px; border-radius: var(--r-tile); overflow: hidden; }
  .real { display: flex; align-items: center; gap: 12px; }
  .small { position: relative; flex: none; width: 96px; height: 64px; border-radius: 10px; overflow: hidden; }
  .right { display: grid; }
  p { color: var(--muted); font-size: 13px; text-wrap: pretty; }
</style>
