<script lang="ts">
  // What one profile sets. Every change is saved at once.
  import Trash from '@lucide/svelte/icons/trash-2';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Select from '$lib/components/Select.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { live } from '$lib/tools/live';
  import type { DiscreetState, GameProfile, Look } from '$lib/types';
  import Note from '../../parts/Note.svelte';
  import { whyUnsupported } from '../settings/discreet';
  import { ANY, lookName } from './profiles';
  import ProfileVolumes from './ProfileVolumes.svelte';

  interface Props {
    profile: GameProfile;
    /** Null as long as they are not known. */
    looks: Look[] | null;
    /** A game with this profile runs. */
    waits: boolean;
    counted: boolean;
    onchange: (change: Partial<GameProfile>) => void;
    onremove: () => void;
  }
  let { profile, looks, waits, counted, onchange, onremove }: Props = $props();

  const t = translator({
    waits: ['Das Spiel läuft gerade. Änderungen gelten ab dem nächsten Start.', 'The game is running. Changes count from the next start.'],
    uncounted: ['Dieses Spiel zählt gerade nicht als Spiel. Ändern kannst du das auf dem Tab Spielen.', 'This game does not count as a game right now. You can change that on the tab Playing.'],
    look: ['Look', 'Look'], lookHint: ['Dock und Mauszeiger bleiben dabei, wie sie sind.', 'Dock and mouse pointer stay as they are.'], keep: ['Nicht ändern', 'Leave as it is'],
    turbo: ['Turbo einschalten', 'Switch turbo on'], turboAny: ['Gilt für alle Spiele ohne eigenes Profil, auch auf dem Tab Spielen.', 'Counts for all games without a profile, also on the tab Playing.'],
    trueColors: ['Nachtlicht aussetzen', 'Pause the night light'], trueColorsHint: ['Für echte Farben im Spiel.', 'For true colours in the game.'],
    discreet: ['Diskret einschalten', 'Switch discreet mode on'], discreetHint: ['Andere sehen NobleDesktop nicht, wenn du deinen Bildschirm teilst.', 'Others do not see NobleDesktop when you share your screen.'],
    remove: ['Profil löschen', 'Delete profile'],
  });

  let discreet = $state.raw<DiscreetState | null>(null);
  $effect(() => live('discreet', () => call('discreet_state'), (next) => (discreet = next)));
  const cannotHide = $derived(discreet?.status === 'unsupported');

  const options = $derived.by(() => {
    const all = (looks ?? []).map(({ id }) => ({ value: id, label: lookName(id, looks) }));
    const { lookId } = profile;
    if (lookId && !all.some(({ value }) => value === lookId)) all.unshift({ value: lookId, label: lookName(lookId, looks) });
    return [{ value: '', label: t('keep') }, ...all];
  });
</script>

{#if waits}<Note>{t('waits')}</Note>{:else if !counted}<Note>{t('uncounted')}</Note>{/if}
<div>
  <Field label={t('look')} hint={t('lookHint')}><Select label={t('look')} value={profile.lookId} {options} onchange={(lookId) => onchange({ lookId })} /></Field>
  <Field label={t('turbo')} hint={profile.game === ANY ? t('turboAny') : ''}><Toggle checked={profile.turbo} label={t('turbo')} onchange={(turbo) => onchange({ turbo })} /></Field>
  <Field label={t('trueColors')} hint={t('trueColorsHint')}><Toggle checked={profile.trueColors} label={t('trueColors')} onchange={(trueColors) => onchange({ trueColors })} /></Field>
  <Field label={t('discreet')} hint={cannotHide ? whyUnsupported(app.env.osBuild) : t('discreetHint')}>
    <Toggle checked={profile.discreet} label={t('discreet')} disabled={cannotHide && !profile.discreet} onchange={(discreet) => onchange({ discreet })} />
  </Field>
</div>
<ProfileVolumes {profile} onchange={(volumes) => onchange({ volumes })} />
<div><Button variant="danger" size="sm" onclick={onremove}><Trash />{t('remove')}</Button></div>
