<script lang="ts">
  // Finds the place for the weather. Every search goes to Open-Meteo, so it waits for a pause.
  import MapPin from '@lucide/svelte/icons/map-pin';
  import { untrack } from 'svelte';
  import { patch } from '../../state/app.svelte';
  import { translator } from '../../state/i18n.svelte';
  import { searchPlaces, type Place } from '../weather';

  interface Props { onpick?: () => void; autofocus?: boolean }
  let { onpick, autofocus = false }: Props = $props();
  const t = translator({
    label: ['Ort für das Wetter', 'Place for the weather'],
    placeholder: ['Stadt oder Postleitzahl', 'City or postcode'],
    none: ['Keinen Ort gefunden. Prüfe die Schreibweise.', 'No place found. Check the spelling.'],
    failed: ['Die Suche ist gerade nicht erreichbar.', 'The search cannot be reached right now.'],
  });
  const PAUSE_MS = 350;

  let query = $state('');
  let places = $state.raw<Place[]>([]);
  let status = $state<'idle' | 'busy' | 'done' | 'failed'>('idle');

  $effect(() => {
    const name = query.trim();
    if (name.length < 2) {
      places = [];
      status = 'idle';
      return;
    }
    let current = true;
    status = 'busy';
    const timer = setTimeout(() => {
      untrack(() => searchPlaces(name)).then(
        (found) => {
          if (!current) return;
          places = found;
          status = 'done';
        },
        () => {
          if (current) status = 'failed';
        },
      );
    }, PAUSE_MS);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });

  function pick(place: Place): void {
    patch({ weather: { enabled: true, label: place.name, lat: place.lat, lon: place.lon } });
    query = '';
    onpick?.();
  }
  const focus = (el: HTMLInputElement) => {
    if (autofocus) el.focus();
  };
</script>

<div class="search">
  <label>
    <MapPin aria-hidden="true" />
    <input bind:value={query} aria-label={t('label')} placeholder={t('placeholder')} autocomplete="off" spellcheck="false" maxlength="80" {@attach focus}
      onkeydown={(e) => { if (e.key === 'Enter' && places[0]) pick(places[0]); }} />
  </label>
  <div class={['results', { busy: status === 'busy' }]} aria-live="polite">
    {#if status === 'failed'}
      <p>{t('failed')}</p>
    {:else if status === 'done' && !places.length}
      <p>{t('none')}</p>
    {/if}
    {#each places as place (place.id)}
      <button type="button" onclick={() => pick(place)}>
        <b>{place.name}</b><span>{[place.region, place.country].filter((x) => x && x !== place.name).join(', ')}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .search { width: 100%; min-height: 0; display: flex; flex-direction: column; gap: 6px; }
  label { flex: none; display: flex; align-items: center; gap: 8px; height: 36px; padding: 0 12px; border-radius: 11px; background: rgb(var(--text-rgb) / 0.08); color: var(--muted); }
  label:focus-within { box-shadow: 0 0 0 1.5px var(--accent); }
  label :global(svg) { flex: none; width: 16px; height: 16px; }
  input { flex: 1; min-width: 0; border: 0; padding: 0; background: none; color: var(--text); outline: none; }
  input::placeholder { color: var(--muted); }
  .results { min-height: 0; overflow-y: auto; display: grid; gap: 1px; transition: opacity 0.15s; }
  .busy { opacity: 0.55; }
  .results p { padding: 6px 4px; color: var(--muted); font-size: 13px; }
  button { display: flex; align-items: baseline; gap: 8px; min-width: 0; padding: 7px 12px; border: 0; border-radius: 9px; background: none; text-align: left; white-space: nowrap; }
  button:hover { background: var(--hover); }
  button span { min-width: 0; overflow: hidden; text-overflow: ellipsis; color: var(--muted); font-size: 13px; }
</style>
